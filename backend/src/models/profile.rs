use chrono::{DateTime, NaiveDate, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct UserProfile {
    pub id: Uuid,
    pub user_id: Uuid,
    // Identity
    pub first_name: Option<String>,
    pub last_name: Option<String>,
    pub email_contact: Option<String>,
    pub phone: Option<String>,
    pub address_city: Option<String>,
    pub address_country: String,
    pub linkedin_url: Option<String>,
    pub portfolio_url: Option<String>,
    pub github_url: Option<String>,
    pub date_of_birth: Option<NaiveDate>,
    pub nationality: Option<String>,
    pub drivers_license: Vec<String>,
    // Professional summary
    pub headline: Option<String>,
    pub professional_summary: Option<String>,
    pub career_objective: Option<String>,
    pub unique_value: Option<String>,
    pub what_i_dont_want: Option<String>,
    pub culture_preferences: Option<String>,
    // Job search preferences
    pub target_job_titles: Vec<String>,
    pub target_sectors: Vec<String>,
    pub job_keywords: Vec<String>,
    pub excluded_keywords: Vec<String>,
    pub blacklisted_companies: Vec<String>,
    pub target_companies: Vec<String>,
    pub preferred_locations: Vec<String>,
    pub remote_preference: Option<String>,
    pub relocation_ok: bool,
    pub relocation_countries: Vec<String>,
    pub preferred_contract_types: Vec<String>,
    pub salary_min: Option<i32>,
    pub salary_max: Option<i32>,
    pub salary_currency: String,
    pub daily_rate_min: Option<i32>,
    pub daily_rate_max: Option<i32>,
    pub available_from: Option<NaiveDate>,
    pub notice_period_days: Option<i32>,
    // Application settings
    pub application_language: String,
    pub cover_letter_tone: String,
    pub preferred_reply_email: Option<String>,
    // Documents
    pub cv_file_path: Option<String>,
    pub cv_last_updated: Option<DateTime<Utc>>,
    pub base_cover_letter: Option<String>,
    // Meta
    pub profile_completeness: i32,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Skill {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub category: String,
    pub level: String,
    pub years_experience: Option<i32>,
    pub last_used_year: Option<i32>,
    pub is_primary: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Experience {
    pub id: Uuid,
    pub user_id: Uuid,
    pub company_name: String,
    pub company_sector: Option<String>,
    pub company_size: Option<String>,
    pub job_title: String,
    pub employment_type: String,
    pub location: Option<String>,
    pub is_remote: bool,
    pub start_date: NaiveDate,
    pub end_date: Option<NaiveDate>,
    pub description: Option<String>,
    pub achievements: Vec<String>,
    pub technologies: Vec<String>,
    pub team_size: Option<i32>,
    pub managed_people: i32,
    pub project_type: Option<String>,
    pub confidential: bool,
    pub display_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Education {
    pub id: Uuid,
    pub user_id: Uuid,
    pub institution_name: String,
    pub institution_location: Option<String>,
    pub degree_type: String,
    pub degree_title: String,
    pub specialization: Option<String>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub mention: Option<String>,
    pub gpa: Option<String>,
    pub thesis_title: Option<String>,
    pub notable_projects: Option<String>,
    pub honors: Option<String>,
    pub display_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Language {
    pub id: Uuid,
    pub user_id: Uuid,
    pub language_name: String,
    pub level: String,
    pub certification_name: Option<String>,
    pub certification_score: Option<String>,
    pub certification_year: Option<i32>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Certification {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub issuing_org: String,
    pub obtained_date: Option<NaiveDate>,
    pub expiry_date: Option<NaiveDate>,
    pub credential_id: Option<String>,
    pub credential_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Project {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub description: Option<String>,
    pub role: Option<String>,
    pub technologies: Vec<String>,
    pub url_github: Option<String>,
    pub url_live: Option<String>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
    pub impact: Option<String>,
    pub is_featured: bool,
    pub display_order: i32,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct Publication {
    pub id: Uuid,
    pub user_id: Uuid,
    pub title: String,
    pub publication_type: String,
    pub publication_or_event: Option<String>,
    pub date: Option<NaiveDate>,
    pub url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct VolunteerWork {
    pub id: Uuid,
    pub user_id: Uuid,
    pub organization: String,
    pub role: String,
    pub description: Option<String>,
    pub start_date: Option<NaiveDate>,
    pub end_date: Option<NaiveDate>,
}

#[derive(Debug, Clone, Serialize, Deserialize, sqlx::FromRow)]
pub struct CoverLetterTemplate {
    pub id: Uuid,
    pub user_id: Uuid,
    pub name: String,
    pub content: String,
    pub is_default: bool,
    pub created_at: DateTime<Utc>,
}
