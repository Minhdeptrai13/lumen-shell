//! Provider-neutral chat requests for the assistant.
//! API keys are deliberately excluded: they belong in the platform credential store.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Provider {
    #[default]
    Off,
    LumidediveFree,
    KiloGateway,
    OpenCode,
    Gemini,
    OpenAi,
    Anthropic,
    OpenRouter,
    Groq,
    Mistral,
    Xai,
    Ollama,
}

impl Provider {
    pub const ALL: &'static [Provider] = &[
        Provider::Off,
        Provider::LumidediveFree,
        Provider::KiloGateway,
        Provider::OpenCode,
        Provider::Gemini,
        Provider::OpenAi,
        Provider::Anthropic,
        Provider::OpenRouter,
        Provider::Groq,
        Provider::Mistral,
        Provider::Xai,
        Provider::Ollama,
    ];

    pub fn needs_key(self) -> bool {
        !matches!(self, Provider::Off | Provider::LumidediveFree | Provider::Ollama)
    }

    pub fn default_endpoint(self) -> &'static str {
        match self {
            Provider::Off => "",
            Provider::LumidediveFree => "https://api.kilo.ai/api/gateway",
            Provider::KiloGateway => "https://api.kilo.ai/api/gateway",
            Provider::OpenCode => "http://localhost:4096/v1",
            Provider::Gemini => "https://generativelanguage.googleapis.com/v1beta/openai",
            Provider::OpenAi => "https://api.openai.com/v1",
            Provider::Anthropic => "https://api.anthropic.com/v1",
            Provider::OpenRouter => "https://openrouter.ai/api/v1",
            Provider::Groq => "https://api.groq.com/openai/v1",
            Provider::Mistral => "https://api.mistral.ai/v1",
            Provider::Xai => "https://api.x.ai/v1",
            Provider::Ollama => "http://localhost:11434/v1",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ChatResponse {
    OpenAi(OpenAiResponse),
    Anthropic(AnthropicResponse),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpenAiResponse {
    pub choices: Vec<OpenAiChoice>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpenAiChoice {
    pub message: OpenAiMessage,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct OpenAiMessage {
    pub content: String,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct AnthropicResponse {
    pub content: Vec<AnthropicContent>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum AnthropicContent {
    Text { text: String },
}

pub fn openai_body(model: &str, message: &str) -> Result<String, serde_json::Error> {
    serde_json::to_string(&serde_json::json!({
        "model": model,
        "messages": [{"role": "user", "content": message}],
    }))
}

pub fn openai_messages_body(model: &str, messages: &[(String, String)]) -> Result<String, serde_json::Error> {
    let messages: Vec<_> = messages.iter().map(|(role, content)| serde_json::json!({"role": role, "content": content})).collect();
    serde_json::to_string(&serde_json::json!({"model": model, "messages": messages}))
}

pub fn anthropic_body(model: &str, message: &str) -> Result<String, serde_json::Error> {
    serde_json::to_string(&serde_json::json!({
        "model": model,
        "max_tokens": 1024,
        "messages": [{"role": "user", "content": message}],
    }))
}

pub fn anthropic_messages_body(model: &str, messages: &[(String, String)]) -> Result<String, serde_json::Error> {
    let messages: Vec<_> = messages.iter().map(|(role, content)| serde_json::json!({"role": role, "content": content})).collect();
    serde_json::to_string(&serde_json::json!({"model": model, "max_tokens": 1024, "messages": messages}))
}

pub fn parse_response(provider: Provider, body: &str) -> Option<String> {
    match provider {
        Provider::Off => None,
        Provider::OpenAi
        | Provider::LumidediveFree
        | Provider::KiloGateway
        | Provider::OpenCode
        | Provider::Gemini
        | Provider::OpenRouter
        | Provider::Groq
        | Provider::Mistral
        | Provider::Xai
        | Provider::Ollama => serde_json::from_str::<OpenAiResponse>(body).ok()?.choices.first().map(|c| c.message.content.clone()),
        Provider::Anthropic => serde_json::from_str::<AnthropicResponse>(body).ok().map(|r| {
            r.content
                .into_iter()
                .map(|c| match c {
                    AnthropicContent::Text { text } => text,
                })
                .collect::<Vec<_>>()
                .join("\n")
        }),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn providers_and_local_defaults() {
        assert_eq!(Provider::ALL.len(), 12);
        assert!(!Provider::Off.needs_key());
        assert!(!Provider::LumidediveFree.needs_key());
        assert!(!Provider::Ollama.needs_key());
        assert!(Provider::KiloGateway.needs_key());
        assert!(Provider::OpenAi.default_endpoint().starts_with("https://"));
        assert!(Provider::Ollama.default_endpoint().starts_with("http://localhost"));
    }

    #[test]
    fn off_never_answers() {
        assert_eq!(parse_response(Provider::Off, "{}"), None);
    }

    #[test]
    fn openai_request_and_response() {
        let body = openai_body("gpt-test", "Xin chào").unwrap();
        assert!(body.contains("gpt-test") && body.contains("Xin chào"));
        assert_eq!(parse_response(Provider::OpenAi, r#"{"choices":[{"message":{"content":"Chào bạn"}}]}"#), Some("Chào bạn".into()));
    }

    #[test]
    fn openai_messages_keep_the_conversation_roles() {
        let body = openai_messages_body("gpt-test", &[("user".into(), "Hi".into()), ("assistant".into(), "Hello".into())]).unwrap();
        assert!(body.contains(r#""role":"user""#) && body.contains(r#""role":"assistant""#));
    }

    #[test]
    fn anthropic_request_and_response() {
        let body = anthropic_body("claude-test", "Xin chào").unwrap();
        assert!(body.contains("claude-test") && body.contains("Xin chào") && body.contains("max_tokens"));
        assert_eq!(parse_response(Provider::Anthropic, r#"{"content":[{"type":"text","text":"Chào bạn"}]}"#), Some("Chào bạn".into()));
    }

    #[test]
    fn anthropic_messages_keep_the_conversation_roles() {
        let body = anthropic_messages_body("claude-test", &[("user".into(), "Hi".into()), ("assistant".into(), "Hello".into())]).unwrap();
        assert!(body.contains(r#""role":"user""#) && body.contains(r#""role":"assistant""#));
    }
}
