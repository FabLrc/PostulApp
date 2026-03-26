use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Application {
    pub id: Uuid,
    pub user_job_id: Uuid,
    pub generated_cover_letter: Option<String>,
    pub generated_email_subject: Option<String>,
    pub generated_email_body: Option<String>,
    pub ai_model_used: Option<String>,
    pub ai_tokens_used: Option<i32>,
    pub generation_prompt: Option<String>,
    pub submission_method: String,
    pub submission_target: Option<String>,
    pub submission_status: String,
    pub submission_error: Option<String>,
    pub submitted_at: Option<DateTime<Utc>>,
    pub response_received_at: Option<DateTime<Utc>>,
    pub response_type: Option<String>,
    pub notes: Option<String>,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct ApplicationEvent {
    pub id: Uuid,
    pub application_id: Uuid,
    pub event_type: String,
    pub description: Option<String>,
    pub created_at: DateTime<Utc>,
}

#[derive(Debug, Deserialize)]
pub struct UpdateApplicationDto {
    pub generated_cover_letter: Option<String>,
    pub generated_email_subject: Option<String>,
    pub generated_email_body: Option<String>,
    pub submission_target: Option<String>,
    pub notes: Option<String>,
}
