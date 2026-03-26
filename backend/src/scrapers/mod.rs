pub mod wttj;

use anyhow::Result;
use async_trait::async_trait;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone)]
pub struct SearchParams {
    pub keywords: Vec<String>,
    pub location: Option<String>,
    pub remote_only: bool,
    pub contract_types: Vec<String>,
    pub max_results: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RawJob {
    pub external_id: String,
    pub url: String,
    pub title: String,
    pub company: String,
    pub location: Option<String>,
    pub is_remote: bool,
    pub contract_type: Option<String>,
    pub salary_text: Option<String>,
    pub salary_min: Option<i32>,
    pub salary_max: Option<i32>,
    pub description_raw: Option<String>,
    pub technologies: Vec<String>,
    pub posted_at: Option<chrono::DateTime<chrono::Utc>>,
}

#[async_trait]
pub trait BaseScraper: Send + Sync {
    #[allow(dead_code)]
    fn source_name(&self) -> &str;
    async fn search(&self, params: &SearchParams) -> Result<Vec<RawJob>>;
}
