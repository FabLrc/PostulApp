use axum::{
    extract::{Multipart, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

use crate::{api::{err, CurrentUser}, AppState};

/// GET /api/profile
pub async fn get_profile(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> Response {
    let row = sqlx::query("SELECT * FROM user_profiles WHERE user_id = $1")
        .bind(user_id)
        .fetch_optional(&state.db)
        .await;

    match row {
        Ok(Some(p)) => Json(json!({
            "id": p.try_get::<Uuid, _>("id").ok(),
            "user_id": p.try_get::<Uuid, _>("user_id").ok(),
            "first_name": p.try_get::<Option<String>, _>("first_name").unwrap_or(None),
            "last_name": p.try_get::<Option<String>, _>("last_name").unwrap_or(None),
            "email_contact": p.try_get::<Option<String>, _>("email_contact").unwrap_or(None),
            "phone": p.try_get::<Option<String>, _>("phone").unwrap_or(None),
            "address_city": p.try_get::<Option<String>, _>("address_city").unwrap_or(None),
            "address_country": p.try_get::<String, _>("address_country").unwrap_or_else(|_| "FR".into()),
            "linkedin_url": p.try_get::<Option<String>, _>("linkedin_url").unwrap_or(None),
            "portfolio_url": p.try_get::<Option<String>, _>("portfolio_url").unwrap_or(None),
            "github_url": p.try_get::<Option<String>, _>("github_url").unwrap_or(None),
            "nationality": p.try_get::<Option<String>, _>("nationality").unwrap_or(None),
            "drivers_license": p.try_get::<Vec<String>, _>("drivers_license").unwrap_or_default(),
            "headline": p.try_get::<Option<String>, _>("headline").unwrap_or(None),
            "professional_summary": p.try_get::<Option<String>, _>("professional_summary").unwrap_or(None),
            "career_objective": p.try_get::<Option<String>, _>("career_objective").unwrap_or(None),
            "unique_value": p.try_get::<Option<String>, _>("unique_value").unwrap_or(None),
            "what_i_dont_want": p.try_get::<Option<String>, _>("what_i_dont_want").unwrap_or(None),
            "culture_preferences": p.try_get::<Option<String>, _>("culture_preferences").unwrap_or(None),
            "target_job_titles": p.try_get::<Vec<String>, _>("target_job_titles").unwrap_or_default(),
            "target_sectors": p.try_get::<Vec<String>, _>("target_sectors").unwrap_or_default(),
            "job_keywords": p.try_get::<Vec<String>, _>("job_keywords").unwrap_or_default(),
            "excluded_keywords": p.try_get::<Vec<String>, _>("excluded_keywords").unwrap_or_default(),
            "blacklisted_companies": p.try_get::<Vec<String>, _>("blacklisted_companies").unwrap_or_default(),
            "target_companies": p.try_get::<Vec<String>, _>("target_companies").unwrap_or_default(),
            "preferred_locations": p.try_get::<Vec<String>, _>("preferred_locations").unwrap_or_default(),
            "remote_preference": p.try_get::<Option<String>, _>("remote_preference").unwrap_or(None),
            "relocation_ok": p.try_get::<bool, _>("relocation_ok").unwrap_or(false),
            "relocation_countries": p.try_get::<Vec<String>, _>("relocation_countries").unwrap_or_default(),
            "preferred_contract_types": p.try_get::<Vec<String>, _>("preferred_contract_types").unwrap_or_default(),
            "salary_min": p.try_get::<Option<i32>, _>("salary_min").unwrap_or(None),
            "salary_max": p.try_get::<Option<i32>, _>("salary_max").unwrap_or(None),
            "salary_currency": p.try_get::<String, _>("salary_currency").unwrap_or_else(|_| "EUR".into()),
            "daily_rate_min": p.try_get::<Option<i32>, _>("daily_rate_min").unwrap_or(None),
            "daily_rate_max": p.try_get::<Option<i32>, _>("daily_rate_max").unwrap_or(None),
            "notice_period_days": p.try_get::<Option<i32>, _>("notice_period_days").unwrap_or(None),
            "application_language": p.try_get::<String, _>("application_language").unwrap_or_else(|_| "fr".into()),
            "cover_letter_tone": p.try_get::<String, _>("cover_letter_tone").unwrap_or_else(|_| "balanced".into()),
            "preferred_reply_email": p.try_get::<Option<String>, _>("preferred_reply_email").unwrap_or(None),
            "base_cover_letter": p.try_get::<Option<String>, _>("base_cover_letter").unwrap_or(None),
            "profile_completeness": p.try_get::<i32, _>("profile_completeness").unwrap_or(0),
            "cv_last_updated": p.try_get::<Option<chrono::DateTime<chrono::Utc>>, _>("cv_last_updated").unwrap_or(None),
        })).into_response(),
        Ok(None) => err(StatusCode::NOT_FOUND, "Profile not found"),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// PATCH /api/profile
pub async fn update_profile(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Json(body): Json<serde_json::Value>,
) -> Response {
    let result = sqlx::query(
        r#"
        UPDATE user_profiles SET
            first_name = COALESCE($2, first_name),
            last_name = COALESCE($3, last_name),
            email_contact = COALESCE($4, email_contact),
            phone = COALESCE($5, phone),
            address_city = COALESCE($6, address_city),
            address_country = COALESCE($7, address_country),
            linkedin_url = COALESCE($8, linkedin_url),
            portfolio_url = COALESCE($9, portfolio_url),
            github_url = COALESCE($10, github_url),
            nationality = COALESCE($11, nationality),
            headline = COALESCE($12, headline),
            professional_summary = COALESCE($13, professional_summary),
            career_objective = COALESCE($14, career_objective),
            unique_value = COALESCE($15, unique_value),
            what_i_dont_want = COALESCE($16, what_i_dont_want),
            culture_preferences = COALESCE($17, culture_preferences),
            remote_preference = COALESCE($18, remote_preference),
            relocation_ok = COALESCE($19, relocation_ok),
            salary_min = COALESCE($20, salary_min),
            salary_max = COALESCE($21, salary_max),
            salary_currency = COALESCE($22, salary_currency),
            daily_rate_min = COALESCE($23, daily_rate_min),
            daily_rate_max = COALESCE($24, daily_rate_max),
            notice_period_days = COALESCE($25, notice_period_days),
            application_language = COALESCE($26, application_language),
            cover_letter_tone = COALESCE($27, cover_letter_tone),
            preferred_reply_email = COALESCE($28, preferred_reply_email),
            base_cover_letter = COALESCE($29, base_cover_letter),
            updated_at = NOW()
        WHERE user_id = $1
        "#,
    )
    .bind(user_id)
    .bind(body["first_name"].as_str())
    .bind(body["last_name"].as_str())
    .bind(body["email_contact"].as_str())
    .bind(body["phone"].as_str())
    .bind(body["address_city"].as_str())
    .bind(body["address_country"].as_str())
    .bind(body["linkedin_url"].as_str())
    .bind(body["portfolio_url"].as_str())
    .bind(body["github_url"].as_str())
    .bind(body["nationality"].as_str())
    .bind(body["headline"].as_str())
    .bind(body["professional_summary"].as_str())
    .bind(body["career_objective"].as_str())
    .bind(body["unique_value"].as_str())
    .bind(body["what_i_dont_want"].as_str())
    .bind(body["culture_preferences"].as_str())
    .bind(body["remote_preference"].as_str())
    .bind(body["relocation_ok"].as_bool())
    .bind(body["salary_min"].as_i64().map(|v| v as i32))
    .bind(body["salary_max"].as_i64().map(|v| v as i32))
    .bind(body["salary_currency"].as_str())
    .bind(body["daily_rate_min"].as_i64().map(|v| v as i32))
    .bind(body["daily_rate_max"].as_i64().map(|v| v as i32))
    .bind(body["notice_period_days"].as_i64().map(|v| v as i32))
    .bind(body["application_language"].as_str())
    .bind(body["cover_letter_tone"].as_str())
    .bind(body["preferred_reply_email"].as_str())
    .bind(body["base_cover_letter"].as_str())
    .execute(&state.db)
    .await;

    // Mettre à jour les arrays si présents
    let array_fields: &[(&str, &str)] = &[
        ("job_keywords", "job_keywords"),
        ("target_job_titles", "target_job_titles"),
        ("preferred_locations", "preferred_locations"),
        ("excluded_keywords", "excluded_keywords"),
        ("blacklisted_companies", "blacklisted_companies"),
        ("target_companies", "target_companies"),
        ("preferred_contract_types", "preferred_contract_types"),
        ("target_sectors", "target_sectors"),
    ];

    for (json_key, col) in array_fields {
        if let Some(arr) = body[*json_key].as_array() {
            let vals: Vec<String> = arr.iter()
                .filter_map(|v| v.as_str().map(|s| s.to_string()))
                .collect();
            let _ = sqlx::query(&format!(
                "UPDATE user_profiles SET {} = $1 WHERE user_id = $2", col
            ))
            .bind(&vals)
            .bind(user_id)
            .execute(&state.db)
            .await;
        }
    }

    // Recalculer la complétude du profil
    let _ = sqlx::query(
        r#"
        UPDATE user_profiles SET profile_completeness = LEAST(100, (
            (CASE WHEN first_name IS NOT NULL AND first_name != '' THEN 8 ELSE 0 END) +
            (CASE WHEN last_name IS NOT NULL AND last_name != '' THEN 8 ELSE 0 END) +
            (CASE WHEN email_contact IS NOT NULL THEN 5 ELSE 0 END) +
            (CASE WHEN phone IS NOT NULL THEN 3 ELSE 0 END) +
            (CASE WHEN headline IS NOT NULL AND headline != '' THEN 8 ELSE 0 END) +
            (CASE WHEN professional_summary IS NOT NULL AND professional_summary != '' THEN 10 ELSE 0 END) +
            (CASE WHEN career_objective IS NOT NULL AND career_objective != '' THEN 5 ELSE 0 END) +
            (CASE WHEN cv_file_path IS NOT NULL THEN 15 ELSE 0 END) +
            (CASE WHEN array_length(job_keywords, 1) > 0 THEN 8 ELSE 0 END) +
            (CASE WHEN array_length(target_job_titles, 1) > 0 THEN 8 ELSE 0 END) +
            (CASE WHEN array_length(preferred_locations, 1) > 0 THEN 8 ELSE 0 END) +
            (CASE WHEN preferred_reply_email IS NOT NULL THEN 5 ELSE 0 END) +
            (CASE WHEN base_cover_letter IS NOT NULL AND base_cover_letter != '' THEN 9 ELSE 0 END)
        )) WHERE user_id = $1
        "#,
    )
    .bind(user_id)
    .execute(&state.db)
    .await;

    match result {
        Ok(_) => Json(json!({"updated": true})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

/// POST /api/profile/cv
pub async fn upload_cv(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    mut multipart: Multipart,
) -> Response {
    let mut file_data: Option<Vec<u8>> = None;
    let file_ext = "pdf".to_string();

    while let Ok(Some(field)) = multipart.next_field().await {
        if field.name() == Some("cv") {
            let content_type = field.content_type().unwrap_or("application/pdf").to_string();
            if !content_type.contains("pdf") {
                return err(StatusCode::BAD_REQUEST, "Only PDF files are accepted");
            }
            let data = field.bytes().await.unwrap_or_default();
            let max_size = state.config.max_upload_size_mb as usize * 1024 * 1024;
            if data.len() > max_size {
                return err(StatusCode::PAYLOAD_TOO_LARGE, "File too large");
            }
            file_data = Some(data.to_vec());
            break;
        }
    }

    let data = match file_data {
        Some(d) => d,
        None => return err(StatusCode::BAD_REQUEST, "No CV file provided"),
    };

    let path = match state.files.store_cv(user_id, &data, &file_ext).await {
        Ok(p) => p,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    let _ = sqlx::query(
        "UPDATE user_profiles SET cv_file_path = $1, cv_last_updated = NOW() WHERE user_id = $2",
    )
    .bind(&path)
    .bind(user_id)
    .execute(&state.db)
    .await;

    Json(json!({"message": "CV uploaded successfully", "path": path})).into_response()
}
