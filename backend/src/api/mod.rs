pub mod auth;
pub mod email_config;
pub mod profile;
pub mod profile_sections;
pub mod scraping;
pub mod jobs;
pub mod applications;

use axum::{
    extract::FromRequestParts,
    http::{request::Parts, StatusCode},
    response::{IntoResponse, Json, Response},
};
use serde_json::json;
use uuid::Uuid;

use crate::{services::auth as auth_service, AppState};

/// Extractor: récupère l'utilisateur courant depuis le JWT Bearer token
pub struct CurrentUser(pub Uuid);

#[axum::async_trait]
impl FromRequestParts<AppState> for CurrentUser {
    type Rejection = Response;

    async fn from_request_parts(parts: &mut Parts, state: &AppState) -> Result<Self, Self::Rejection> {
        let auth_header = parts
            .headers
            .get("Authorization")
            .and_then(|v| v.to_str().ok())
            .and_then(|v| v.strip_prefix("Bearer "));

        let token = match auth_header {
            Some(t) => t,
            None => {
                return Err((
                    StatusCode::UNAUTHORIZED,
                    Json(json!({"error": "Missing Authorization header"})),
                ).into_response());
            }
        };

        let claims = match auth_service::verify_token(token, &state.config) {
            Ok(c) => c,
            Err(_) => {
                return Err((
                    StatusCode::UNAUTHORIZED,
                    Json(json!({"error": "Invalid or expired token"})),
                ).into_response());
            }
        };

        if claims.token_type != "access" {
            return Err((
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Not an access token"})),
            ).into_response());
        }

        let user_id = Uuid::parse_str(&claims.sub)
            .map_err(|_| (
                StatusCode::UNAUTHORIZED,
                Json(json!({"error": "Invalid user ID in token"})),
            ).into_response())?;

        Ok(CurrentUser(user_id))
    }
}

/// Réponse d'erreur standard
pub fn err(status: StatusCode, message: &str) -> Response {
    (status, Json(json!({"error": message}))).into_response()
}
