use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{
    models::profile::UserProfile,
    scrapers::{wttj::WttjScraper, BaseScraper, SearchParams},
    services::{dedup::compute_content_hash, relevance::compute_relevance},
};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct ScrapeJob {
    pub user_id: Uuid,
    pub source_name: String,
}

pub async fn run_scrape(job: ScrapeJob, db: PgPool) -> Result<()> {
    tracing::info!("Starting scrape for user {} on source {}", job.user_id, job.source_name);

    // Récupérer le profil
    let profile = sqlx::query_as::<_, UserProfile>(
        "SELECT * FROM user_profiles WHERE user_id = $1",
    )
    .bind(job.user_id)
    .fetch_optional(&db)
    .await?;

    let profile = match profile {
        Some(p) => p,
        None => {
            tracing::warn!("No profile found for user {}", job.user_id);
            return Ok(());
        }
    };

    if profile.job_keywords.is_empty() && profile.target_job_titles.is_empty() {
        tracing::warn!("User {} has no job keywords configured", job.user_id);
        return Ok(());
    }

    // Récupérer la source
    let source = sqlx::query(
        "SELECT id, name, config FROM scraping_sources WHERE name = $1 AND is_enabled = true",
    )
    .bind(&job.source_name)
    .fetch_optional(&db)
    .await?;

    let source = match source {
        Some(s) => s,
        None => {
            tracing::warn!("Source {} not found or disabled", job.source_name);
            return Ok(());
        }
    };

    use sqlx::Row;
    let source_id: Uuid = source.try_get("id")?;

    // Enregistrer la run
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO scraping_runs (source_id, user_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(source_id)
    .bind(job.user_id)
    .fetch_one(&db)
    .await?;

    // Sélectionner le scraper
    let scraper: Box<dyn BaseScraper> = match job.source_name.as_str() {
        "wttj" => Box::new(WttjScraper::new()),
        other => {
            tracing::error!("Unknown scraper: {}", other);
            return Ok(());
        }
    };

    let all_keywords: Vec<String> = profile.job_keywords.iter()
        .chain(profile.target_job_titles.iter())
        .cloned()
        .collect();

    let params = SearchParams {
        keywords: all_keywords,
        location: profile.preferred_locations.first().cloned(),
        remote_only: profile.remote_preference.as_deref() == Some("full_remote"),
        contract_types: profile.preferred_contract_types.clone(),
        max_results: 50,
    };

    let raw_jobs = match scraper.search(&params).await {
        Ok(jobs) => jobs,
        Err(e) => {
            tracing::error!("Scraping failed for {}: {}", job.source_name, e);
            let _ = sqlx::query(
                "UPDATE scraping_runs SET status = 'failed', error = $1, completed_at = NOW() WHERE id = $2",
            )
            .bind(e.to_string())
            .bind(run_id)
            .execute(&db)
            .await;
            return Err(e);
        }
    };

    let jobs_found = raw_jobs.len() as i32;
    let mut jobs_new = 0i32;

    for raw_job in &raw_jobs {
        let hash = compute_content_hash(&raw_job.title, &raw_job.company, &raw_job.url);

        let job_id: Option<Uuid> = sqlx::query_scalar(
            r#"
            INSERT INTO jobs (source_id, external_id, url, title, company, location,
                              is_remote, contract_type, salary_text, salary_min, salary_max,
                              description_raw, technologies, posted_at, content_hash)
            VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12, $13, $14, $15)
            ON CONFLICT (content_hash) DO NOTHING
            RETURNING id
            "#,
        )
        .bind(source_id)
        .bind(&raw_job.external_id)
        .bind(&raw_job.url)
        .bind(&raw_job.title)
        .bind(&raw_job.company)
        .bind(&raw_job.location)
        .bind(raw_job.is_remote)
        .bind(&raw_job.contract_type)
        .bind(&raw_job.salary_text)
        .bind(raw_job.salary_min)
        .bind(raw_job.salary_max)
        .bind(&raw_job.description_raw)
        .bind(&raw_job.technologies)
        .bind(raw_job.posted_at)
        .bind(&hash)
        .fetch_optional(&db)
        .await?;

        let job_id = match job_id {
            Some(id) => { jobs_new += 1; id }
            None => {
                match sqlx::query_scalar::<_, Uuid>("SELECT id FROM jobs WHERE content_hash = $1")
                    .bind(&hash)
                    .fetch_optional(&db)
                    .await?
                {
                    Some(id) => id,
                    None => continue,
                }
            }
        };

        let already_seen: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM user_jobs WHERE user_id = $1 AND job_id = $2",
        )
        .bind(job.user_id)
        .bind(job_id)
        .fetch_one(&db)
        .await
        .unwrap_or(0);

        if already_seen > 0 {
            continue;
        }

        let job_for_scoring = crate::models::job::Job {
            id: job_id,
            source_id,
            external_id: raw_job.external_id.clone(),
            url: raw_job.url.clone(),
            title: raw_job.title.clone(),
            company: raw_job.company.clone(),
            location: raw_job.location.clone(),
            is_remote: raw_job.is_remote,
            contract_type: raw_job.contract_type.clone(),
            salary_text: raw_job.salary_text.clone(),
            salary_min: raw_job.salary_min,
            salary_max: raw_job.salary_max,
            description_raw: raw_job.description_raw.clone(),
            technologies: raw_job.technologies.clone(),
            posted_at: raw_job.posted_at,
            scraped_at: chrono::Utc::now(),
            content_hash: hash,
        };

        let relevance = compute_relevance(&job_for_scoring, &profile);

        let _ = sqlx::query(
            "INSERT INTO user_jobs (user_id, job_id, relevance_score)
             VALUES ($1, $2, $3) ON CONFLICT (user_id, job_id) DO NOTHING",
        )
        .bind(job.user_id)
        .bind(job_id)
        .bind(relevance)
        .execute(&db)
        .await;
    }

    let _ = sqlx::query(
        "UPDATE scraping_runs SET status = 'completed', jobs_found = $1, jobs_new = $2, completed_at = NOW() WHERE id = $3",
    )
    .bind(jobs_found)
    .bind(jobs_new)
    .bind(run_id)
    .execute(&db)
    .await;

    let _ = sqlx::query("UPDATE scraping_sources SET last_scraped_at = NOW() WHERE id = $1")
        .bind(source_id)
        .execute(&db)
        .await;

    tracing::info!("Scrape done: {} found, {} new for user {}", jobs_found, jobs_new, job.user_id);
    Ok(())
}
