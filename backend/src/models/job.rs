use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ScrapingSource {
    pub id: Uuid,
    pub name: String,
    pub base_url: String,
    pub is_enabled: bool,
    pub rate_limit_rps: f64,
    pub config: Value,
    pub last_scraped_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ScrapingRun {
    pub id: Uuid,
    pub source_id: Uuid,
    pub user_id: Uuid,
    pub status: String,
    pub jobs_found: i32,
    pub jobs_new: i32,
    pub error: Option<String>,
    pub started_at: DateTime<Utc>,
    pub completed_at: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Job {
    pub id: Uuid,
    pub source_id: Uuid,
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
    pub posted_at: Option<DateTime<Utc>>,
    pub scraped_at: DateTime<Utc>,
    pub content_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserJob {
    pub id: Uuid,
    pub user_id: Uuid,
    pub job_id: Uuid,
    pub status: String,
    pub relevance_score: Option<f64>,
    pub rejection_reason: Option<String>,
    pub user_notes: Option<String>,
    pub reviewed_at: Option<DateTime<Utc>>,
    pub created_at: DateTime<Utc>,
}

/// Status possible pour user_jobs
#[allow(dead_code)]
pub const STATUS_PENDING: &str = "pending";
#[allow(dead_code)]
pub const STATUS_ACCEPTED: &str = "accepted";
#[allow(dead_code)]
pub const STATUS_REJECTED: &str = "rejected";
#[allow(dead_code)]
pub const STATUS_GENERATING: &str = "generating";
#[allow(dead_code)]
pub const STATUS_READY: &str = "ready";
#[allow(dead_code)]
pub const STATUS_SUBMITTING: &str = "submitting";
#[allow(dead_code)]
pub const STATUS_APPLIED: &str = "applied";
#[allow(dead_code)]
pub const STATUS_FAILED: &str = "failed";
