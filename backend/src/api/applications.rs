use axum::{
    extract::{Path, Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde::Deserialize;
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

use crate::{api::{err, CurrentUser}, models::application::UpdateApplicationDto, AppState};

#[derive(Debug, Deserialize)]
pub struct ApplicationsQuery {
    #[allow(dead_code)]
    pub status: Option<String>,
    pub page: Option<i64>,
    pub limit: Option<i64>,
}

/// GET /api/applications
pub async fn list_applications(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Query(params): Query<ApplicationsQuery>,
) -> Response {
    let page = params.page.unwrap_or(1).max(1);
    let limit = params.limit.unwrap_or(20).min(100);
    let offset = (page - 1) * limit;

    let rows = sqlx::query(
        r#"
        SELECT a.id, a.submission_status, a.submitted_at, a.response_type,
               uj.status as user_job_status,
               j.title, j.company
        FROM applications a
        JOIN user_jobs uj ON uj.id = a.user_job_id
        JOIN jobs j ON j.id = uj.job_id
        WHERE uj.user_id = $1
        ORDER BY a.created_at DESC
        LIMIT $2 OFFSET $3
        "#,
    )
    .bind(user_id)
    .bind(limit)
    .bind(offset)
    .fetch_all(&state.db)
    .await;

    match rows {
        Ok(rows) => {
            let items: Vec<serde_json::Value> = rows.iter().map(|r| json!({
                "id": r.try_get::<Uuid, _>("id").ok(),
                "submission_status": r.try_get::<String, _>("submission_status").ok(),
                "submitted_at": r.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("submitted_at").unwrap_or(None),
                "response_type": r.try_get::<Option<String>, _>("response_type").unwrap_or(None),
                "user_job_status": r.try_get::<String, _>("user_job_status").ok(),
                "job_title": r.try_get::<String, _>("title").ok(),
                "company": r.try_get::<String, _>("company").ok(),
            })).collect();
            Json(json!({"items": items, "page": page})).into_response()
        }
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// GET /api/applications/:id
pub async fn get_application(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(app_id): Path<Uuid>,
) -> Response {
    let row = sqlx::query(
        r#"
        SELECT a.id, a.generated_cover_letter, a.generated_email_subject,
               a.generated_email_body, a.submission_method, a.submission_target,
               a.submission_status, a.submitted_at, a.response_type, a.notes,
               j.title, j.company, j.url as job_url,
               uj.status as user_job_status
        FROM applications a
        JOIN user_jobs uj ON uj.id = a.user_job_id
        JOIN jobs j ON j.id = uj.job_id
        WHERE a.id = $1 AND uj.user_id = $2
        "#,
    )
    .bind(app_id)
    .bind(user_id)
    .fetch_optional(&state.db)
    .await;

    match row {
        Ok(Some(r)) => Json(json!({
            "id": r.try_get::<Uuid, _>("id").ok(),
            "generated_cover_letter": r.try_get::<Option<String>, _>("generated_cover_letter").unwrap_or(None),
            "generated_email_subject": r.try_get::<Option<String>, _>("generated_email_subject").unwrap_or(None),
            "generated_email_body": r.try_get::<Option<String>, _>("generated_email_body").unwrap_or(None),
            "submission_method": r.try_get::<String, _>("submission_method").ok(),
            "submission_target": r.try_get::<Option<String>, _>("submission_target").unwrap_or(None),
            "submission_status": r.try_get::<String, _>("submission_status").ok(),
            "submitted_at": r.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("submitted_at").unwrap_or(None),
            "response_type": r.try_get::<Option<String>, _>("response_type").unwrap_or(None),
            "notes": r.try_get::<Option<String>, _>("notes").unwrap_or(None),
            "job_title": r.try_get::<String, _>("title").ok(),
            "company": r.try_get::<String, _>("company").ok(),
            "job_url": r.try_get::<String, _>("job_url").ok(),
            "user_job_status": r.try_get::<String, _>("user_job_status").ok(),
        })).into_response(),
        Ok(None) => err(StatusCode::NOT_FOUND, "Application not found"),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// POST /api/applications/:user_job_id/generate
pub async fn trigger_generation(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(user_job_id): Path<Uuid>,
) -> Response {
    let job_row = sqlx::query(
        r#"
        SELECT uj.id, uj.status, j.title, j.company, j.description_raw
        FROM user_jobs uj
        JOIN jobs j ON j.id = uj.job_id
        WHERE uj.id = $1 AND uj.user_id = $2
        "#,
    )
    .bind(user_job_id)
    .bind(user_id)
    .fetch_optional(&state.db)
    .await;

    let row = match job_row {
        Ok(Some(r)) => r,
        Ok(None) => return err(StatusCode::NOT_FOUND, "Job not found"),
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    let status: String = row.try_get("status").unwrap_or_default();
    if status != "accepted" {
        return err(StatusCode::BAD_REQUEST, "Job must be in 'accepted' state to generate documents");
    }

    let _ = sqlx::query("UPDATE user_jobs SET status = 'generating' WHERE id = $1")
        .bind(user_job_id)
        .execute(&state.db)
        .await;

    let app_id: Uuid = match sqlx::query_scalar(
        r#"
        INSERT INTO applications (user_job_id) VALUES ($1)
        ON CONFLICT (user_job_id) DO UPDATE SET updated_at = NOW()
        RETURNING id
        "#,
    )
    .bind(user_job_id)
    .fetch_one(&state.db)
    .await {
        Ok(id) => id,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    let db = state.db.clone();
    let config = (*state.config).clone();
    tokio::spawn(async move {
        let gen_job = crate::tasks::generate::GenerateJob {
            application_id: app_id,
            user_job_id,
            user_id,
        };
        if let Err(e) = crate::tasks::generate::run_generate(gen_job, db, config).await {
            tracing::error!("Generation task failed for application {}: {}", app_id, e);
        }
    });

    Json(json!({
        "application_id": app_id,
        "status": "generating",
        "message": "Generation started. Check back shortly."
    })).into_response()
}

/// PATCH /api/applications/:id
pub async fn update_application(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(app_id): Path<Uuid>,
    Json(dto): Json<UpdateApplicationDto>,
) -> Response {
    let result = sqlx::query(
        r#"
        UPDATE applications a
        SET
            generated_cover_letter = COALESCE($3, a.generated_cover_letter),
            generated_email_subject = COALESCE($4, a.generated_email_subject),
            generated_email_body = COALESCE($5, a.generated_email_body),
            submission_target = COALESCE($6, a.submission_target),
            notes = COALESCE($7, a.notes),
            updated_at = NOW()
        FROM user_jobs uj
        WHERE a.id = $1 AND a.user_job_id = uj.id AND uj.user_id = $2
        "#,
    )
    .bind(app_id)
    .bind(user_id)
    .bind(dto.generated_cover_letter.as_deref())
    .bind(dto.generated_email_subject.as_deref())
    .bind(dto.generated_email_body.as_deref())
    .bind(dto.submission_target.as_deref())
    .bind(dto.notes.as_deref())
    .execute(&state.db)
    .await;

    match result {
        Ok(r) if r.rows_affected() > 0 => Json(json!({"updated": true})).into_response(),
        Ok(_) => err(StatusCode::NOT_FOUND, "Application not found"),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// POST /api/applications/:id/submit
pub async fn submit_application(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(app_id): Path<Uuid>,
) -> Response {
    let row = sqlx::query(
        r#"
        SELECT a.id, a.generated_email_body, a.generated_email_subject,
               a.submission_target, a.submission_status, uj.id as user_job_id
        FROM applications a
        JOIN user_jobs uj ON uj.id = a.user_job_id
        WHERE a.id = $1 AND uj.user_id = $2
        "#,
    )
    .bind(app_id)
    .bind(user_id)
    .fetch_optional(&state.db)
    .await;

    let r = match row {
        Ok(Some(r)) => r,
        Ok(None) => return err(StatusCode::NOT_FOUND, "Application not found"),
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    let submission_status: String = r.try_get("submission_status").unwrap_or_default();
    if submission_status == "sent" {
        return err(StatusCode::CONFLICT, "Application already submitted");
    }

    let submission_target: Option<String> = r.try_get("submission_target").unwrap_or(None);
    if submission_target.is_none() {
        return err(StatusCode::BAD_REQUEST, "No submission target (email) configured");
    }

    let user_job_id: Uuid = r.try_get("user_job_id").unwrap_or_default();
    let _ = sqlx::query("UPDATE user_jobs SET status = 'submitting' WHERE id = $1")
        .bind(user_job_id)
        .execute(&state.db)
        .await;

    let db = state.db.clone();
    let config = (*state.config).clone();
    tokio::spawn(async move {
        let sub_job = crate::tasks::submit::SubmitJob {
            application_id: app_id,
            user_job_id,
            user_id,
        };
        if let Err(e) = crate::tasks::submit::run_submit(sub_job, db, config).await {
            tracing::error!("Submit task failed for application {}: {}", app_id, e);
        }
    });

    Json(json!({"status": "submitting", "message": "Submission started."})).into_response()
}

/// GET /api/applications/:id/events
pub async fn get_events(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Path(app_id): Path<Uuid>,
) -> Response {
    let rows = sqlx::query(
        r#"
        SELECT ae.id, ae.event_type, ae.description, ae.created_at
        FROM application_events ae
        JOIN applications a ON a.id = ae.application_id
        JOIN user_jobs uj ON uj.id = a.user_job_id
        WHERE ae.application_id = $1 AND uj.user_id = $2
        ORDER BY ae.created_at ASC
        "#,
    )
    .bind(app_id)
    .bind(user_id)
    .fetch_all(&state.db)
    .await;

    match rows {
        Ok(rows) => {
            let events: Vec<serde_json::Value> = rows.iter().map(|r| json!({
                "id": r.try_get::<Uuid, _>("id").ok(),
                "event_type": r.try_get::<String, _>("event_type").ok(),
                "description": r.try_get::<Option<String>, _>("description").unwrap_or(None),
                "created_at": r.try_get::<chrono::DateTime<chrono::Utc>, _>("created_at").ok(),
            })).collect();
            Json(json!({"events": events})).into_response()
        }
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}
