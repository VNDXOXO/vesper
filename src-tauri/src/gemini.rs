// Talks to Gemini over HTTPS. Settings and the key are passed in on every call,
// so later steps can change them without restarting the app.

use std::time::Duration;

use serde::Deserialize;
use serde_json::{json, Value};

use crate::settings::Settings;

const API_BASE: &str = "https://generativelanguage.googleapis.com/v1beta/models";

pub struct Gemini {
    http: reqwest::blocking::Client,
}

impl Gemini {
    pub fn new() -> Result<Self, String> {
        let http = reqwest::blocking::Client::builder()
            .build()
            .map_err(|e| format!("Couldn't create HTTP client: {e}"))?;
        Ok(Self { http })
    }

    /// Waits for the answer, so only call this from a background thread.
    pub fn ask(&self, settings: &Settings, api_key: &str, question: &str) -> Result<String, String> {
        let url = format!("{API_BASE}/{}:generateContent", settings.model);

        let response = self
            .http
            .post(&url)
            .header("x-goog-api-key", api_key)
            .timeout(Duration::from_secs(settings.timeout_secs))
            .json(&build_request(settings, question))
            .send()
            .map_err(|e| {
                if e.is_timeout() {
                    "Gemini took too long to answer".to_string()
                } else {
                    format!("Network error: {e}")
                }
            })?;

        let status = response.status();
        let body = response.text().map_err(|e| format!("Couldn't read response: {e}"))?;

        if !status.is_success() {
            let message = serde_json::from_str::<ApiError>(&body)
                .map(|e| e.error.message)
                .unwrap_or(body);
            return Err(format!("Gemini error {}: {message}", status.as_u16()));
        }

        parse_answer(&body)
    }
}

fn build_request(settings: &Settings, question: &str) -> Value {
    let question: String = question.chars().take(settings.max_input_chars).collect();

    let mut generation_config = json!({ "maxOutputTokens": settings.max_output_tokens });
    let thinking = settings.thinking_level.trim().to_uppercase(); // "low" works too
    if !thinking.is_empty() {
        generation_config["thinkingConfig"] = json!({ "thinkingLevel": thinking });
    }

    json!({
        "systemInstruction": { "parts": [{ "text": settings.system_prompt }] },
        "contents": [{ "role": "user", "parts": [{ "text": question }] }],
        "generationConfig": generation_config,
    })
}

fn parse_answer(body: &str) -> Result<String, String> {
    let response: GenerateResponse =
        serde_json::from_str(body).map_err(|e| format!("Unexpected response from Gemini: {e}"))?;

    if let Some(reason) = response.prompt_feedback.and_then(|f| f.block_reason) {
        return Err(format!("Gemini blocked the question ({reason})"));
    }

    let candidate = response
        .candidates
        .into_iter()
        .next()
        .ok_or("Gemini returned no answer")?;

    // Join the text parts, skipping the model's internal "thought" parts.
    let answer: String = candidate
        .content
        .map(|c| c.parts)
        .unwrap_or_default()
        .into_iter()
        .filter(|p| !p.thought)
        .filter_map(|p| p.text)
        .collect();

    let answer = answer.trim();
    if answer.is_empty() {
        let reason = candidate.finish_reason.unwrap_or_else(|| "unknown reason".into());
        return Err(format!("Empty answer from Gemini ({reason})"));
    }
    Ok(answer.to_string())
}

// The JSON shapes we read from Gemini. serde fills these in automatically.

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct GenerateResponse {
    #[serde(default)]
    candidates: Vec<Candidate>,
    prompt_feedback: Option<PromptFeedback>,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Candidate {
    content: Option<Content>,
    finish_reason: Option<String>,
}

#[derive(Deserialize)]
struct Content {
    #[serde(default)]
    parts: Vec<Part>,
}

#[derive(Deserialize)]
struct Part {
    text: Option<String>,
    #[serde(default)]
    thought: bool,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct PromptFeedback {
    block_reason: Option<String>,
}

#[derive(Deserialize)]
struct ApiError {
    error: ApiErrorBody,
}

#[derive(Deserialize)]
struct ApiErrorBody {
    message: String,
}