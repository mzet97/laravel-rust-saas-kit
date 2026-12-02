//! Optional AI gateway (SPEC-023). Never a core dependency: the kit runs
//! fully with no provider configured. Real providers need credentials
//! from the environment; the fake provider is for local demos/tests and
//! is forbidden in production, like the fake payment provider.

use laravel::http::client;
use serde_json::json;

pub struct Completion {
    pub text: String,
    pub tokens: i64,
}

pub trait AiProvider {
    fn name(&self) -> &'static str;
    fn is_fake(&self) -> bool {
        false
    }
}

pub struct FakeAiProvider;

impl FakeAiProvider {
    pub fn complete(message: &str) -> Completion {
        let tokens = ((message.len() as i64) / 4).max(1) + 16;
        Completion {
            text: format!(
                "[fake provider] I received {} characters. Configure AI_PROVIDER with real credentials for live answers.",
                message.len()
            ),
            tokens,
        }
    }
}

/// OpenAI-compatible chat completions against a configurable base URL
/// (`AI_BASE_URL`, `AI_API_KEY`, `AI_MODEL`). Any endpoint speaking the
/// OpenAI chat shape works; nothing provider-specific is hard-coded.
pub struct OpenAiCompatibleProvider {
    pub base_url: String,
    pub api_key: String,
    pub model: String,
}

impl OpenAiCompatibleProvider {
    pub async fn complete(&self, message: &str) -> laravel::Result<Completion> {
        let response = client::post(format!("{}/chat/completions", self.base_url))
            .header("authorization", format!("Bearer {}", self.api_key))
            .json(json!({
                "model": self.model,
                "messages": [{ "role": "user", "content": message }],
            }))
            .await?;

        let body: serde_json::Value = response.json()?;
        let text = body["choices"][0]["message"]["content"]
            .as_str()
            .unwrap_or_default()
            .to_string();
        let tokens = body["usage"]["total_tokens"].as_i64().unwrap_or(0);

        Ok(Completion { text, tokens })
    }
}

/// Resolves the configured provider. Returns a human-readable refusal
/// when the requested setup cannot run (production fake, missing keys).
pub fn configured_provider(app_env: &str) -> Result<ConfiguredProvider, String> {
    let provider = std::env::var("AI_PROVIDER").unwrap_or_else(|_| "fake".to_string());

    match provider.as_str() {
        "fake" => {
            if app_env == "production" {
                return Err("The fake AI provider is forbidden in production; configure a real provider.".to_string());
            }
            Ok(ConfiguredProvider::Fake)
        }
        "openai-compatible" => {
            let base_url = std::env::var("AI_BASE_URL").map_err(|_| "AI_BASE_URL is not configured".to_string())?;
            let api_key = std::env::var("AI_API_KEY").map_err(|_| "AI_API_KEY is not configured".to_string())?;
            let model = std::env::var("AI_MODEL").unwrap_or_else(|_| "gpt-4o-mini".to_string());
            Ok(ConfiguredProvider::OpenAiCompatible(OpenAiCompatibleProvider {
                base_url,
                api_key,
                model,
            }))
        }
        other => Err(format!("Unknown AI_PROVIDER: {other}")),
    }
}

pub enum ConfiguredProvider {
    Fake,
    OpenAiCompatible(OpenAiCompatibleProvider),
}

impl ConfiguredProvider {
    pub fn name(&self) -> &'static str {
        match self {
            Self::Fake => "fake",
            Self::OpenAiCompatible(_) => "openai-compatible",
        }
    }

    pub async fn complete(&self, message: &str) -> laravel::Result<Completion> {
        match self {
            Self::Fake => Ok(FakeAiProvider::complete(message)),
            Self::OpenAiCompatible(provider) => provider.complete(message).await,
        }
    }
}
