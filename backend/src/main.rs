#![recursion_limit = "512"]

mod api;
mod config;
mod db;
mod models;
mod scrapers;
mod services;
mod tasks;

use std::sync::Arc;

use axum::{
    http::Method,
    routing::{get, patch, post},
    Router,
};
use tower_http::{
    cors::{Any, CorsLayer},
    trace::TraceLayer,
};
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use crate::{
    config::Config,
    services::files::FileStorage,
};

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::PgPool,
    pub config: Arc<Config>,
    pub files: Arc<FileStorage>,
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Logging
    tracing_subscriber::registry()
        .with(tracing_subscriber::EnvFilter::try_from_default_env()
            .unwrap_or_else(|_| "postulapp=info,tower_http=info".into()))
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Config
    let config = Config::from_env()?;
    tracing::info!("PostulApp starting...");

    // Database
    let db = db::create_pool(&config.database_url).await?;

    // File storage
    let files = FileStorage::new(&config.upload_dir);
    files.ensure_dirs().await?;

    let state = AppState {
        db: db.clone(),
        config: Arc::new(config.clone()),
        files: Arc::new(files),
    };

    // CORS
    let cors = CorsLayer::new()
        .allow_origin(Any)
        .allow_methods([Method::GET, Method::POST, Method::PATCH, Method::DELETE, Method::OPTIONS])
        .allow_headers(Any);

    // Router
    let app = Router::new()
        // Health check
        .route("/api/health", get(health))

        // Auth
        .route("/api/auth/register", post(api::auth::register))
        .route("/api/auth/login", post(api::auth::login))
        .route("/api/auth/refresh", post(api::auth::refresh))
        .route("/api/auth/me", get(api::auth::me))
        .route("/api/auth/discord", get(api::auth::discord_redirect))
        .route("/api/auth/discord/callback", get(api::auth::discord_callback))
        .route("/api/auth/google/email", get(api::email_config::google_email_auth_url))
        .route("/api/auth/google/email/callback", get(api::email_config::google_email_callback))

        // Email config (par utilisateur)
        .route("/api/user/email-config", get(api::email_config::get_email_config).delete(api::email_config::delete_email_config))
        .route("/api/user/email-config/smtp", axum::routing::put(api::email_config::upsert_smtp_config))
        .route("/api/user/email-config/smtp/test", post(api::email_config::test_smtp_config))
        .route("/api/user/email-config/google/test", post(api::email_config::test_google_config))

        // Profile
        .route("/api/profile", get(api::profile::get_profile).patch(api::profile::update_profile))
        .route("/api/profile/cv", post(api::profile::upload_cv))

        // Jobs
        .route("/api/jobs", get(api::jobs::list_jobs))
        .route("/api/jobs/stats", get(api::jobs::job_stats))
        .route("/api/jobs/bulk-reject", post(api::jobs::bulk_reject))
        .route("/api/jobs/:id", get(api::jobs::get_job))
        .route("/api/jobs/:id/accept", post(api::jobs::accept_job))
        .route("/api/jobs/:id/reject", post(api::jobs::reject_job))

        // Applications
        .route("/api/applications", get(api::applications::list_applications))
        .route("/api/applications/:id", get(api::applications::get_application)
            .patch(api::applications::update_application))
        .route("/api/applications/:user_job_id/generate", post(api::applications::trigger_generation))
        .route("/api/applications/:id/submit", post(api::applications::submit_application))
        .route("/api/applications/:id/events", get(api::applications::get_events))

        // Profile sub-sections
        .route("/api/profile/skills", get(api::profile_sections::list_skills).post(api::profile_sections::create_skill))
        .route("/api/profile/skills/:id", patch(api::profile_sections::update_skill).delete(api::profile_sections::delete_skill))
        .route("/api/profile/experiences", get(api::profile_sections::list_experiences).post(api::profile_sections::create_experience))
        .route("/api/profile/experiences/:id", patch(api::profile_sections::update_experience).delete(api::profile_sections::delete_experience))
        .route("/api/profile/educations", get(api::profile_sections::list_educations).post(api::profile_sections::create_education))
        .route("/api/profile/educations/:id", patch(api::profile_sections::update_education).delete(api::profile_sections::delete_education))
        .route("/api/profile/languages", get(api::profile_sections::list_languages).post(api::profile_sections::create_language))
        .route("/api/profile/languages/:id", patch(api::profile_sections::update_language).delete(api::profile_sections::delete_language))
        .route("/api/profile/certifications", get(api::profile_sections::list_certifications).post(api::profile_sections::create_certification))
        .route("/api/profile/certifications/:id", patch(api::profile_sections::update_certification).delete(api::profile_sections::delete_certification))
        .route("/api/profile/projects", get(api::profile_sections::list_projects).post(api::profile_sections::create_project))
        .route("/api/profile/projects/:id", patch(api::profile_sections::update_project).delete(api::profile_sections::delete_project))

        // Scraping
        .route("/api/scraping/trigger", post(api::scraping::trigger_scraping))
        .route("/api/scraping/runs", get(api::scraping::list_runs))

        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state);

    let addr = "0.0.0.0:8000";
    tracing::info!("Listening on {}", addr);

    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}

async fn health() -> axum::Json<serde_json::Value> {
    axum::Json(serde_json::json!({
        "status": "ok",
        "version": env!("CARGO_PKG_VERSION")
    }))
}
