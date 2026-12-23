use crate::Result;
use serde_json::{json, Value};
use std::{
    collections::BTreeSet,
    io::Read,
    time::{Duration, Instant},
};

const OPENAI: &str = "https://api.openai.com/v1/models";
const GOOGLE: &str = "https://generativelanguage.googleapis.com/v1beta/models";
const INVALID: &str = "모델 목록의 응답 형식이 올바르지 않습니다.";
const NETWORK: &str = "모델 목록을 불러오지 못했습니다. 인터넷 연결을 확인하고 다시 시도하세요.";

pub(super) fn valid_id(id: &str) -> bool {
    id.len() <= 128
        && id
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
}

fn text_model(id: &str) -> bool {
    valid_id(id)
        && !id.split(['-', '.']).any(|part| {
            matches!(
                part,
                "audio"
                    | "image"
                    | "tts"
                    | "transcribe"
                    | "realtime"
                    | "embedding"
                    | "previewtts"
                    | "live"
                    | "visiononly"
                    | "robotics"
                    | "imagen"
                    | "video"
                    | "aqa"
            )
        })
}

fn collect(provider: &str, mut fetch: impl FnMut(Option<&str>) -> Result<Value>) -> Result<Value> {
    let mut ids = BTreeSet::new();
    let mut token = None;
    let google = provider == "google";
    for _ in 0..20 {
        let page = fetch(token.as_deref())?;
        let items = page[if google { "models" } else { "data" }]
            .as_array()
            .ok_or(INVALID)?;
        for item in items {
            let id = if google {
                if !item["supportedGenerationMethods"]
                    .as_array()
                    .is_some_and(|list| list.iter().any(|m| m == "generateContent"))
                {
                    continue;
                }
                let Some(name) = item["name"]
                    .as_str()
                    .and_then(|s| s.strip_prefix("models/"))
                else {
                    continue;
                };
                if !name.starts_with("gemini-") && !name.starts_with("gemma-") {
                    continue;
                }
                name
            } else {
                let Some(name) = item["id"].as_str().filter(|s| s.starts_with("gpt-")) else {
                    continue;
                };
                name
            };
            if text_model(id) && !id.ends_with('-') {
                ids.insert(id.to_owned());
            }
        }
        let next = page["nextPageToken"].as_str().filter(|s| !s.is_empty());
        if !google || next.is_none() {
            let family = |prefix: &str| {
                ids.iter()
                    .rev()
                    .filter(|id| id.starts_with(prefix))
                    .collect::<Vec<_>>()
            };
            return Ok(
                json!({"gpt":family("gpt-"),"gemini":family("gemini-"),"gemma":family("gemma-")}),
            );
        }
        if next == token.as_deref() {
            return Err(INVALID);
        }
        token = next.map(str::to_owned);
    }
    Err(INVALID)
}

fn list(provider: &str, key: &str) -> Result<Value> {
    let key = key.trim();
    if key.is_empty() || key.len() > 512 || !key.bytes().all(|c| c.is_ascii_graphic()) {
        return Err("API 키를 확인하세요.");
    }
    let agent = ureq::AgentBuilder::new().redirects(0).build();
    let until = Instant::now() + Duration::from_secs(15);
    collect(provider, |page| {
        let mut request = match provider {
            "openai" => agent
                .get(OPENAI)
                .set("Authorization", &format!("Bearer {key}")),
            "google" => agent
                .get(GOOGLE)
                .query("pageSize", "1000")
                .set("x-goog-api-key", key),
            _ => return Err("모델 제공자를 확인하세요."),
        };
        if let Some(token) = page {
            request = request.query("pageToken", token);
        }
        let remaining = until
            .checked_duration_since(Instant::now())
            .ok_or(NETWORK)?;
        let res = request.timeout(remaining).call().map_err(|err| match err {
            ureq::Error::Status(400 | 401 | 403, _) => "API 키와 모델 목록 조회 권한을 확인하세요.",
            ureq::Error::Status(429, _) => "요청이 많습니다. 잠시 후 다시 시도하세요.",
            _ => NETWORK,
        })?;
        serde_json::from_reader(res.into_reader().take(4_000_000)).map_err(|_| INVALID)
    })
}

pub fn model_list(provider: &str, key: &str) -> Value {
    list(provider, key).unwrap_or_else(|error| json!({"error":error}))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gpt_deduplicates_and_filters() {
        let page = json!({"data":[{"id":"gpt-4o"},{"id":"gpt-4o"},{"id":"gpt-4o-transcribe"},
            {"id":"gpt-image-1"},{"id":"gpt-4o-realtime-preview"},{"id":"gpt-a/b"},{"id":"o1"},{"id":"gpt-5-mini"}]});
        let result = collect("openai", |_| Ok(page.clone())).unwrap();
        assert_eq!(
            result,
            json!({"gpt":["gpt-5-mini","gpt-4o"],"gemma":[],"gemini":[]})
        );
    }
    #[test]
    fn google_pages_and_methods() {
        let result=collect("google",|token| match token{
            None=>Ok(json!({"models":[
                {"name":"models/gemini-2.5-flash","supportedGenerationMethods":["generateContent"]},
                {"name":"models/gemini-embedding-001","supportedGenerationMethods":["embedContent"]},
                {"name":"models/gemini-live-x","supportedGenerationMethods":["generateContent"]},
                {"name":"models/gemini-invalid","supportedGenerationMethods":["countTokens"]}
            ],"nextPageToken":"p2"})),
            Some("p2")=>Ok(json!({"models":[{"name":"models/gemma-3-27b-it","supportedGenerationMethods":["generateContent"]}]})),
            _=>panic!("unexpected page"),
        }).unwrap();
        assert_eq!(
            result,
            json!({"gpt":[],"gemini":["gemini-2.5-flash"],"gemma":["gemma-3-27b-it"]})
        );
    }
    #[test]
    fn rejects_malformed_requests_or_page_loops() {
        assert!(list("local", "placeholder").is_err());
        assert!(list("google", "").is_err());
        assert!(list("openai", "unsafe\nheader").is_err());
        assert!(collect("openai", |_| Ok(json!({}))).is_err());
        assert!(collect("google", |_| Ok(
            json!({"models":[],"nextPageToken":"again"})
        ))
        .is_err());
    }
}
