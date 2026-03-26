use anyhow::{anyhow, Result};
use chrono::Utc;
use serde::{Deserialize, Serialize};
use sqlx::{PgPool, Row};
use uuid::Uuid;

use crate::{
    config::Config,
    services::{
        email::{EmailProvider, GmailSender, SmtpEmailSender},
        encryption::Encryptor,
    },
};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct SubmitJob {
    pub application_id: Uuid,
    pub user_job_id: Uuid,
    pub user_id: Uuid,
}

pub async fn run_submit(job: SubmitJob, db: PgPool, config: Config) -> Result<()> {
    tracing::info!("Starting submission for application {}", job.application_id);

    // Récupère les données de la candidature
    let row = sqlx::query(
        r#"
        SELECT a.generated_email_subject, a.generated_email_body,
               a.submission_target, up.cv_file_path, up.preferred_reply_email
        FROM applications a
        JOIN user_jobs uj ON uj.id = a.user_job_id
        JOIN user_profiles up ON up.user_id = uj.user_id
        WHERE a.id = $1
        "#,
    )
    .bind(job.application_id)
    .fetch_one(&db)
    .await?;

    let to_email: Option<String> = row.try_get("submission_target")?;
    let to_email = to_email.ok_or_else(|| anyhow!("No submission target email"))?;

    let subject: Option<String> = row.try_get("generated_email_subject")?;
    let body: Option<String> = row.try_get("generated_email_body")?;
    let cv_file_path: Option<String> = row.try_get("cv_file_path")?;
    let reply_to: Option<String> = row.try_get("preferred_reply_email")?;

    let cv_path = cv_file_path
        .as_ref()
        .map(|p| std::path::PathBuf::from(&config.upload_dir).join(p));

    // Construit le fournisseur email de l'utilisateur
    let provider = build_email_provider(job.user_id, &db, &config).await?;

    let result = provider
        .send_application(
            &to_email,
            subject.as_deref().unwrap_or("Candidature"),
            body.as_deref().unwrap_or(""),
            cv_path.as_deref(),
            reply_to.as_deref(),
        )
        .await;

    match result {
        Ok(_) => {
            sqlx::query(
                "UPDATE applications SET submission_status = 'sent', submitted_at = NOW(), updated_at = NOW() WHERE id = $1",
            )
            .bind(job.application_id)
            .execute(&db)
            .await?;

            sqlx::query("UPDATE user_jobs SET status = 'applied' WHERE id = $1")
                .bind(job.user_job_id)
                .execute(&db)
                .await?;

            sqlx::query(
                "INSERT INTO application_events (application_id, event_type, description) VALUES ($1, 'submitted', 'Application sent successfully by email')",
            )
            .bind(job.application_id)
            .execute(&db)
            .await?;

            tracing::info!("Application {} submitted successfully", job.application_id);
        }
        Err(e) => {
            sqlx::query(
                "UPDATE applications SET submission_status = 'failed', submission_error = $1, updated_at = NOW() WHERE id = $2",
            )
            .bind(e.to_string())
            .bind(job.application_id)
            .execute(&db)
            .await?;

            sqlx::query("UPDATE user_jobs SET status = 'failed' WHERE id = $1")
                .bind(job.user_job_id)
                .execute(&db)
                .await?;

            return Err(e);
        }
    }

    Ok(())
}

/// Construit un `EmailProvider` depuis la config email de l'utilisateur en DB.
/// Pour Google, rafraîchit automatiquement le token si expiré.
pub async fn build_email_provider(
    user_id: Uuid,
    db: &PgPool,
    config: &Config,
) -> Result<EmailProvider> {
    let row = sqlx::query(
        "SELECT provider, smtp_host, smtp_port, smtp_username, smtp_password_enc,
                smtp_from_name, smtp_from_email,
                google_email, google_access_token, google_refresh_token, google_token_expires_at
         FROM user_email_configs WHERE user_id = $1",
    )
    .bind(user_id)
    .fetch_optional(db)
    .await?
    .ok_or_else(|| anyhow!("No email configuration found. Please configure your email in Settings."))?;

    let provider: String = row.try_get("provider")?;

    match provider.as_str() {
        "smtp" => {
            let host: String = row
                .try_get("smtp_host")?;
            let port: i32 = row
                .try_get("smtp_port")?;
            let username: String = row
                .try_get("smtp_username")?;
            let password_enc: String = row
                .try_get("smtp_password_enc")?;
            let from_name: String = row
                .try_get("smtp_from_name")?;
            let from_email: String = row
                .try_get("smtp_from_email")?;

            let encryptor = Encryptor::new(&config.jwt_secret);
            let password = encryptor.decrypt(&password_enc)?;

            let sender =
                SmtpEmailSender::new(&host, port as u16, &username, &password, &from_name, &from_email)?;
            Ok(EmailProvider::Smtp(sender))
        }
        "google" => {
            let from_email: String = row.try_get("google_email")?;
            let refresh_token: String = row.try_get("google_refresh_token")?;
            let expires_at: Option<chrono::DateTime<Utc>> =
                row.try_get("google_token_expires_at")?;
            let access_token_stored: Option<String> =
                row.try_get("google_access_token")?;

            // Rafraîchit le token si expiré ou absent
            let access_token = if should_refresh_token(expires_at, &access_token_stored) {
                let new_token =
                    refresh_google_token(&refresh_token, config, db, user_id).await?;
                new_token
            } else {
                access_token_stored.ok_or_else(|| anyhow!("No Google access token"))?
            };

            // Utilise l'email comme nom d'affichage si aucun nom configuré
            let from_name = from_email
                .split('@')
                .next()
                .unwrap_or("Candidat")
                .to_string();

            Ok(EmailProvider::Gmail(GmailSender::new(
                access_token,
                from_name,
                from_email,
            )))
        }
        other => Err(anyhow!("Unknown email provider: {}", other)),
    }
}

/// Vérifie si le token Google doit être rafraîchi (expiré ou absent).
fn should_refresh_token(
    expires_at: Option<chrono::DateTime<Utc>>,
    token: &Option<String>,
) -> bool {
    if token.is_none() {
        return true;
    }
    match expires_at {
        None => true,
        // Rafraîchit 5 minutes avant l'expiration
        Some(exp) => Utc::now() >= exp - chrono::Duration::minutes(5),
    }
}

/// Rafraîchit le token d'accès Google et met à jour la DB.
async fn refresh_google_token(
    refresh_token: &str,
    config: &Config,
    db: &PgPool,
    user_id: Uuid,
) -> Result<String> {
    let client_id = config
        .google_client_id
        .as_ref()
        .ok_or_else(|| anyhow!("GOOGLE_CLIENT_ID not configured"))?;
    let client_secret = config
        .google_client_secret
        .as_ref()
        .ok_or_else(|| anyhow!("GOOGLE_CLIENT_SECRET not configured"))?;

    let http = reqwest::Client::new();
    let resp = http
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("client_id", client_id.as_str()),
            ("client_secret", client_secret.as_str()),
            ("refresh_token", refresh_token),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await
        .map_err(|e| anyhow!("Token refresh request failed: {}", e))?;

    if !resp.status().is_success() {
        let text = resp.text().await.unwrap_or_default();
        return Err(anyhow!("Token refresh failed: {}", text));
    }

    let body: serde_json::Value = resp.json().await?;
    let new_token = body["access_token"]
        .as_str()
        .ok_or_else(|| anyhow!("No access_token in refresh response"))?
        .to_string();
    let expires_in = body["expires_in"].as_i64().unwrap_or(3600);
    let new_expires_at = Utc::now() + chrono::Duration::seconds(expires_in);

    sqlx::query(
        "UPDATE user_email_configs SET google_access_token = $1, google_token_expires_at = $2, updated_at = NOW()
         WHERE user_id = $3",
    )
    .bind(&new_token)
    .bind(new_expires_at)
    .bind(user_id)
    .execute(db)
    .await?;

    tracing::info!("Google access token refreshed for user {}", user_id);
    Ok(new_token)
}
