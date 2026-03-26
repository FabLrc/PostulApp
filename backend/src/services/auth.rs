use anyhow::{anyhow, Result};
use chrono::{Duration, Utc};
use jsonwebtoken::{decode, encode, Algorithm, DecodingKey, EncodingKey, Header, Validation};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::config::Config;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Claims {
    pub sub: String,   // user UUID
    pub exp: i64,
    pub iat: i64,
    pub token_type: String, // "access" | "refresh"
}

#[derive(Debug, Serialize)]
pub struct TokenPair {
    pub access_token: String,
    pub refresh_token: String,
    pub expires_in: i64, // seconds
}

pub fn create_token_pair(user_id: Uuid, config: &Config) -> Result<TokenPair> {
    let now = Utc::now();

    let access_exp = now + Duration::hours(config.jwt_expiry_hours as i64);
    let access_claims = Claims {
        sub: user_id.to_string(),
        exp: access_exp.timestamp(),
        iat: now.timestamp(),
        token_type: "access".to_string(),
    };

    let refresh_exp = now + Duration::days(config.jwt_refresh_expiry_days as i64);
    let refresh_claims = Claims {
        sub: user_id.to_string(),
        exp: refresh_exp.timestamp(),
        iat: now.timestamp(),
        token_type: "refresh".to_string(),
    };

    let key = EncodingKey::from_secret(config.jwt_secret.as_bytes());

    let access_token = encode(&Header::default(), &access_claims, &key)
        .map_err(|e| anyhow!("Failed to create access token: {}", e))?;

    let refresh_token = encode(&Header::default(), &refresh_claims, &key)
        .map_err(|e| anyhow!("Failed to create refresh token: {}", e))?;

    Ok(TokenPair {
        access_token,
        refresh_token,
        expires_in: config.jwt_expiry_hours as i64 * 3600,
    })
}

pub fn verify_token(token: &str, config: &Config) -> Result<Claims> {
    let key = DecodingKey::from_secret(config.jwt_secret.as_bytes());
    let validation = Validation::new(Algorithm::HS256);

    let data = decode::<Claims>(token, &key, &validation)
        .map_err(|e| anyhow!("Invalid token: {}", e))?;

    Ok(data.claims)
}

pub fn hash_password(password: &str) -> Result<String> {
    bcrypt::hash(password, bcrypt::DEFAULT_COST)
        .map_err(|e| anyhow!("Failed to hash password: {}", e))
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool> {
    bcrypt::verify(password, hash)
        .map_err(|e| anyhow!("Failed to verify password: {}", e))
}

/// Construit l'URL d'autorisation Discord OAuth2
pub fn discord_auth_url(config: &Config) -> Result<String> {
    let client_id = config.discord_client_id.as_ref()
        .ok_or_else(|| anyhow!("DISCORD_CLIENT_ID not configured"))?;
    let redirect_uri = config.discord_redirect_uri.as_ref()
        .ok_or_else(|| anyhow!("DISCORD_REDIRECT_URI not configured"))?;

    let state = generate_state();
    let url = format!(
        "https://discord.com/api/oauth2/authorize\
         ?client_id={client_id}\
         &redirect_uri={redirect_uri}\
         &response_type=code\
         &scope=identify%20email\
         &state={state}",
        client_id = client_id,
        redirect_uri = urlencoding::encode(redirect_uri),
        state = state,
    );

    Ok(url)
}

#[derive(Debug, Deserialize)]
pub struct DiscordTokenResponse {
    pub access_token: String,
    #[allow(dead_code)]
    pub token_type: String,
}

#[derive(Debug, Deserialize)]
pub struct DiscordUser {
    pub id: String,
    pub username: String,
    pub email: Option<String>,
    pub avatar: Option<String>,
    pub global_name: Option<String>,
}

/// Échange le code OAuth Discord contre un token d'accès
pub async fn exchange_discord_code(
    code: &str,
    config: &Config,
) -> Result<DiscordTokenResponse> {
    let client_id = config.discord_client_id.as_ref()
        .ok_or_else(|| anyhow!("DISCORD_CLIENT_ID not configured"))?;
    let client_secret = config.discord_client_secret.as_ref()
        .ok_or_else(|| anyhow!("DISCORD_CLIENT_SECRET not configured"))?;
    let redirect_uri = config.discord_redirect_uri.as_ref()
        .ok_or_else(|| anyhow!("DISCORD_REDIRECT_URI not configured"))?;

    let client = reqwest::Client::new();
    let resp = client
        .post("https://discord.com/api/oauth2/token")
        .form(&[
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("grant_type", "authorization_code"),
            ("code", code),
            ("redirect_uri", redirect_uri.as_str()),
        ])
        .send()
        .await?
        .error_for_status()?
        .json::<DiscordTokenResponse>()
        .await?;

    Ok(resp)
}

/// Récupère le profil utilisateur Discord
pub async fn fetch_discord_user(access_token: &str) -> Result<DiscordUser> {
    let client = reqwest::Client::new();
    let user = client
        .get("https://discord.com/api/users/@me")
        .bearer_auth(access_token)
        .send()
        .await?
        .error_for_status()?
        .json::<DiscordUser>()
        .await?;

    Ok(user)
}

fn generate_state() -> String {
    use rand::Rng;
    let bytes: Vec<u8> = (0..16).map(|_| rand::thread_rng().gen::<u8>()).collect();
    hex::encode(bytes)
}

/// Crée un JWT de courte durée (10 min) pour servir de `state` dans le flow OAuth Google.
/// Permet d'identifier l'utilisateur lors du callback sans session serveur.
pub fn create_oauth_state_token(user_id: Uuid, config: &Config) -> Result<String> {
    let now = Utc::now();
    let exp = now + Duration::minutes(10);
    let claims = Claims {
        sub: user_id.to_string(),
        exp: exp.timestamp(),
        iat: now.timestamp(),
        token_type: "oauth_state".to_string(),
    };
    let key = EncodingKey::from_secret(config.jwt_secret.as_bytes());
    encode(&Header::default(), &claims, &key)
        .map_err(|e| anyhow!("Failed to create state token: {}", e))
}

/// Vérifie un token de state OAuth et retourne l'user_id.
pub fn verify_oauth_state_token(token: &str, config: &Config) -> Result<Uuid> {
    let key = DecodingKey::from_secret(config.jwt_secret.as_bytes());
    let validation = Validation::new(Algorithm::HS256);
    let data = decode::<Claims>(token, &key, &validation)
        .map_err(|e| anyhow!("Invalid state token: {}", e))?;

    if data.claims.token_type != "oauth_state" {
        return Err(anyhow!("Invalid token type for OAuth state"));
    }

    Uuid::parse_str(&data.claims.sub)
        .map_err(|e| anyhow!("Invalid user ID in state token: {}", e))
}
