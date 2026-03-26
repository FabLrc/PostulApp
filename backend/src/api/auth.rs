use axum::{
    extract::{Query, State},
    http::StatusCode,
    response::{IntoResponse, Json, Redirect, Response},
};
use serde::Deserialize;
use serde_json::json;
use uuid::Uuid;

use crate::{
    api::{err, CurrentUser},
    services::auth as auth_service,
    AppState,
};

// ============================================================
// DTOs
// ============================================================

#[derive(Debug, Deserialize)]
pub struct RegisterDto {
    pub email: String,
    pub password: String,
    pub display_name: String,
}

#[derive(Debug, Deserialize)]
pub struct LoginDto {
    pub email: String,
    pub password: String,
}

#[derive(Debug, Deserialize)]
pub struct RefreshDto {
    pub refresh_token: String,
}

#[derive(Debug, Deserialize)]
pub struct DiscordCallbackQuery {
    pub code: String,
    #[allow(dead_code)]
    pub state: Option<String>,
}

// ============================================================
// HANDLERS
// ============================================================

/// POST /api/auth/register
pub async fn register(
    State(state): State<AppState>,
    Json(dto): Json<RegisterDto>,
) -> Response {
    if dto.email.is_empty() || dto.password.is_empty() || dto.display_name.is_empty() {
        return err(StatusCode::BAD_REQUEST, "Email, password and display_name are required");
    }

    if dto.password.len() < 8 {
        return err(StatusCode::BAD_REQUEST, "Password must be at least 8 characters");
    }

    // Vérifier si l'email existe déjà
    let existing = sqlx::query_scalar::<_, i64>(
        "SELECT COUNT(*) FROM users WHERE email = $1"
    )
    .bind(&dto.email)
    .fetch_one(&state.db)
    .await;

    match existing {
        Ok(count) if count > 0 => return err(StatusCode::CONFLICT, "Email already registered"),
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
        _ => {}
    }

    let hashed = match auth_service::hash_password(&dto.password) {
        Ok(h) => h,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    let user_id: Uuid = match sqlx::query_scalar(
        "INSERT INTO users (email, hashed_password, display_name) VALUES ($1, $2, $3) RETURNING id"
    )
    .bind(&dto.email)
    .bind(&hashed)
    .bind(&dto.display_name)
    .fetch_one(&state.db)
    .await {
        Ok(id) => id,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    // Créer un profil vide
    let _ = sqlx::query(
        "INSERT INTO user_profiles (user_id) VALUES ($1) ON CONFLICT DO NOTHING"
    )
    .bind(user_id)
    .execute(&state.db)
    .await;

    let tokens = match auth_service::create_token_pair(user_id, &state.config) {
        Ok(t) => t,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    (StatusCode::CREATED, Json(json!({
        "user_id": user_id,
        "access_token": tokens.access_token,
        "refresh_token": tokens.refresh_token,
        "expires_in": tokens.expires_in,
    }))).into_response()
}

/// POST /api/auth/login
pub async fn login(
    State(state): State<AppState>,
    Json(dto): Json<LoginDto>,
) -> Response {
    let row = sqlx::query_as::<_, (Uuid, Option<String>, bool)>(
        "SELECT id, hashed_password, is_active FROM users WHERE email = $1"
    )
    .bind(&dto.email)
    .fetch_optional(&state.db)
    .await;

    let (user_id, hashed_password, is_active) = match row {
        Ok(Some(r)) => r,
        Ok(None) => return err(StatusCode::UNAUTHORIZED, "Invalid credentials"),
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    if !is_active {
        return err(StatusCode::FORBIDDEN, "Account is disabled");
    }

    let hash = match hashed_password {
        Some(h) => h,
        None => return err(StatusCode::UNAUTHORIZED, "Please use Discord login for this account"),
    };

    match auth_service::verify_password(&dto.password, &hash) {
        Ok(true) => {}
        Ok(false) => return err(StatusCode::UNAUTHORIZED, "Invalid credentials"),
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }

    let tokens = match auth_service::create_token_pair(user_id, &state.config) {
        Ok(t) => t,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    Json(json!({
        "user_id": user_id,
        "access_token": tokens.access_token,
        "refresh_token": tokens.refresh_token,
        "expires_in": tokens.expires_in,
    })).into_response()
}

/// POST /api/auth/refresh
pub async fn refresh(
    State(state): State<AppState>,
    Json(dto): Json<RefreshDto>,
) -> Response {
    let claims = match auth_service::verify_token(&dto.refresh_token, &state.config) {
        Ok(c) => c,
        Err(_) => return err(StatusCode::UNAUTHORIZED, "Invalid or expired refresh token"),
    };

    if claims.token_type != "refresh" {
        return err(StatusCode::UNAUTHORIZED, "Not a refresh token");
    }

    let user_id = match Uuid::parse_str(&claims.sub) {
        Ok(id) => id,
        Err(_) => return err(StatusCode::UNAUTHORIZED, "Invalid token"),
    };

    // Vérifier que l'utilisateur existe toujours
    let is_active = sqlx::query_scalar::<_, bool>(
        "SELECT is_active FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await
    .unwrap_or(None)
    .unwrap_or(false);

    if !is_active {
        return err(StatusCode::FORBIDDEN, "Account is disabled");
    }

    let tokens = match auth_service::create_token_pair(user_id, &state.config) {
        Ok(t) => t,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    Json(json!({
        "access_token": tokens.access_token,
        "refresh_token": tokens.refresh_token,
        "expires_in": tokens.expires_in,
    })).into_response()
}

/// GET /api/auth/discord  → redirige vers Discord OAuth
pub async fn discord_redirect(State(state): State<AppState>) -> Response {
    match auth_service::discord_auth_url(&state.config) {
        Ok(url) => Redirect::temporary(&url).into_response(),
        Err(e) => err(StatusCode::SERVICE_UNAVAILABLE, &format!("Discord OAuth not configured: {}", e)),
    }
}

/// GET /api/auth/discord/callback
pub async fn discord_callback(
    State(state): State<AppState>,
    Query(params): Query<DiscordCallbackQuery>,
) -> Response {
    // Échanger le code contre un token Discord
    let discord_token = match auth_service::exchange_discord_code(&params.code, &state.config).await {
        Ok(t) => t,
        Err(e) => return err(StatusCode::BAD_GATEWAY, &format!("Discord token exchange failed: {}", e)),
    };

    // Récupérer le profil Discord
    let discord_user = match auth_service::fetch_discord_user(&discord_token.access_token).await {
        Ok(u) => u,
        Err(e) => return err(StatusCode::BAD_GATEWAY, &format!("Discord user fetch failed: {}", e)),
    };

    let avatar_url = discord_user.avatar.as_ref().map(|a| {
        format!("https://cdn.discordapp.com/avatars/{}/{}.png", discord_user.id, a)
    });

    let display_name = discord_user.global_name
        .unwrap_or_else(|| discord_user.username.clone());

    // Upsert utilisateur
    let user_id: Uuid = match sqlx::query_scalar(
        r#"
        INSERT INTO users (email, discord_id, discord_username, display_name, avatar_url)
        VALUES ($1, $2, $3, $4, $5)
        ON CONFLICT (discord_id) DO UPDATE SET
            discord_username = EXCLUDED.discord_username,
            display_name = EXCLUDED.display_name,
            avatar_url = EXCLUDED.avatar_url
        RETURNING id
        "#
    )
    .bind(discord_user.email.as_deref().unwrap_or(&format!("discord_{}@postulapp.local", discord_user.id)))
    .bind(&discord_user.id)
    .bind(&discord_user.username)
    .bind(&display_name)
    .bind(&avatar_url)
    .fetch_one(&state.db)
    .await {
        Ok(id) => id,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    // Créer profil si nécessaire
    let _ = sqlx::query(
        "INSERT INTO user_profiles (user_id) VALUES ($1) ON CONFLICT DO NOTHING"
    )
    .bind(user_id)
    .execute(&state.db)
    .await;

    let tokens = match auth_service::create_token_pair(user_id, &state.config) {
        Ok(t) => t,
        Err(e) => return err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    };

    // Rediriger vers le frontend avec les tokens en query params
    // (le frontend les stocke et redirige vers le dashboard)
    let redirect_url = format!(
        "{}/auth/discord/callback?access_token={}&refresh_token={}",
        state.config.app_base_url,
        tokens.access_token,
        tokens.refresh_token,
    );

    Redirect::temporary(&redirect_url).into_response()
}

/// GET /api/auth/me
pub async fn me(
    State(state): State<AppState>,
    CurrentUser(user_id): CurrentUser,
) -> Response {
    let row = sqlx::query_as::<_, (Uuid, String, Option<String>, String, Option<String>, bool)>(
        "SELECT id, email, discord_id, display_name, avatar_url, is_admin FROM users WHERE id = $1"
    )
    .bind(user_id)
    .fetch_optional(&state.db)
    .await;

    match row {
        Ok(Some((id, email, discord_id, display_name, avatar_url, is_admin))) => {
            Json(json!({
                "id": id,
                "email": email,
                "discord_id": discord_id,
                "display_name": display_name,
                "avatar_url": avatar_url,
                "is_admin": is_admin,
            })).into_response()
        }
        Ok(None) => err(StatusCode::NOT_FOUND, "User not found"),
        Err(e) => err(StatusCode::INTERNAL_SERVER_ERROR, &e.to_string()),
    }
}
