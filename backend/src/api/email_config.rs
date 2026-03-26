use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Redirect, Response},
};
use chrono::Utc;
use serde::Deserialize;
use serde_json::json;
use sqlx::Row;

use crate::{
    api::{err, CurrentUser},
    services::{
        auth as auth_service,
        email::SmtpEmailSender,
        encryption::Encryptor,
    },
    AppState,
};

// ============================================================
// GET /api/user/email-config
// Retourne la config actuelle (sans le mot de passe en clair)
// ============================================================

pub async fn get_email_config(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> Response {
    let row = sqlx::query(
        "SELECT provider, smtp_host, smtp_port, smtp_username, smtp_from_name, smtp_from_email,
                google_email, google_token_expires_at
         FROM user_email_configs WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await;

    match row {
        Ok(Some(r)) => {
            let provider: String = r.try_get("provider").unwrap_or_default();
            Json(json!({
                "configured": true,
                "provider": provider,
                "smtp": if provider == "smtp" { json!({
                    "host": r.try_get::<Option<String>, _>("smtp_host").unwrap_or(None),
                    "port": r.try_get::<Option<i32>, _>("smtp_port").unwrap_or(None),
                    "username": r.try_get::<Option<String>, _>("smtp_username").unwrap_or(None),
                    "from_name": r.try_get::<Option<String>, _>("smtp_from_name").unwrap_or(None),
                    "from_email": r.try_get::<Option<String>, _>("smtp_from_email").unwrap_or(None),
                }) } else { json!(null) },
                "google": if provider == "google" { json!({
                    "email": r.try_get::<Option<String>, _>("google_email").unwrap_or(None),
                    "token_expires_at": r.try_get::<Option<chrono::DateTime<Utc>>, _>("google_token_expires_at").unwrap_or(None),
                }) } else { json!(null) },
            }))
            .into_response()
        }
        Ok(None) => Json(json!({ "configured": false })).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

// ============================================================
// PUT /api/user/email-config/smtp
// Sauvegarde ou met à jour la configuration SMTP
// ============================================================

#[derive(Debug, Deserialize)]
pub struct SmtpConfigDto {
    pub host: String,
    pub port: u16,
    pub username: String,
    pub password: String,
    pub from_name: String,
    pub from_email: String,
}

pub async fn upsert_smtp_config(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
    Json(dto): Json<SmtpConfigDto>,
) -> Response {
    let encryptor = Encryptor::new(&state.config.jwt_secret);
    let password_enc = match encryptor.encrypt(&dto.password) {
        Ok(enc) => enc,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    let result = sqlx::query(
        r#"
        INSERT INTO user_email_configs
            (user_id, provider, smtp_host, smtp_port, smtp_username,
             smtp_password_enc, smtp_from_name, smtp_from_email)
        VALUES ($1, 'smtp', $2, $3, $4, $5, $6, $7)
        ON CONFLICT (user_id) DO UPDATE SET
            provider          = 'smtp',
            smtp_host         = EXCLUDED.smtp_host,
            smtp_port         = EXCLUDED.smtp_port,
            smtp_username     = EXCLUDED.smtp_username,
            smtp_password_enc = EXCLUDED.smtp_password_enc,
            smtp_from_name    = EXCLUDED.smtp_from_name,
            smtp_from_email   = EXCLUDED.smtp_from_email,
            -- Efface les champs Google si on repasse en SMTP
            google_email              = NULL,
            google_access_token       = NULL,
            google_refresh_token      = NULL,
            google_token_expires_at   = NULL,
            updated_at        = NOW()
        "#,
    )
    .bind(user_id)
    .bind(&dto.host)
    .bind(dto.port as i32)
    .bind(&dto.username)
    .bind(&password_enc)
    .bind(&dto.from_name)
    .bind(&dto.from_email)
    .execute(&state.db)
    .await;

    match result {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

// ============================================================
// POST /api/user/email-config/smtp/test
// Envoie un email de test à l'utilisateur lui-même
// ============================================================

pub async fn test_smtp_config(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> Response {
    // Récupère la config SMTP
    let row = sqlx::query(
        "SELECT smtp_host, smtp_port, smtp_username, smtp_password_enc,
                smtp_from_name, smtp_from_email
         FROM user_email_configs WHERE user_id = $1 AND provider = 'smtp'",
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await;

    let row = match row {
        Ok(Some(r)) => r,
        Ok(None) => return err(StatusCode::BAD_REQUEST, "No SMTP configuration found"),
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    let host: String = row.try_get("smtp_host").unwrap_or_default();
    let port: i32 = row.try_get("smtp_port").unwrap_or(587);
    let username: String = row.try_get("smtp_username").unwrap_or_default();
    let password_enc: String = row.try_get("smtp_password_enc").unwrap_or_default();
    let from_name: String = row.try_get("smtp_from_name").unwrap_or_default();
    let from_email: String = row.try_get("smtp_from_email").unwrap_or_default();

    let encryptor = Encryptor::new(&state.config.jwt_secret);
    let password = match encryptor.decrypt(&password_enc) {
        Ok(p) => p,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    let sender = match SmtpEmailSender::new(
        &host,
        port as u16,
        &username,
        &password,
        &from_name,
        &from_email,
    ) {
        Ok(s) => s,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    match sender
        .send_application(
            &from_email, // envoie à soi-même
            "Test PostulApp — Configuration email",
            "Félicitations ! Votre configuration SMTP est fonctionnelle.\n\nPostulApp enverra vos candidatures depuis cette adresse.",
            None,
            None,
        )
        .await
    {
        Ok(_) => Json(json!({ "ok": true, "message": "Email de test envoyé" })).into_response(),
        Err(e) => err(StatusCode::BAD_GATEWAY, &format!("SMTP error: {}", e)),
    }
}

// ============================================================
// DELETE /api/user/email-config
// Supprime la configuration email
// ============================================================

pub async fn delete_email_config(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> Response {
    match sqlx::query("DELETE FROM user_email_configs WHERE user_id = $1")
        .bind(user_id)
        .execute(&state.db)
        .await
    {
        Ok(_) => Json(json!({ "ok": true })).into_response(),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}

// ============================================================
// GET /api/auth/google/email
// Retourne l'URL d'autorisation Google OAuth2
// (le state = JWT de l'utilisateur pour l'identifier au callback)
// ============================================================

pub async fn google_email_auth_url(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> Response {
    let client_id = match &state.config.google_client_id {
        Some(id) => id.clone(),
        None => return err(StatusCode::SERVICE_UNAVAILABLE, "Google OAuth not configured (GOOGLE_CLIENT_ID missing)"),
    };

    // Crée un token JWT de courte durée comme état OAuth
    // Ce token sera vérifié dans le callback pour identifier l'utilisateur
    let state_token = match auth_service::create_oauth_state_token(user_id, &state.config) {
        Ok(t) => t,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    let redirect_uri = &state.config.google_redirect_uri;
    let scope = "https://www.googleapis.com/auth/gmail.send";

    let url = format!(
        "https://accounts.google.com/o/oauth2/v2/auth\
         ?client_id={client_id}\
         &redirect_uri={redirect_uri}\
         &response_type=code\
         &scope={scope}\
         &access_type=offline\
         &prompt=consent\
         &state={state_token}",
        client_id = urlencoding::encode(&client_id),
        redirect_uri = urlencoding::encode(redirect_uri),
        scope = urlencoding::encode(scope),
        state_token = urlencoding::encode(&state_token),
    );

    Json(json!({ "url": url })).into_response()
}

// ============================================================
// GET /api/auth/google/email/callback
// Callback Google OAuth — échange le code, stocke les tokens
// ============================================================

#[derive(Debug, Deserialize)]
pub struct GoogleCallbackParams {
    pub code: Option<String>,
    pub state: Option<String>,
    pub error: Option<String>,
}

pub async fn google_email_callback(
    State(state): State<AppState>,
    Query(params): Query<GoogleCallbackParams>,
) -> Response {
    // Gère les erreurs d'autorisation Google
    if let Some(error) = &params.error {
        let redirect = format!("{}/settings?error={}", state.config.app_base_url, urlencoding::encode(error));
        return Redirect::temporary(&redirect).into_response();
    }

    let code = match &params.code {
        Some(c) => c.clone(),
        None => {
            let redirect = format!("{}/settings?error=missing_code", state.config.app_base_url);
            return Redirect::temporary(&redirect).into_response();
        }
    };

    let state_token = match &params.state {
        Some(s) => s.clone(),
        None => {
            let redirect = format!("{}/settings?error=missing_state", state.config.app_base_url);
            return Redirect::temporary(&redirect).into_response();
        }
    };

    // Vérifie le state JWT pour récupérer l'user_id
    let user_id = match auth_service::verify_oauth_state_token(&state_token, &state.config) {
        Ok(id) => id,
        Err(_) => {
            let redirect = format!("{}/settings?error=invalid_state", state.config.app_base_url);
            return Redirect::temporary(&redirect).into_response();
        }
    };

    let client_id = match &state.config.google_client_id {
        Some(id) => id.clone(),
        None => {
            let redirect = format!("{}/settings?error=google_not_configured", state.config.app_base_url);
            return Redirect::temporary(&redirect).into_response();
        }
    };
    let client_secret = match &state.config.google_client_secret {
        Some(s) => s.clone(),
        None => {
            let redirect = format!("{}/settings?error=google_not_configured", state.config.app_base_url);
            return Redirect::temporary(&redirect).into_response();
        }
    };

    // Échange le code contre des tokens
    let http = reqwest::Client::new();
    let token_resp = http
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("code", code.as_str()),
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("redirect_uri", state.config.google_redirect_uri.as_str()),
            ("grant_type", "authorization_code"),
        ])
        .send()
        .await;

    let token_body = match token_resp {
        Ok(r) if r.status().is_success() => match r.json::<serde_json::Value>().await {
            Ok(b) => b,
            Err(_) => {
                let redirect = format!("{}/settings?error=token_parse_failed", state.config.app_base_url);
                return Redirect::temporary(&redirect).into_response();
            }
        },
        _ => {
            let redirect = format!("{}/settings?error=token_exchange_failed", state.config.app_base_url);
            return Redirect::temporary(&redirect).into_response();
        }
    };

    let access_token = match token_body["access_token"].as_str() {
        Some(t) => t.to_string(),
        None => {
            let redirect = format!("{}/settings?error=no_access_token", state.config.app_base_url);
            return Redirect::temporary(&redirect).into_response();
        }
    };
    let refresh_token = match token_body["refresh_token"].as_str() {
        Some(t) => t.to_string(),
        None => {
            let redirect = format!("{}/settings?error=no_refresh_token", state.config.app_base_url);
            return Redirect::temporary(&redirect).into_response();
        }
    };
    let expires_in = token_body["expires_in"].as_i64().unwrap_or(3600);
    let token_expires_at = Utc::now() + chrono::Duration::seconds(expires_in);

    // Récupère l'email Google de l'utilisateur
    let profile_resp = http
        .get("https://www.googleapis.com/oauth2/v2/userinfo")
        .bearer_auth(&access_token)
        .send()
        .await;

    let google_email = match profile_resp {
        Ok(r) if r.status().is_success() => {
            match r.json::<serde_json::Value>().await {
                Ok(p) => p["email"].as_str().unwrap_or("").to_string(),
                Err(_) => String::new(),
            }
        }
        _ => String::new(),
    };

    // Sauvegarde en DB
    let save_result = sqlx::query(
        r#"
        INSERT INTO user_email_configs
            (user_id, provider, google_email, google_access_token,
             google_refresh_token, google_token_expires_at)
        VALUES ($1, 'google', $2, $3, $4, $5)
        ON CONFLICT (user_id) DO UPDATE SET
            provider                = 'google',
            google_email            = EXCLUDED.google_email,
            google_access_token     = EXCLUDED.google_access_token,
            google_refresh_token    = EXCLUDED.google_refresh_token,
            google_token_expires_at = EXCLUDED.google_token_expires_at,
            -- Efface les champs SMTP si on repasse en Google
            smtp_host         = NULL,
            smtp_port         = NULL,
            smtp_username     = NULL,
            smtp_password_enc = NULL,
            smtp_from_name    = NULL,
            smtp_from_email   = NULL,
            updated_at        = NOW()
        "#,
    )
    .bind(user_id)
    .bind(&google_email)
    .bind(&access_token)
    .bind(&refresh_token)
    .bind(token_expires_at)
    .execute(&state.db)
    .await;

    let redirect = if save_result.is_ok() {
        format!("{}/settings?google_connected=true", state.config.app_base_url)
    } else {
        format!("{}/settings?error=db_save_failed", state.config.app_base_url)
    };

    Redirect::temporary(&redirect).into_response()
}

// ============================================================
// POST /api/user/email-config/google/test
// Envoie un email de test via Gmail API
// ============================================================

pub async fn test_google_config(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> Response {
    use crate::tasks::submit::build_email_provider;
    use crate::services::email::EmailProvider;

    let provider = match build_email_provider(user_id, &state.db, &state.config).await {
        Ok(p) => p,
        Err(e) => return err(StatusCode::BAD_REQUEST, &e.to_string()),
    };

    let gmail = match provider {
        EmailProvider::Gmail(g) => g,
        _ => return err(StatusCode::BAD_REQUEST, "Provider is not Google"),
    };

    let to_email = gmail.from_email().to_string();
    match gmail
        .send_application(
            &to_email,
            "Test PostulApp — Gmail connecté",
            "Félicitations ! Votre compte Gmail est bien connecté à PostulApp.\n\nVos candidatures seront envoyées depuis cette adresse.",
            None,
            None,
        )
        .await
    {
        Ok(_) => Json(json!({ "ok": true, "message": "Email de test envoyé" })).into_response(),
        Err(e) => err(StatusCode::BAD_GATEWAY, &format!("Gmail API error: {}", e)),
    }
}
