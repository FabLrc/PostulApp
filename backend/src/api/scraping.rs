use axum::{
    extract::State,
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

use crate::{api::{err, CurrentUser}, AppState};

/// POST /api/scraping/trigger
/// Déclenche un scraping WTTJ pour l'utilisateur courant
pub async fn trigger_scraping(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> Response {
    let db = state.db.clone();
    tokio::spawn(async move {
        let job = crate::tasks::scrape::ScrapeJob {
            user_id,
            source_name: "wttj".to_string(),
        };
        if let Err(e) = crate::tasks::scrape::run_scrape(job, db).await {
            tracing::error!("Scrape task failed: {}", e);
        }
    });
    Json(json!({ "message": "Scraping démarré", "source": "wttj" })).into_response()
}

/// GET /api/scraping/runs
/// Liste les derniers runs de scraping pour l'utilisateur courant
pub async fn list_runs(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> Response {
    match sqlx::query(
        r#"
        SELECT sr.id, ss.name AS source_name, sr.status,
               sr.jobs_found, sr.jobs_new, sr.error,
               sr.started_at, sr.completed_at
        FROM scraping_runs sr
        JOIN scraping_sources ss ON ss.id = sr.source_id
        WHERE sr.user_id = $1
        ORDER BY sr.started_at DESC
        LIMIT 20
        "#,
    )
    .bind(user_id)
    .fetch_all(&state.db)
    .await
    {
        Ok(rows) => {
            let items: Vec<serde_json::Value> = rows
                .iter()
                .map(|r| {
                    json!({
                        "id": r.try_get::<Uuid, _>("id").ok(),
                        "source_name": r.try_get::<String, _>("source_name").unwrap_or_default(),
                        "status": r.try_get::<String, _>("status").unwrap_or_default(),
                        "jobs_found": r.try_get::<i32, _>("jobs_found").unwrap_or(0),
                        "jobs_new": r.try_get::<i32, _>("jobs_new").unwrap_or(0),
                        "error": r.try_get::<Option<String>, _>("error").unwrap_or(None),
                        "started_at": r.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("started_at")
                            .unwrap_or(None).map(|d| d.to_rfc3339()),
                        "completed_at": r.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("completed_at")
                            .unwrap_or(None).map(|d| d.to_rfc3339()),
                    })
                })
                .collect();
            Json(json!({ "runs": items })).into_response()
        }
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}
