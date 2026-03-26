use anyhow::Result;
use serde::{Deserialize, Serialize};
use sqlx::PgPool;
use uuid::Uuid;

use crate::{config::Config, models::profile::UserProfile, services::ai::AiClient};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GenerateJob {
    pub application_id: Uuid,
    pub user_job_id: Uuid,
    pub user_id: Uuid,
}

pub async fn run_generate(job: GenerateJob, db: PgPool, config: Config) -> Result<()> {
    tracing::info!("Starting AI generation for application {}", job.application_id);

    let profile = sqlx::query_as::<_, UserProfile>(
        "SELECT * FROM user_profiles WHERE user_id = $1",
    )
    .bind(job.user_id)
    .fetch_one(&db)
    .await?;

    use sqlx::Row;

    let job_row = sqlx::query(
        r#"
        SELECT j.title, j.company, j.description_raw, j.technologies,
               j.location, j.is_remote, j.contract_type, j.salary_text
        FROM user_jobs uj
        JOIN jobs j ON j.id = uj.job_id
        WHERE uj.id = $1
        "#,
    )
    .bind(job.user_job_id)
    .fetch_one(&db)
    .await?;

    let title: String = job_row.try_get("title")?;
    let company: String = job_row.try_get("company")?;
    let description: Option<String> = job_row.try_get("description_raw")?;

    // Récupérer les sous-données du profil
    let skills = sqlx::query(
        "SELECT name, category, level, years_experience, is_primary FROM skills WHERE user_id = $1 ORDER BY is_primary DESC",
    )
    .bind(job.user_id)
    .fetch_all(&db)
    .await?;

    let experiences = sqlx::query(
        "SELECT company_name, job_title, employment_type, start_date, end_date, description, achievements, technologies, managed_people FROM experiences WHERE user_id = $1 ORDER BY start_date DESC",
    )
    .bind(job.user_id)
    .fetch_all(&db)
    .await?;

    let educations = sqlx::query(
        "SELECT institution_name, degree_type, degree_title, end_date, mention FROM educations WHERE user_id = $1 ORDER BY end_date DESC NULLS LAST",
    )
    .bind(job.user_id)
    .fetch_all(&db)
    .await?;

    let languages = sqlx::query(
        "SELECT language_name, level, certification_name FROM languages WHERE user_id = $1",
    )
    .bind(job.user_id)
    .fetch_all(&db)
    .await?;

    let projects = sqlx::query(
        "SELECT name, description, role, technologies, url_github, url_live, impact FROM projects WHERE user_id = $1 AND is_featured = true",
    )
    .bind(job.user_id)
    .fetch_all(&db)
    .await?;

    // Sérialiser le profil en Markdown
    let mut profile_md = format!(
        "# Profil de {} {}\n\n",
        profile.first_name.as_deref().unwrap_or(""),
        profile.last_name.as_deref().unwrap_or(""),
    );

    if let Some(h) = &profile.headline { profile_md.push_str(&format!("**{}**\n\n", h)); }
    if let Some(s) = &profile.professional_summary { profile_md.push_str(&format!("## Résumé\n{}\n\n", s)); }
    if let Some(o) = &profile.career_objective { profile_md.push_str(&format!("**Objectif :** {}\n\n", o)); }
    if let Some(u) = &profile.unique_value { profile_md.push_str(&format!("**Ce qui me différencie :** {}\n\n", u)); }

    if !experiences.is_empty() {
        profile_md.push_str("## Expériences\n\n");
        for exp in &experiences {
            let exp_title: String = exp.try_get("job_title").unwrap_or_default();
            let exp_company: String = exp.try_get("company_name").unwrap_or_default();
            let emp_type: String = exp.try_get("employment_type").unwrap_or_default();
            let desc: Option<String> = exp.try_get("description").unwrap_or(None);
            let achievements: Vec<String> = exp.try_get("achievements").unwrap_or_default();
            let techs: Vec<String> = exp.try_get("technologies").unwrap_or_default();
            profile_md.push_str(&format!("### {} @ {} ({})\n", exp_title, exp_company, emp_type));
            if let Some(d) = desc { profile_md.push_str(&format!("{}\n", d)); }
            if !achievements.is_empty() {
                profile_md.push_str(&format!("- Réalisations: {}\n", achievements.join(", ")));
            }
            if !techs.is_empty() {
                profile_md.push_str(&format!("- Technologies: {}\n", techs.join(", ")));
            }
            profile_md.push('\n');
        }
    }

    if !educations.is_empty() {
        profile_md.push_str("## Formation\n\n");
        for edu in &educations {
            let inst: String = edu.try_get("institution_name").unwrap_or_default();
            let degree: String = edu.try_get("degree_title").unwrap_or_default();
            let dtype: String = edu.try_get("degree_type").unwrap_or_default();
            profile_md.push_str(&format!("- {} {} @ {}\n", dtype, degree, inst));
        }
        profile_md.push('\n');
    }

    if !skills.is_empty() {
        profile_md.push_str("## Compétences\n\n");
        let primary: Vec<String> = skills.iter()
            .filter(|r| r.try_get::<bool, _>("is_primary").unwrap_or(false))
            .filter_map(|r| r.try_get::<String, _>("name").ok())
            .collect();
        let others: Vec<String> = skills.iter()
            .filter(|r| !r.try_get::<bool, _>("is_primary").unwrap_or(false))
            .filter_map(|r| r.try_get::<String, _>("name").ok())
            .collect();
        if !primary.is_empty() { profile_md.push_str(&format!("**Principales:** {}\n\n", primary.join(", "))); }
        if !others.is_empty() { profile_md.push_str(&format!("**Autres:** {}\n\n", others.join(", "))); }
    }

    if !languages.is_empty() {
        profile_md.push_str("## Langues\n\n");
        for lang in &languages {
            let name: String = lang.try_get("language_name").unwrap_or_default();
            let level: String = lang.try_get("level").unwrap_or_default();
            profile_md.push_str(&format!("- {} : {}\n", name, level));
        }
        profile_md.push('\n');
    }

    if !projects.is_empty() {
        profile_md.push_str("## Projets notables\n\n");
        for proj in &projects {
            let name: String = proj.try_get("name").unwrap_or_default();
            let desc: Option<String> = proj.try_get("description").unwrap_or(None);
            let impact: Option<String> = proj.try_get("impact").unwrap_or(None);
            profile_md.push_str(&format!("### {}\n", name));
            if let Some(d) = desc { profile_md.push_str(&format!("{}\n", d)); }
            if let Some(i) = impact { profile_md.push_str(&format!("Impact: {}\n", i)); }
            profile_md.push('\n');
        }
    }

    // Préférences
    profile_md.push_str("## Contexte de recherche\n\n");
    if !profile.target_job_titles.is_empty() {
        profile_md.push_str(&format!("- Postes recherchés: {}\n", profile.target_job_titles.join(", ")));
    }
    if !profile.preferred_locations.is_empty() {
        profile_md.push_str(&format!("- Localisations: {}\n", profile.preferred_locations.join(", ")));
    }
    profile_md.push_str(&format!("- Ton: {}\n", profile.cover_letter_tone));
    if let Some(dont_want) = &profile.what_i_dont_want {
        profile_md.push_str(&format!("\n**À éviter:** {}\n", dont_want));
    }

    // Appeler Claude
    let ai_client = AiClient::new(&config)?;
    let result = ai_client.generate_application(
        &profile_md,
        &title,
        &company,
        description.as_deref().unwrap_or(""),
        &profile.cover_letter_tone,
        &profile.application_language,
    ).await?;

    sqlx::query(
        r#"
        UPDATE applications SET
            generated_cover_letter = $1,
            generated_email_subject = $2,
            generated_email_body = $3,
            ai_model_used = $4,
            ai_tokens_used = $5,
            updated_at = NOW()
        WHERE id = $6
        "#,
    )
    .bind(&result.cover_letter)
    .bind(&result.email_subject)
    .bind(&result.email_body)
    .bind(&config.anthropic_model)
    .bind(result.tokens_used)
    .bind(job.application_id)
    .execute(&db)
    .await?;

    sqlx::query("UPDATE user_jobs SET status = 'ready' WHERE id = $1")
        .bind(job.user_job_id)
        .execute(&db)
        .await?;

    sqlx::query(
        "INSERT INTO application_events (application_id, event_type, description) VALUES ($1, 'generated', 'AI documents generated successfully')",
    )
    .bind(job.application_id)
    .execute(&db)
    .await?;

    tracing::info!("AI generation done for application {}", job.application_id);
    Ok(())
}
