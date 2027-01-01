//! Provider-neutral chat requests for the assistant.
//! API keys are deliberately excluded: they belong in the platform credential store.

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Provider {
    #[default]
    Off,
    OpenAi,
    Anthropic,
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

pub fn anthropic_body(model: &str, message: &str) -> Result<String, serde_json::Error> {
    serde_json::to_string(&serde_json::json!({
        "model": model,
        "max_tokens": 1024,
        "messages": [{"role": "user", "content": message}],
    }))
}

pub fn parse_response(provider: Provider, body: &str) -> Option<String> {
    match provider {
        Provider::Off => None,
        Provider::OpenAi => serde_json::from_str::<OpenAiResponse>(body).ok()?.choices.first().map(|c| c.message.content.clone()),
        Provider::Anthropic => serde_json::from_str::<AnthropicResponse>(body).ok().map(|r| {
            r.content
                .into_iter()
                .filter_map(|c| match c {
                    AnthropicContent::Text { text } => Some(text),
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
    fn anthropic_request_and_response() {
        let body = anthropic_body("claude-test", "Xin chào").unwrap();
        assert!(body.contains("claude-test") && body.contains("Xin chào") && body.contains("max_tokens"));
        assert_eq!(parse_response(Provider::Anthropic, r#"{"content":[{"type":"text","text":"Chào bạn"}]}"#), Some("Chào bạn".into()));
    }
}
