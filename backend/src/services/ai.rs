use anyhow::{anyhow, Result};
use serde::{Deserialize, Serialize};

use crate::config::Config;

#[derive(Debug, Serialize)]
struct AnthropicRequest {
    model: String,
    max_tokens: u32,
    messages: Vec<Message>,
    system: Option<String>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Message {
    role: String,
    content: String,
}

#[derive(Debug, Deserialize)]
struct AnthropicResponse {
    content: Vec<ContentBlock>,
    usage: Usage,
}

#[derive(Debug, Deserialize)]
struct ContentBlock {
    text: String,
}

#[derive(Debug, Deserialize)]
struct Usage {
    input_tokens: u32,
    output_tokens: u32,
}

pub struct AiClient {
    api_key: String,
    model: String,
    http: reqwest::Client,
}

#[derive(Debug)]
pub struct GenerationResult {
    pub cover_letter: String,
    pub email_subject: String,
    pub email_body: String,
    pub tokens_used: i32,
}

impl AiClient {
    pub fn new(config: &Config) -> Result<Self> {
        let api_key = config.anthropic_api_key.clone()
            .ok_or_else(|| anyhow!("ANTHROPIC_API_KEY not configured"))?;

        Ok(Self {
            api_key,
            model: config.anthropic_model.clone(),
            http: reqwest::Client::new(),
        })
    }

    /// Génère lettre de motivation + email pour une offre donnée
    pub async fn generate_application(
        &self,
        profile_markdown: &str,
        job_title: &str,
        company: &str,
        job_description: &str,
        tone: &str,
        language: &str,
    ) -> Result<GenerationResult> {
        let lang_instruction = match language {
            "en" => "Write everything in English.",
            "fr" => "Écris tout en français.",
            _ => "Write in the language of the job description. Default to French.",
        };

        let tone_instruction = match tone {
            "formal" => "Use a formal, professional tone.",
            "casual" => "Use a warm, conversational but professional tone.",
            _ => "Use a balanced, professional yet approachable tone.",
        };

        // Appel 1: Lettre de motivation
        let cover_letter_prompt = format!(
            r#"You are an expert career coach and professional writer. Generate a compelling cover letter.

## Candidate Profile
{profile_markdown}

## Job Offer
**Title:** {job_title}
**Company:** {company}
**Description:**
{job_description}

## Instructions
- {tone_instruction}
- {lang_instruction}
- Tailor the letter specifically to this job and company.
- Highlight the most relevant experiences and skills from the profile.
- Keep it to 3-4 paragraphs, max 350 words.
- Do NOT invent any experience or skill not present in the profile.
- Output ONLY the cover letter text, no preamble or explanation."#,
            profile_markdown = profile_markdown,
            job_title = job_title,
            company = company,
            job_description = &job_description[..job_description.len().min(8000)],
            tone_instruction = tone_instruction,
            lang_instruction = lang_instruction,
        );

        let cover_response = self.call_api(&cover_letter_prompt, 1500).await?;
        let cover_letter = cover_response.0;
        let tokens_cover = cover_response.1;

        // Appel 2: Email de candidature
        let email_prompt = format!(
            r#"You are an expert career coach. Generate a professional application email.

## Candidate Profile
{profile_markdown}

## Job Offer
**Title:** {job_title}
**Company:** {company}

## Cover Letter (already written, to be attached)
{cover_letter}

## Instructions
- {tone_instruction}
- {lang_instruction}
- Write a SHORT email (3-5 sentences max) to accompany the CV and cover letter.
- Mention the position title and express genuine interest.
- The CV and cover letter are attached — no need to repeat their content.
- End with a call to action (availability for an interview).
- Output in this EXACT format:
SUBJECT: [email subject here]
---
[email body here]"#,
            profile_markdown = profile_markdown,
            job_title = job_title,
            company = company,
            cover_letter = &cover_letter,
            tone_instruction = tone_instruction,
            lang_instruction = lang_instruction,
        );

        let email_response = self.call_api(&email_prompt, 500).await?;
        let raw_email = email_response.0;
        let tokens_email = email_response.1;

        let (subject, body) = parse_email_response(&raw_email)?;

        Ok(GenerationResult {
            cover_letter,
            email_subject: subject,
            email_body: body,
            tokens_used: (tokens_cover + tokens_email) as i32,
        })
    }

    async fn call_api(&self, prompt: &str, max_tokens: u32) -> Result<(String, u32)> {
        let request = AnthropicRequest {
            model: self.model.clone(),
            max_tokens,
            messages: vec![Message {
                role: "user".to_string(),
                content: prompt.to_string(),
            }],
            system: None,
        };

        let resp = self.http
            .post("https://api.anthropic.com/v1/messages")
            .header("x-api-key", &self.api_key)
            .header("anthropic-version", "2023-06-01")
            .header("content-type", "application/json")
            .json(&request)
            .send()
            .await?
            .error_for_status()?
            .json::<AnthropicResponse>()
            .await?;

        let text = resp.content.into_iter()
            .map(|b| b.text)
            .collect::<Vec<_>>()
            .join("");

        let total_tokens = resp.usage.input_tokens + resp.usage.output_tokens;

        Ok((text, total_tokens))
    }
}

fn parse_email_response(raw: &str) -> Result<(String, String)> {
    let parts: Vec<&str> = raw.splitn(2, "---").collect();
    if parts.len() < 2 {
        return Err(anyhow!("Could not parse email response format"));
    }

    let subject_line = parts[0].trim();
    let subject = subject_line
        .strip_prefix("SUBJECT:")
        .unwrap_or(subject_line)
        .trim()
        .to_string();

    let body = parts[1].trim().to_string();

    Ok((subject, body))
}
