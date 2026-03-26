use anyhow::Result;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::Deserialize;

use super::{BaseScraper, RawJob, SearchParams};

pub struct WttjScraper {
    client: reqwest::Client,
}

impl WttjScraper {
    pub fn new() -> Self {
        let client = reqwest::Client::builder()
            .user_agent("Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36")
            .timeout(std::time::Duration::from_secs(30))
            .build()
            .expect("Failed to build HTTP client");

        Self { client }
    }
}

// Structures de réponse WTTJ API
#[derive(Debug, Deserialize)]
struct WttjSearchResponse {
    jobs: Vec<WttjJob>,
    #[allow(dead_code)]
    meta: Option<WttjMeta>,
}

#[derive(Debug, Deserialize)]
struct WttjMeta {
    #[allow(dead_code)]
    total: Option<u32>,
}

#[derive(Debug, Deserialize)]
struct WttjJob {
    uuid: String,
    slug: Option<String>,
    name: String,              // titre du poste
    #[serde(rename = "officeName")]
    office_name: Option<String>,
    #[serde(rename = "contractType")]
    contract_type: Option<WttjContractType>,
    #[serde(rename = "remoteLevel")]
    remote_level: Option<String>,
    #[serde(rename = "salaryMin")]
    salary_min: Option<f64>,
    #[serde(rename = "salaryMax")]
    salary_max: Option<f64>,
    #[serde(rename = "salaryPeriod")]
    salary_period: Option<String>,
    #[serde(rename = "publishedAt")]
    published_at: Option<String>,
    description: Option<String>,
    profile: Option<String>,
    tags: Option<Vec<WttjTag>>,
    organization: WttjOrganization,
    #[allow(dead_code)]
    #[serde(rename = "newJobs")]
    new_jobs: Option<bool>,
}

#[derive(Debug, Deserialize)]
struct WttjContractType {
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct WttjTag {
    name: Option<String>,
}

#[derive(Debug, Deserialize)]
struct WttjOrganization {
    name: String,
    slug: Option<String>,
}

#[async_trait]
impl BaseScraper for WttjScraper {
    fn source_name(&self) -> &str {
        "wttj"
    }

    async fn search(&self, params: &SearchParams) -> Result<Vec<RawJob>> {
        let query = params.keywords.join(" ");
        let mut url = format!(
            "https://api.welcometothejungle.com/api/v1/jobs\
             ?query={query}\
             &page=1\
             &per_page={per_page}\
             &language=fr",
            query = urlencoding::encode(&query),
            per_page = params.max_results.min(100),
        );

        if let Some(loc) = &params.location {
            url.push_str(&format!("&aroundQuery={}", urlencoding::encode(loc)));
        }

        if params.remote_only || params.contract_types.iter().any(|c| c == "remote") {
            url.push_str("&remoteLevel[]=full_remote");
        }

        tracing::debug!("WTTJ scraping: {}", url);

        let resp = self.client
            .get(&url)
            .header("Accept", "application/json")
            .header("Accept-Language", "fr-FR,fr;q=0.9")
            .send()
            .await?;

        if !resp.status().is_success() {
            anyhow::bail!("WTTJ API returned {}", resp.status());
        }

        let data: WttjSearchResponse = resp.json().await?;

        let jobs: Vec<RawJob> = data.jobs.into_iter().map(|j| {
            let job_url = if let Some(slug) = &j.slug {
                format!("https://www.welcometothejungle.com/fr/companies/{}/jobs/{}",
                    j.organization.slug.as_deref().unwrap_or("unknown"), slug)
            } else {
                format!("https://www.welcometothejungle.com/fr/jobs/{}", j.uuid)
            };

            let is_remote = j.remote_level.as_deref()
                .map(|r| r.contains("full") || r.contains("remote"))
                .unwrap_or(false);

            let contract_type = j.contract_type.and_then(|c| c.name);

            let description = match (j.description, j.profile) {
                (Some(d), Some(p)) => Some(format!("{}\n\n{}", d, p)),
                (Some(d), None) => Some(d),
                (None, Some(p)) => Some(p),
                _ => None,
            };

            // Extraire les technologies depuis les tags
            let technologies: Vec<String> = j.tags
                .unwrap_or_default()
                .into_iter()
                .filter_map(|t| t.name)
                .collect();

            let salary_text = match (j.salary_min, j.salary_max, &j.salary_period) {
                (Some(min), Some(max), _) => Some(format!("{}-{} €", min as i32, max as i32)),
                (Some(min), None, _) => Some(format!("{}+ €", min as i32)),
                _ => None,
            };

            let posted_at = j.published_at.and_then(|s| {
                DateTime::parse_from_rfc3339(&s).ok().map(|dt| dt.with_timezone(&Utc))
            });

            RawJob {
                external_id: j.uuid,
                url: job_url,
                title: j.name,
                company: j.organization.name,
                location: j.office_name,
                is_remote,
                contract_type,
                salary_text,
                salary_min: j.salary_min.map(|v| v as i32),
                salary_max: j.salary_max.map(|v| v as i32),
                description_raw: description,
                technologies,
                posted_at,
            }
        }).collect();

        tracing::info!("WTTJ: found {} jobs for query '{}'", jobs.len(), query);
        Ok(jobs)
    }
}
