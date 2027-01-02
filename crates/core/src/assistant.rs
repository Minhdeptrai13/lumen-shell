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
            Provider::LumidediveFree => "https://text.pollinations.ai/openai",
            Provider::KiloGateway => "https://api.kilo.ai/api/gateway/v1",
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

pub fn openai_stream_body(model: &str, messages: &[(String, String)]) -> Result<String, serde_json::Error> {
    openai_stream_body_with_image(model, messages, None)
}

pub fn openai_stream_body_with_image(model: &str, messages: &[(String, String)], image_url: Option<&str>) -> Result<String, serde_json::Error> {
    let last_user = messages.iter().rposition(|(role, _)| role == "user");
    let messages: Vec<_> = messages
        .iter()
        .enumerate()
        .map(|(i, (role, content))| {
            if let (Some(url), true) = (image_url, Some(i) == last_user) {
                serde_json::json!({
                    "role": role,
                    "content": [
                        {"type": "text", "text": content},
                        {"type": "image_url", "image_url": {"url": url}},
                    ],
                })
            } else {
                serde_json::json!({"role": role, "content": content})
            }
        })
        .collect();
    serde_json::to_string(&serde_json::json!({"model": model, "messages": messages, "stream": true}))
}

#[derive(Default)]
pub struct SseDecoder {
    pending: Vec<u8>,
}
impl SseDecoder {
    /// Feed an arbitrary network chunk and return complete `data:` payloads.
    pub fn push(&mut self, bytes: &[u8]) -> Vec<String> {
        self.pending.extend_from_slice(bytes);
        let mut out = Vec::new();
        while let Some(end) = self.pending.iter().position(|b| *b == b'\n') {
            let mut line: Vec<_> = self.pending.drain(..=end).collect();
            line.pop();
            if line.last() == Some(&b'\r') {
                line.pop();
            }
            if let Some(data) = line.strip_prefix(b"data:") {
                let data = data.strip_prefix(b" ").unwrap_or(data);
                if data != b"[DONE]" {
                    out.push(String::from_utf8_lossy(data).into_owned());
                }
            }
        }
        out
    }

    pub fn finish(&mut self) -> Vec<String> {
        let line = std::mem::take(&mut self.pending);
        let line = line.strip_suffix(b"\r").unwrap_or(&line);
        line.strip_prefix(b"data:")
            .map(|data| data.strip_prefix(b" ").unwrap_or(data))
            .filter(|data| *data != b"[DONE]")
            .map(|data| vec![String::from_utf8_lossy(data).into_owned()])
            .unwrap_or_default()
    }
}

pub fn openai_delta(data: &str) -> Option<String> {
    serde_json::from_str::<serde_json::Value>(data).ok()?.get("choices")?.as_array()?.first()?.get("delta")?.get("content")?.as_str().map(str::to_owned)
}

pub fn anthropic_body(model: &str, message: &str) -> Result<String, serde_json::Error> {
    serde_json::to_string(&serde_json::json!({
        "model": model,
        "max_tokens": 1024,
        "messages": [{"role": "user", "content": message}],
    }))
}

pub fn anthropic_messages_body(model: &str, messages: &[(String, String)]) -> Result<String, serde_json::Error> {
    anthropic_messages_body_with_image(model, messages, None)
}

pub fn anthropic_messages_body_with_image(model: &str, messages: &[(String, String)], image_url: Option<&str>) -> Result<String, serde_json::Error> {
    let last_user = messages.iter().rposition(|(role, _)| role == "user");
    let messages: Vec<_> = messages
        .iter()
        .enumerate()
        .map(|(i, (role, content))| {
            if let (Some(url), true) = (image_url, Some(i) == last_user) {
                let data = url.strip_prefix("data:image/png;base64,").unwrap_or(url);
                serde_json::json!({
                    "role": role,
                    "content": [
                        {"type": "text", "text": content},
                        {"type": "image", "source": {"type": "base64", "media_type": "image/png", "data": data}},
                    ],
                })
            } else {
                serde_json::json!({"role": role, "content": content})
            }
        })
        .collect();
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
        assert_eq!(Provider::LumidediveFree.default_endpoint(), "https://text.pollinations.ai/openai");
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
    fn pollinations_openai_response_is_readable() {
        let response = r#"{"id":"pllns_test","object":"chat.completion","model":"gpt-test","choices":[{"index":0,"message":{"role":"assistant","content":"OK"},"finish_reason":"stop"}]}"#;
        assert_eq!(parse_response(Provider::LumidediveFree, response), Some("OK".into()));
    }

    #[test]
    fn openai_messages_keep_the_conversation_roles() {
        let body = openai_messages_body("gpt-test", &[("user".into(), "Hi".into()), ("assistant".into(), "Hello".into())]).unwrap();
        assert!(body.contains(r#""role":"user""#) && body.contains(r#""role":"assistant""#));
    }

    #[test]
    fn openai_stream_body_asks_for_streaming() {
        let body = openai_stream_body("vl-free", &[("user".into(), "Look".into())]).unwrap();
        assert!(body.contains(r#""stream":true"#));
        assert_eq!(openai_delta(r#"{"choices":[{"delta":{"content":"hello"}}]}"#), Some("hello".into()));
    }

    #[test]
    fn openai_stream_body_attaches_a_requested_screenshot_to_the_latest_user_turn() {
        let body = openai_stream_body_with_image("vl-free", &[("user".into(), "What is on screen?".into())], Some("data:image/png;base64,AA==")).unwrap();
        assert!(body.contains("What is on screen?"));
        assert!(body.contains("data:image/png;base64,AA=="));
        assert!(body.contains(r#""type":"image_url""#));
    }

    #[test]
    fn sse_decoder_handles_split_chunks_and_done() {
        let mut decoder = SseDecoder::default();
        let first = br#"data: {"choices":[{"delta":{"content":"hi"#;
        assert!(decoder.push(first).is_empty());
        let payloads = decoder.push(b"\"}}]}\r\ndata: [DONE]\r\n");
        assert_eq!(payloads, [r#"{"choices":[{"delta":{"content":"hi"}}]}"#]);
        assert!(decoder.finish().is_empty());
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

    #[test]
    fn anthropic_messages_can_include_a_requested_screenshot() {
        let body = anthropic_messages_body_with_image("claude-test", &[("user".into(), "Look".into())], Some("data:image/png;base64,AA==")).unwrap();
        assert!(body.contains(r#""media_type":"image/png""#) && body.contains(r#""data":"AA==""#));
    }
}
