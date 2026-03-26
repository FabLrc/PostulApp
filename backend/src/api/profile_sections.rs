use axum::{
    extract::{Path, State},
    http::StatusCode,
    response::{IntoResponse, Json, Response},
};
use serde_json::json;
use sqlx::Row;
use uuid::Uuid;

use crate::{api::{err, CurrentUser}, AppState};

/// Parse une date au format YYYY-MM-DD ou YYYY-MM (complété en YYYY-MM-01)
fn parse_date(s: &str) -> Option<chrono::NaiveDate> {
    s.parse::<chrono::NaiveDate>().ok().or_else(|| {
        chrono::NaiveDate::parse_from_str(&format!("{}-01", s), "%Y-%m-%d").ok()
    })
}

// ============================================================
// SKILLS
// ============================================================

pub async fn list_skills(State(state): State<AppState>, CurrentUser(user_id): CurrentUser) -> Response {
    match sqlx::query(
        "SELECT id, name, category, level, years_experience, is_primary FROM skills WHERE user_id = $1 ORDER BY is_primary DESC, name"
    ).bind(user_id).fetch_all(&state.db).await {
        Ok(rows) => {
            let items: Vec<serde_json::Value> = rows.iter().map(|r| json!({
                "id": r.try_get::<Uuid, _>("id").ok(),
                "name": r.try_get::<String, _>("name").unwrap_or_default(),
                "category": r.try_get::<Option<String>, _>("category").unwrap_or(None),
                "level": r.try_get::<Option<String>, _>("level").unwrap_or(None),
                "years_experience": r.try_get::<Option<i32>, _>("years_experience").unwrap_or(None),
                "is_primary": r.try_get::<bool, _>("is_primary").unwrap_or(false),
            })).collect();
            Json(serde_json::Value::Array(items)).into_response()
        }
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn create_skill(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Json(body): Json<serde_json::Value>) -> Response {
    match sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO skills (user_id, name, category, level, years_experience, is_primary) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id"
    ).bind(user_id)
    .bind(body["name"].as_str().unwrap_or(""))
    .bind(body["category"].as_str())
    .bind(body["level"].as_str())
    .bind(body["years_experience"].as_i64().map(|v| v as i32))
    .bind(body["is_primary"].as_bool().unwrap_or(false))
    .fetch_one(&state.db).await {
        Ok(id) => Json(json!({"id": id})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn update_skill(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Path(id): Path<Uuid>, Json(body): Json<serde_json::Value>) -> Response {
    match sqlx::query(
        "UPDATE skills SET name = COALESCE($3, name), category = COALESCE($4, category), level = COALESCE($5, level), years_experience = COALESCE($6, years_experience), is_primary = COALESCE($7, is_primary) WHERE id = $1 AND user_id = $2"
    ).bind(id).bind(user_id)
    .bind(body["name"].as_str())
    .bind(body["category"].as_str())
    .bind(body["level"].as_str())
    .bind(body["years_experience"].as_i64().map(|v| v as i32))
    .bind(body["is_primary"].as_bool())
    .execute(&state.db).await {
        Ok(_) => Json(json!({"updated": true})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn delete_skill(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Path(id): Path<Uuid>) -> Response {
    let _ = sqlx::query("DELETE FROM skills WHERE id = $1 AND user_id = $2").bind(id).bind(user_id).execute(&state.db).await;
    Json(json!({"deleted": true})).into_response()
}

// ============================================================
// EXPERIENCES
// ============================================================

pub async fn list_experiences(State(state): State<AppState>, CurrentUser(user_id): CurrentUser) -> Response {
    match sqlx::query(
        "SELECT id, company_name, job_title, employment_type, location, is_remote, start_date, end_date, description, achievements, technologies, managed_people FROM experiences WHERE user_id = $1 ORDER BY COALESCE(start_date, '9999-01-01') DESC"
    ).bind(user_id).fetch_all(&state.db).await {
        Ok(rows) => {
            let items: Vec<serde_json::Value> = rows.iter().map(|r| json!({
                "id": r.try_get::<Uuid, _>("id").ok(),
                "company_name": r.try_get::<String, _>("company_name").unwrap_or_default(),
                "job_title": r.try_get::<String, _>("job_title").unwrap_or_default(),
                "employment_type": r.try_get::<Option<String>, _>("employment_type").unwrap_or(None),
                "location": r.try_get::<Option<String>, _>("location").unwrap_or(None),
                "is_remote": r.try_get::<bool, _>("is_remote").unwrap_or(false),
                "start_date": r.try_get::<Option<chrono::NaiveDate>, _>("start_date").unwrap_or(None).map(|d| d.to_string()),
                "end_date": r.try_get::<Option<chrono::NaiveDate>, _>("end_date").unwrap_or(None).map(|d| d.to_string()),
                "description": r.try_get::<Option<String>, _>("description").unwrap_or(None),
                "achievements": r.try_get::<Vec<String>, _>("achievements").unwrap_or_default(),
                "technologies": r.try_get::<Vec<String>, _>("technologies").unwrap_or_default(),
                "managed_people": r.try_get::<i32, _>("managed_people").unwrap_or(0),
            })).collect();
            Json(serde_json::Value::Array(items)).into_response()
        }
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn create_experience(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Json(body): Json<serde_json::Value>) -> Response {
    let start_date = body["start_date"].as_str().and_then(|s| parse_date(s));
    let end_date = body["end_date"].as_str().and_then(|s| parse_date(s));
    let achievements: Vec<String> = body["achievements"].as_array().map(|a| {
        a.iter().filter_map(|v| v.as_str().map(String::from)).collect()
    }).unwrap_or_default();
    let technologies: Vec<String> = body["technologies"].as_array().map(|a| {
        a.iter().filter_map(|v| v.as_str().map(String::from)).collect()
    }).unwrap_or_default();

    match sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO experiences (user_id, company_name, job_title, employment_type, location, is_remote, start_date, end_date, description, achievements, technologies, managed_people) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9, $10, $11, $12) RETURNING id"
    ).bind(user_id)
    .bind(body["company_name"].as_str().unwrap_or(""))
    .bind(body["job_title"].as_str().unwrap_or(""))
    .bind(body["employment_type"].as_str())
    .bind(body["location"].as_str())
    .bind(body["is_remote"].as_bool().unwrap_or(false))
    .bind(start_date)
    .bind(end_date)
    .bind(body["description"].as_str())
    .bind(&achievements)
    .bind(&technologies)
    .bind(body["managed_people"].as_i64().unwrap_or(0) as i32)
    .fetch_one(&state.db).await {
        Ok(id) => Json(json!({"id": id})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn update_experience(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Path(id): Path<Uuid>, Json(body): Json<serde_json::Value>) -> Response {
    let start_date = body["start_date"].as_str().and_then(|s| parse_date(s));
    let end_date = body["end_date"].as_str().and_then(|s| parse_date(s));
    let achievements: Option<Vec<String>> = body["achievements"].as_array().map(|a| {
        a.iter().filter_map(|v| v.as_str().map(String::from)).collect()
    });
    let technologies: Option<Vec<String>> = body["technologies"].as_array().map(|a| {
        a.iter().filter_map(|v| v.as_str().map(String::from)).collect()
    });

    match sqlx::query(
        "UPDATE experiences SET company_name = COALESCE($3, company_name), job_title = COALESCE($4, job_title), employment_type = COALESCE($5, employment_type), location = COALESCE($6, location), is_remote = COALESCE($7, is_remote), start_date = COALESCE($8, start_date), end_date = COALESCE($9, end_date), description = COALESCE($10, description), achievements = COALESCE($11, achievements), technologies = COALESCE($12, technologies), managed_people = COALESCE($13, managed_people) WHERE id = $1 AND user_id = $2"
    ).bind(id).bind(user_id)
    .bind(body["company_name"].as_str())
    .bind(body["job_title"].as_str())
    .bind(body["employment_type"].as_str())
    .bind(body["location"].as_str())
    .bind(body["is_remote"].as_bool())
    .bind(start_date)
    .bind(end_date)
    .bind(body["description"].as_str())
    .bind(achievements)
    .bind(technologies)
    .bind(body["managed_people"].as_i64().map(|v| v as i32))
    .execute(&state.db).await {
        Ok(_) => Json(json!({"updated": true})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn delete_experience(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Path(id): Path<Uuid>) -> Response {
    let _ = sqlx::query("DELETE FROM experiences WHERE id = $1 AND user_id = $2").bind(id).bind(user_id).execute(&state.db).await;
    Json(json!({"deleted": true})).into_response()
}

// ============================================================
// EDUCATIONS
// ============================================================

pub async fn list_educations(State(state): State<AppState>, CurrentUser(user_id): CurrentUser) -> Response {
    match sqlx::query(
        "SELECT id, institution_name, degree_type, degree_title, specialization, start_date, end_date, mention FROM educations WHERE user_id = $1 ORDER BY COALESCE(end_date, '9999-01-01') DESC"
    ).bind(user_id).fetch_all(&state.db).await {
        Ok(rows) => {
            let items: Vec<serde_json::Value> = rows.iter().map(|r| json!({
                "id": r.try_get::<Uuid, _>("id").ok(),
                "institution_name": r.try_get::<String, _>("institution_name").unwrap_or_default(),
                "degree_type": r.try_get::<Option<String>, _>("degree_type").unwrap_or(None),
                "degree_title": r.try_get::<Option<String>, _>("degree_title").unwrap_or(None),
                "specialization": r.try_get::<Option<String>, _>("specialization").unwrap_or(None),
                "start_date": r.try_get::<Option<chrono::NaiveDate>, _>("start_date").unwrap_or(None).map(|d| d.to_string()),
                "end_date": r.try_get::<Option<chrono::NaiveDate>, _>("end_date").unwrap_or(None).map(|d| d.to_string()),
                "mention": r.try_get::<Option<String>, _>("mention").unwrap_or(None),
            })).collect();
            Json(serde_json::Value::Array(items)).into_response()
        }
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn create_education(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Json(body): Json<serde_json::Value>) -> Response {
    let start_date = body["start_date"].as_str().and_then(|s| parse_date(s));
    let end_date = body["end_date"].as_str().and_then(|s| parse_date(s));

    match sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO educations (user_id, institution_name, degree_type, degree_title, specialization, start_date, end_date, mention) VALUES ($1, $2, $3, $4, $5, $6, $7, $8) RETURNING id"
    ).bind(user_id)
    .bind(body["institution_name"].as_str().unwrap_or(""))
    .bind(body["degree_type"].as_str())
    .bind(body["degree_title"].as_str())
    .bind(body["specialization"].as_str())
    .bind(start_date)
    .bind(end_date)
    .bind(body["mention"].as_str())
    .fetch_one(&state.db).await {
        Ok(id) => Json(json!({"id": id})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn update_education(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Path(id): Path<Uuid>, Json(body): Json<serde_json::Value>) -> Response {
    let start_date = body["start_date"].as_str().and_then(|s| parse_date(s));
    let end_date = body["end_date"].as_str().and_then(|s| parse_date(s));

    match sqlx::query(
        "UPDATE educations SET institution_name = COALESCE($3, institution_name), degree_type = COALESCE($4, degree_type), degree_title = COALESCE($5, degree_title), specialization = COALESCE($6, specialization), start_date = COALESCE($7, start_date), end_date = COALESCE($8, end_date), mention = COALESCE($9, mention) WHERE id = $1 AND user_id = $2"
    ).bind(id).bind(user_id)
    .bind(body["institution_name"].as_str())
    .bind(body["degree_type"].as_str())
    .bind(body["degree_title"].as_str())
    .bind(body["specialization"].as_str())
    .bind(start_date)
    .bind(end_date)
    .bind(body["mention"].as_str())
    .execute(&state.db).await {
        Ok(_) => Json(json!({"updated": true})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn delete_education(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Path(id): Path<Uuid>) -> Response {
    let _ = sqlx::query("DELETE FROM educations WHERE id = $1 AND user_id = $2").bind(id).bind(user_id).execute(&state.db).await;
    Json(json!({"deleted": true})).into_response()
}

// ============================================================
// LANGUAGES
// ============================================================

pub async fn list_languages(State(state): State<AppState>, CurrentUser(user_id): CurrentUser) -> Response {
    match sqlx::query(
        "SELECT id, language_name, level, certification_name, certification_score FROM languages WHERE user_id = $1 ORDER BY language_name"
    ).bind(user_id).fetch_all(&state.db).await {
        Ok(rows) => {
            let items: Vec<serde_json::Value> = rows.iter().map(|r| json!({
                "id": r.try_get::<Uuid, _>("id").ok(),
                "language_name": r.try_get::<String, _>("language_name").unwrap_or_default(),
                "level": r.try_get::<Option<String>, _>("level").unwrap_or(None),
                "certification_name": r.try_get::<Option<String>, _>("certification_name").unwrap_or(None),
                "certification_score": r.try_get::<Option<String>, _>("certification_score").unwrap_or(None),
            })).collect();
            Json(serde_json::Value::Array(items)).into_response()
        }
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn create_language(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Json(body): Json<serde_json::Value>) -> Response {
    match sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO languages (user_id, language_name, level, certification_name, certification_score) VALUES ($1, $2, $3, $4, $5) RETURNING id"
    ).bind(user_id)
    .bind(body["language_name"].as_str().unwrap_or(""))
    .bind(body["level"].as_str())
    .bind(body["certification_name"].as_str())
    .bind(body["certification_score"].as_str())
    .fetch_one(&state.db).await {
        Ok(id) => Json(json!({"id": id})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn update_language(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Path(id): Path<Uuid>, Json(body): Json<serde_json::Value>) -> Response {
    match sqlx::query(
        "UPDATE languages SET language_name = COALESCE($3, language_name), level = COALESCE($4, level), certification_name = COALESCE($5, certification_name), certification_score = COALESCE($6, certification_score) WHERE id = $1 AND user_id = $2"
    ).bind(id).bind(user_id)
    .bind(body["language_name"].as_str())
    .bind(body["level"].as_str())
    .bind(body["certification_name"].as_str())
    .bind(body["certification_score"].as_str())
    .execute(&state.db).await {
        Ok(_) => Json(json!({"updated": true})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn delete_language(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Path(id): Path<Uuid>) -> Response {
    let _ = sqlx::query("DELETE FROM languages WHERE id = $1 AND user_id = $2").bind(id).bind(user_id).execute(&state.db).await;
    Json(json!({"deleted": true})).into_response()
}

// ============================================================
// CERTIFICATIONS
// ============================================================

pub async fn list_certifications(State(state): State<AppState>, CurrentUser(user_id): CurrentUser) -> Response {
    match sqlx::query(
        "SELECT id, name, issuing_org, obtained_date, expiry_date, credential_url FROM certifications WHERE user_id = $1 ORDER BY obtained_date DESC NULLS LAST"
    ).bind(user_id).fetch_all(&state.db).await {
        Ok(rows) => {
            let items: Vec<serde_json::Value> = rows.iter().map(|r| json!({
                "id": r.try_get::<Uuid, _>("id").ok(),
                "name": r.try_get::<String, _>("name").unwrap_or_default(),
                "issuing_org": r.try_get::<Option<String>, _>("issuing_org").unwrap_or(None),
                "obtained_date": r.try_get::<Option<chrono::NaiveDate>, _>("obtained_date").unwrap_or(None).map(|d| d.to_string()),
                "expiry_date": r.try_get::<Option<chrono::NaiveDate>, _>("expiry_date").unwrap_or(None).map(|d| d.to_string()),
                "credential_url": r.try_get::<Option<String>, _>("credential_url").unwrap_or(None),
            })).collect();
            Json(serde_json::Value::Array(items)).into_response()
        }
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn create_certification(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Json(body): Json<serde_json::Value>) -> Response {
    let obtained_date = body["obtained_date"].as_str().and_then(|s| parse_date(s));
    let expiry_date = body["expiry_date"].as_str().and_then(|s| parse_date(s));

    match sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO certifications (user_id, name, issuing_org, obtained_date, expiry_date, credential_url) VALUES ($1, $2, $3, $4, $5, $6) RETURNING id"
    ).bind(user_id)
    .bind(body["name"].as_str().unwrap_or(""))
    .bind(body["issuing_org"].as_str())
    .bind(obtained_date)
    .bind(expiry_date)
    .bind(body["credential_url"].as_str())
    .fetch_one(&state.db).await {
        Ok(id) => Json(json!({"id": id})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn update_certification(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Path(id): Path<Uuid>, Json(body): Json<serde_json::Value>) -> Response {
    let obtained_date = body["obtained_date"].as_str().and_then(|s| parse_date(s));
    let expiry_date = body["expiry_date"].as_str().and_then(|s| parse_date(s));

    match sqlx::query(
        "UPDATE certifications SET name = COALESCE($3, name), issuing_org = COALESCE($4, issuing_org), obtained_date = COALESCE($5, obtained_date), expiry_date = COALESCE($6, expiry_date), credential_url = COALESCE($7, credential_url) WHERE id = $1 AND user_id = $2"
    ).bind(id).bind(user_id)
    .bind(body["name"].as_str())
    .bind(body["issuing_org"].as_str())
    .bind(obtained_date)
    .bind(expiry_date)
    .bind(body["credential_url"].as_str())
    .execute(&state.db).await {
        Ok(_) => Json(json!({"updated": true})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn delete_certification(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Path(id): Path<Uuid>) -> Response {
    let _ = sqlx::query("DELETE FROM certifications WHERE id = $1 AND user_id = $2").bind(id).bind(user_id).execute(&state.db).await;
    Json(json!({"deleted": true})).into_response()
}

// ============================================================
// PROJECTS
// ============================================================

pub async fn list_projects(State(state): State<AppState>, CurrentUser(user_id): CurrentUser) -> Response {
    match sqlx::query(
        "SELECT id, name, description, role, technologies, url_github, url_live, impact, is_featured FROM projects WHERE user_id = $1 ORDER BY is_featured DESC, name"
    ).bind(user_id).fetch_all(&state.db).await {
        Ok(rows) => {
            let items: Vec<serde_json::Value> = rows.iter().map(|r| json!({
                "id": r.try_get::<Uuid, _>("id").ok(),
                "name": r.try_get::<String, _>("name").unwrap_or_default(),
                "description": r.try_get::<Option<String>, _>("description").unwrap_or(None),
                "role": r.try_get::<Option<String>, _>("role").unwrap_or(None),
                "technologies": r.try_get::<Vec<String>, _>("technologies").unwrap_or_default(),
                "url_github": r.try_get::<Option<String>, _>("url_github").unwrap_or(None),
                "url_live": r.try_get::<Option<String>, _>("url_live").unwrap_or(None),
                "impact": r.try_get::<Option<String>, _>("impact").unwrap_or(None),
                "is_featured": r.try_get::<bool, _>("is_featured").unwrap_or(false),
            })).collect();
            Json(serde_json::Value::Array(items)).into_response()
        }
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn create_project(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Json(body): Json<serde_json::Value>) -> Response {
    let technologies: Vec<String> = body["technologies"].as_array().map(|a| {
        a.iter().filter_map(|v| v.as_str().map(String::from)).collect()
    }).unwrap_or_default();

    match sqlx::query_scalar::<_, Uuid>(
        "INSERT INTO projects (user_id, name, description, role, technologies, url_github, url_live, impact, is_featured) VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9) RETURNING id"
    ).bind(user_id)
    .bind(body["name"].as_str().unwrap_or(""))
    .bind(body["description"].as_str())
    .bind(body["role"].as_str())
    .bind(&technologies)
    .bind(body["url_github"].as_str())
    .bind(body["url_live"].as_str())
    .bind(body["impact"].as_str())
    .bind(body["is_featured"].as_bool().unwrap_or(false))
    .fetch_one(&state.db).await {
        Ok(id) => Json(json!({"id": id})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn update_project(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Path(id): Path<Uuid>, Json(body): Json<serde_json::Value>) -> Response {
    let technologies: Option<Vec<String>> = body["technologies"].as_array().map(|a| {
        a.iter().filter_map(|v| v.as_str().map(String::from)).collect()
    });

    match sqlx::query(
        "UPDATE projects SET name = COALESCE($3, name), description = COALESCE($4, description), role = COALESCE($5, role), technologies = COALESCE($6, technologies), url_github = COALESCE($7, url_github), url_live = COALESCE($8, url_live), impact = COALESCE($9, impact), is_featured = COALESCE($10, is_featured) WHERE id = $1 AND user_id = $2"
    ).bind(id).bind(user_id)
    .bind(body["name"].as_str())
    .bind(body["description"].as_str())
    .bind(body["role"].as_str())
    .bind(technologies)
    .bind(body["url_github"].as_str())
    .bind(body["url_live"].as_str())
    .bind(body["impact"].as_str())
    .bind(body["is_featured"].as_bool())
    .execute(&state.db).await {
        Ok(_) => Json(json!({"updated": true})).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

pub async fn delete_project(State(state): State<AppState>, CurrentUser(user_id): CurrentUser, Path(id): Path<Uuid>) -> Response {
    let _ = sqlx::query("DELETE FROM projects WHERE id = $1 AND user_id = $2").bind(id).bind(user_id).execute(&state.db).await;
    Json(json!({"deleted": true})).into_response()
}
