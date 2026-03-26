use anyhow::{anyhow, Result};
use base64::{
    engine::general_purpose::{STANDARD as BASE64, URL_SAFE_NO_PAD as BASE64_URL},
    Engine as _,
};
use lettre::{
    message::{header::ContentType, Attachment, MultiPart, SinglePart},
    transport::smtp::authentication::Credentials,
    AsyncSmtpTransport, AsyncTransport, Message, Tokio1Executor,
};
use std::path::Path;
use tokio::fs;

// ============================================================
// Constructeurs de message MIME
// ============================================================

/// Construit un message MIME RFC 2822 brut (pour Gmail API).
fn build_raw_mime(
    from_name: &str,
    from_email: &str,
    to_email: &str,
    subject: &str,
    body: &str,
    reply_to: Option<&str>,
    attachment: Option<(&str, &[u8])>,
) -> String {
    let reply_to_header = reply_to
        .map(|r| format!("Reply-To: {}\r\n", r))
        .unwrap_or_default();

    match attachment {
        Some((filename, data)) => {
            let boundary = "postulapp_mime_boundary_v1";
            // Encodage base64 du PDF découpé en lignes de 76 caractères (RFC 2045)
            let cv_b64 = BASE64.encode(data);
            let cv_b64_lines: String = cv_b64
                .as_bytes()
                .chunks(76)
                .map(|c| std::str::from_utf8(c).unwrap_or(""))
                .collect::<Vec<_>>()
                .join("\r\n");

            format!(
                "From: {from_name} <{from_email}>\r\n\
                 To: {to_email}\r\n\
                 Subject: {subject}\r\n\
                 {reply_to_header}\
                 MIME-Version: 1.0\r\n\
                 Content-Type: multipart/mixed; boundary=\"{boundary}\"\r\n\
                 \r\n\
                 --{boundary}\r\n\
                 Content-Type: text/plain; charset=UTF-8\r\n\
                 \r\n\
                 {body}\r\n\
                 \r\n\
                 --{boundary}\r\n\
                 Content-Type: application/pdf\r\n\
                 Content-Disposition: attachment; filename=\"{filename}\"\r\n\
                 Content-Transfer-Encoding: base64\r\n\
                 \r\n\
                 {cv_b64_lines}\r\n\
                 \r\n\
                 --{boundary}--"
            )
        }
        None => format!(
            "From: {from_name} <{from_email}>\r\n\
             To: {to_email}\r\n\
             Subject: {subject}\r\n\
             {reply_to_header}\
             Content-Type: text/plain; charset=UTF-8\r\n\
             \r\n\
             {body}"
        ),
    }
}

// ============================================================
// Fournisseur SMTP (per-user, via lettre)
// ============================================================

pub struct SmtpEmailSender {
    transport: AsyncSmtpTransport<Tokio1Executor>,
    from_name: String,
    from_email: String,
}

impl SmtpEmailSender {
    pub fn new(
        host: &str,
        port: u16,
        username: &str,
        password: &str,
        from_name: &str,
        from_email: &str,
    ) -> Result<Self> {
        let creds = Credentials::new(username.to_string(), password.to_string());
        let transport = AsyncSmtpTransport::<Tokio1Executor>::starttls_relay(host)?
            .port(port)
            .credentials(creds)
            .build();

        Ok(Self {
            transport,
            from_name: from_name.to_string(),
            from_email: from_email.to_string(),
        })
    }

    pub async fn send_application(
        &self,
        to_email: &str,
        subject: &str,
        body: &str,
        cv_path: Option<&Path>,
        reply_to: Option<&str>,
    ) -> Result<()> {
        let from = format!("{} <{}>", self.from_name, self.from_email)
            .parse::<lettre::message::Mailbox>()
            .map_err(|e| anyhow!("Invalid from address: {}", e))?;

        let to = to_email
            .parse::<lettre::message::Mailbox>()
            .map_err(|e| anyhow!("Invalid to address: {}", e))?;

        let mut builder = Message::builder().from(from).to(to).subject(subject);

        if let Some(reply) = reply_to {
            builder = builder.reply_to(
                reply
                    .parse::<lettre::message::Mailbox>()
                    .map_err(|e| anyhow!("Invalid reply-to: {}", e))?,
            );
        }

        let email = if let Some(path) = cv_path {
            let cv_data = fs::read(path)
                .await
                .map_err(|e| anyhow!("Failed to read CV: {}", e))?;
            let filename = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("cv.pdf");
            let attachment = Attachment::new(filename.to_string())
                .body(cv_data, ContentType::parse("application/pdf").unwrap());
            builder.multipart(
                MultiPart::mixed()
                    .singlepart(
                        SinglePart::builder()
                            .header(ContentType::TEXT_PLAIN)
                            .body(body.to_string()),
                    )
                    .singlepart(attachment),
            )?
        } else {
            builder.body(body.to_string())?
        };

        self.transport
            .send(email)
            .await
            .map_err(|e| anyhow!("SMTP send failed: {}", e))?;

        Ok(())
    }
}

// ============================================================
// Fournisseur Gmail API (OAuth2)
// ============================================================

pub struct GmailSender {
    access_token: String,
    from_name: String,
    from_email: String,
    http: reqwest::Client,
}

impl GmailSender {
    pub fn new(access_token: String, from_name: String, from_email: String) -> Self {
        Self {
            access_token,
            from_name,
            from_email,
            http: reqwest::Client::new(),
        }
    }

    pub fn from_email(&self) -> &str {
        &self.from_email
    }

    pub async fn send_application(
        &self,
        to_email: &str,
        subject: &str,
        body: &str,
        cv_path: Option<&Path>,
        reply_to: Option<&str>,
    ) -> Result<()> {
        let attachment = if let Some(path) = cv_path {
            let data = fs::read(path)
                .await
                .map_err(|e| anyhow!("Failed to read CV: {}", e))?;
            let filename = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("cv.pdf")
                .to_string();
            Some((filename, data))
        } else {
            None
        };

        let raw = build_raw_mime(
            &self.from_name,
            &self.from_email,
            to_email,
            subject,
            body,
            reply_to,
            attachment
                .as_ref()
                .map(|(name, data)| (name.as_str(), data.as_slice())),
        );

        // Gmail attend du base64url sans padding
        let encoded = BASE64_URL.encode(raw.as_bytes());

        let resp = self
            .http
            .post("https://gmail.googleapis.com/gmail/v1/users/me/messages/send")
            .bearer_auth(&self.access_token)
            .json(&serde_json::json!({ "raw": encoded }))
            .send()
            .await
            .map_err(|e| anyhow!("Gmail API request failed: {}", e))?;

        if !resp.status().is_success() {
            let status = resp.status();
            let text = resp.text().await.unwrap_or_default();
            return Err(anyhow!("Gmail API error {}: {}", status, text));
        }

        Ok(())
    }
}

// ============================================================
// Enum unifié EmailProvider
// ============================================================

pub enum EmailProvider {
    Smtp(SmtpEmailSender),
    Gmail(GmailSender),
}

impl EmailProvider {
    pub async fn send_application(
        &self,
        to_email: &str,
        subject: &str,
        body: &str,
        cv_path: Option<&Path>,
        reply_to: Option<&str>,
    ) -> Result<()> {
        match self {
            Self::Smtp(s) => s.send_application(to_email, subject, body, cv_path, reply_to).await,
            Self::Gmail(g) => g.send_application(to_email, subject, body, cv_path, reply_to).await,
        }
    }
}
