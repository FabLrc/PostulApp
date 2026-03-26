use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::Deserialize;
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

use crate::{api::{err, CurrentUser}, AppState};

#[derive(Debug, Deserialize)]
pub struct JobsQuery {
    pub status: Option<String>,
    #[allow(dead_code)]
    pub source: Option<String>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

#[derive(Debug, Deserialize)]
pub struct RejectDto {
    pub reason: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct BulkRejectDto {
    pub job_ids: Vec<Uuid>,
    pub reason: Option<String>,
}

/// GET /api/jobs
pub async fn list_jobs(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Query(params): Query<JobsQuery>,
) -> Response {
    let page = params.page.unwrap_or(1).max(1);
    let limit = params.limit.unwrap_or(20).min(100);
    let offset = (page - 1) * limit;
    let status = params.status.as_deref().unwrap_or("pending").to_string();

    // "accepted" tab shows all post-acceptance statuses
    let is_accepted_tab = status == "accepted";

    let (rows, total) = if is_accepted_tab {
        let r = sqlx::query(
            r#"
            SELECT uj.id, j.id as job_id, j.title, j.company, j.location, j.contract_type,
                   j.salary_text, j.is_remote, j.technologies,
                   COALESCE(uj.relevance_score, 0.0) as relevance_score,
                   uj.status, uj.created_at,
                   s.name as source_name,
                   a.id as application_id
            FROM user_jobs uj
            JOIN jobs j ON j.id = uj.job_id
            JOIN scraping_sources s ON s.id = j.source_id
            LEFT JOIN applications a ON a.user_job_id = uj.id
            WHERE uj.user_id = $1
              AND uj.status IN ('accepted', 'generating', 'ready', 'submitting', 'applied', 'failed')
            ORDER BY uj.relevance_score DESC NULLS LAST, uj.created_at DESC
            LIMIT $2 OFFSET $3
            "#,
        )
        .bind(user_id).bind(limit).bind(offset)
        .fetch_all(&state.db).await;

        let t: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM user_jobs WHERE user_id = $1 AND status IN ('accepted', 'generating', 'ready', 'submitting', 'applied', 'failed')",
        )
        .bind(user_id)
        .fetch_one(&state.db).await.unwrap_or(0);

        (r, t)
    } else {
        let r = sqlx::query(
            r#"
            SELECT uj.id, j.id as job_id, j.title, j.company, j.location, j.contract_type,
                   j.salary_text, j.is_remote, j.technologies,
                   COALESCE(uj.relevance_score, 0.0) as relevance_score,
                   uj.status, uj.created_at,
                   s.name as source_name,
                   a.id as application_id
            FROM user_jobs uj
            JOIN jobs j ON j.id = uj.job_id
            JOIN scraping_sources s ON s.id = j.source_id
            LEFT JOIN applications a ON a.user_job_id = uj.id
            WHERE uj.user_id = $1 AND uj.status = $2
            ORDER BY uj.relevance_score DESC NULLS LAST, uj.created_at DESC
            LIMIT $3 OFFSET $4
            "#,
        )
        .bind(user_id).bind(&status).bind(limit).bind(offset)
        .fetch_all(&state.db).await;

        let t: i64 = sqlx::query_scalar(
            "SELECT COUNT(*) FROM user_jobs WHERE user_id = $1 AND status = $2",
        )
        .bind(user_id).bind(&status)
        .fetch_one(&state.db).await.unwrap_or(0);

        (r, t)
    };

    match rows {
        Ok(rows) => {
            let items: Vec<serde_json::Value> = rows.iter().map(|r| {
                let technologies: Vec<String> = r.try_get("technologies").unwrap_or_default();
                json!({
                    "id": r.try_get::<Uuid, _>("id").unwrap_or_default(),
                    "job_id": r.try_get::<Uuid, _>("job_id").unwrap_or_default(),
                    "title": r.try_get::<String, _>("title").unwrap_or_default(),
                    "company": r.try_get::<String, _>("company").unwrap_or_default(),
                    "location": r.try_get::<Option<String>, _>("location").unwrap_or(None),
                    "contract_type": r.try_get::<Option<String>, _>("contract_type").unwrap_or(None),
                    "salary_text": r.try_get::<Option<String>, _>("salary_text").unwrap_or(None),
                    "is_remote": r.try_get::<bool, _>("is_remote").unwrap_or(false),
                    "technologies": technologies,
                    "relevance_score": r.try_get::<f64, _>("relevance_score").unwrap_or(0.0),
                    "status": r.try_get::<String, _>("status").unwrap_or_default(),
                    "source": r.try_get::<String, _>("source_name").unwrap_or_default(),
                    "created_at": r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at").ok(),
                    "application_id": r.try_get::<Option<Uuid>, _>("application_id").unwrap_or(None),
                })
            }).collect();

            Json(json!({
                "items": items,
                "total": total,
                "page": page,
                "limit": limit,
                "pages": ((total as f64) / (limit as f64)).ceil() as i64,
            })).into_response()
        }
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// GET /api/jobs/:id
pub async fn get_job(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(user_job_id): Path<Uuid>,
) -> Response {
    let row = sqlx::query(
        r#"
        SELECT uj.id, uj.status, uj.relevance_score, uj.user_notes, uj.reviewed_at,
               j.id as job_id, j.title, j.company, j.location, j.is_remote,
               j.contract_type, j.salary_text, j.salary_min, j.salary_max,
               j.description_raw, j.technologies, j.posted_at, j.url,
               s.name as source_name
        FROM user_jobs uj
        JOIN jobs j ON j.id = uj.job_id
        JOIN scraping_sources s ON s.id = j.source_id
        WHERE uj.id = $1 AND uj.user_id = $2
        "#,
    )
    .bind(user_job_id)
    .bind(user_id)
    .fetch_optional(&state.db)
    .await;

    match row {
        Ok(Some(r)) => {
            let technologies: Vec<String> = r.try_get("technologies").unwrap_or_default();
            Json(json!({
                "id": r.try_get::<Uuid, _>("id").ok(),
                "status": r.try_get::<String, _>("status").ok(),
                "relevance_score": r.try_get::<Option<f64>, _>("relevance_score").unwrap_or(None),
                "user_notes": r.try_get::<Option<String>, _>("user_notes").unwrap_or(None),
                "reviewed_at": r.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("reviewed_at").unwrap_or(None),
                "job": {
                    "id": r.try_get::<Uuid, _>("job_id").ok(),
                    "title": r.try_get::<String, _>("title").ok(),
                    "company": r.try_get::<String, _>("company").ok(),
                    "location": r.try_get::<Option<String>, _>("location").unwrap_or(None),
                    "is_remote": r.try_get::<bool, _>("is_remote").unwrap_or(false),
                    "contract_type": r.try_get::<Option<String>, _>("contract_type").unwrap_or(None),
                    "salary_text": r.try_get::<Option<String>, _>("salary_text").unwrap_or(None),
                    "salary_min": r.try_get::<Option<i32>, _>("salary_min").unwrap_or(None),
                    "salary_max": r.try_get::<Option<i32>, _>("salary_max").unwrap_or(None),
                    "description_raw": r.try_get::<Option<String>, _>("description_raw").unwrap_or(None),
                    "technologies": technologies,
                    "posted_at": r.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("posted_at").unwrap_or(None),
                    "url": r.try_get::<String, _>("url").ok(),
                    "source": r.try_get::<String, _>("source_name").ok(),
                }
            })).into_response()
        }
        Ok(None) => err(StatusCode::NOT_FOUND, "Job not found"),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// POST /api/jobs/:id/accept
pub async fn accept_job(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(user_job_id): Path<Uuid>,
) -> Response {
    let result = sqlx::query(
        "UPDATE user_jobs SET status = 'accepted', reviewed_at = NOW()
         WHERE id = $1 AND user_id = $2 AND status = 'pending'",
    )
    .bind(user_job_id)
    .bind(user_id)
    .execute(&state.db)
    .await;

    match result {
        Ok(r) if r.rows_affected() > 0 => Json(json!({"status": "accepted"})).into_response(),
        Ok(_) => err(StatusCode::NOT_FOUND, "Job not found or not in pending state"),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// POST /api/jobs/:id/reject
pub async fn reject_job(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(user_job_id): Path<Uuid>,
    Json(dto): Json<RejectDto>,
) -> Response {
    let result = sqlx::query(
        "UPDATE user_jobs SET status = 'rejected', reviewed_at = NOW(), rejection_reason = $3
         WHERE id = $1 AND user_id = $2 AND status = 'pending'",
    )
    .bind(user_job_id)
    .bind(user_id)
    .bind(dto.reason.as_deref())
    .execute(&state.db)
    .await;

    match result {
        Ok(r) if r.rows_affected() > 0 => Json(json!({"status": "rejected"})).into_response(),
        Ok(_) => err(StatusCode::NOT_FOUND, "Job not found or not in pending state"),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// POST /api/jobs/bulk-reject
pub async fn bulk_reject(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Json(dto): Json<BulkRejectDto>,
) -> Response {
    let result = sqlx::query(
        "UPDATE user_jobs SET status = 'rejected', reviewed_at = NOW(), rejection_reason = $3
         WHERE id = ANY($1) AND user_id = $2 AND status = 'pending'",
    )
    .bind(&dto.job_ids)
    .bind(user_id)
    .bind(dto.reason.as_deref())
    .execute(&state.db)
    .await;

    match result {
        Ok(r) => Json(json!({"rejected": r.rows_affected()})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// GET /api/jobs/stats
pub async fn job_stats(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> Response {
    // Aggregate post-acceptance statuses under "accepted" for the UI
    let rows = sqlx::query(
        r#"
        SELECT
            CASE WHEN status IN ('accepted', 'generating', 'ready', 'submitting', 'applied', 'failed')
                 THEN 'accepted'
                 ELSE status
            END as status_group,
            COUNT(*) as count
        FROM user_jobs
        WHERE user_id = $1
        GROUP BY status_group
        "#,
    )
    .bind(user_id)
    .fetch_all(&state.db)
    .await;

    match rows {
        Ok(rows) => {
            let mut map = serde_json::Map::new();
            for r in &rows {
                let status: String = r.try_get("status_group").unwrap_or_default();
                let count: i64 = r.try_get("count").unwrap_or(0);
                map.insert(status, json!(count));
            }
            Json(serde_json::Value::Object(map)).into_response()
        }
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}
