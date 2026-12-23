//! One list of accepted values drives the native request and the settings slider.
//! Empty effort leaves provider defaults unchanged, including older saved settings.
use serde_json::{json, Value};

const STANDARD: &[&str] = &["low", "medium", "high"];
const EXTENDED: &[&str] = &["low", "medium", "high", "xhigh"];
const MINIMAL: &[&str] = &["minimal", "low", "medium", "high"];
const PRO: &[&str] = &["medium", "high", "xhigh"];

fn base_id(id: &str) -> &str {
    // Dated OpenAI snapshots share the options of the corresponding base model.
    if id.starts_with("gpt-") {
        if let Some((base, date)) = id
            .len()
            .checked_sub(11)
            .and_then(|n| id.split_at_checked(n))
        {
            if date.bytes().enumerate().all(|(i, c)| match i {
                0 | 5 | 8 => c == b'-',
                _ => c.is_ascii_digit(),
            }) {
                return base;
            }
        }
    }
    id.strip_suffix("-preview").unwrap_or(id)
}

fn levels(id: &str) -> &'static [&'static str] {
    match base_id(id) {
        "gpt-5" | "gpt-5-mini" | "gpt-5-nano" => MINIMAL,
        "gpt-5.1" => &["none", "low", "medium", "high"],
        "gpt-5.2" | "gpt-5.4" | "gpt-5.4-mini" | "gpt-5.4-nano" | "gpt-5.5" => {
            &["none", "low", "medium", "high", "xhigh"]
        }
        "gpt-5.2-pro" | "gpt-5.4-pro" | "gpt-5.5-pro" => PRO,
        "gpt-5-codex" | "gpt-5.1-codex" | "gpt-5.1-codex-mini" => STANDARD,
        "gpt-5.1-codex-max" | "gpt-5.2-codex" | "gpt-5.3-codex" => EXTENDED,
        "gpt-5.6-sol" | "gpt-5.6-terra" | "gpt-5.6-luna" | "gpt-6-astra" | "gpt-6-sol"
        | "gpt-6-luna" | "gpt-6.1-sol" | "gpt-6.1-terra" | "gpt-6.2-sol" | "gpt-6.2-astra"
        | "gpt-6.3-astra" => &["low", "medium", "high", "xhigh", "max"],

        // Gemini 2.5 uses token budgets rather than named thinking levels.
        "gemini-2.5-flash"
        | "gemini-2.5-flash-lite"
        | "gemini-2.5-flash-preview-09-2025"
        | "gemini-2.5-flash-lite-preview-09-2025" => &["0", "512", "2048", "8192", "24576"],
        "gemini-2.5-pro" => &["128", "512", "2048", "8192", "32768"],
        "gemini-3-pro" => &["low", "high"],
        "gemini-3.1-pro"
        | "gemini-3.1-pro-preview-customtools"
        | "gemini-4-carbon"
        | "gemini-4-argon" => STANDARD,
        "gemini-3-flash"
        | "gemini-3.1-flash-lite"
        | "gemini-3.5-flash"
        | "gemini-3.5-flash-lite"
        | "gemini-3.6-flash"
        | "gemini-3.8-flash"
        | "gemini-flash-latest"
        | "gemini-flash-lite-latest" => MINIMAL,
        "gemini-4-neon" | "gemini-4-hydrogen" => EXTENDED,
        "gemini-helium" => &["minimal", "low", "medium", "high", "xhigh"],
        "gemma-4-31b-it" | "gemma-4-26b-a4b-it" | "gemma-4-e4b-it" | "gemma-4-e2b-it" => {
            &["minimal", "high"]
        }
        _ => &[],
    }
}

pub fn reasoning_options(model: &str) -> Value {
    json!({"levels":levels(model)})
}

pub(super) fn apply(body: &mut Value, model: &str, effort: &str) {
    if !levels(model).contains(&effort) {
        return;
    }
    if model.starts_with("gpt-") {
        body["reasoning"] = json!({"effort":effort});
    } else {
        body["generationConfig"]["thinkingConfig"] = match effort.parse::<u32>() {
            Ok(tokens) => json!({"thinkingBudget":tokens}),
            Err(_) => json!({"thinkingLevel":effort.to_ascii_uppercase()}),
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unknown_models_and_unavailable_steps_use_api_defaults() {
        for (id, effort) in [
            ("gpt-4.1", "medium"),
            ("gpt-5-chat-latest", "high"),
            ("gpt-5.4-pro", "none"),
            ("gemini-2.5-pro", "0"),
            ("gemini-3-pro-preview", "medium"),
            ("gemma-3-27b-it", "high"),
            ("gemma-4-31b-it", "low"),
            ("Q8_0", "high"),
            ("gpt-5.4", "arbitrary"),
            ("gemini-2.5-flash", "999999"),
        ] {
            let mut body = json!({});
            apply(&mut body, id, effort);
            assert_eq!(body, json!({}), "{id}");
        }
    }

    #[test]
    fn snapshots_and_variants() {
        assert_eq!(levels("gpt-5.4-mini-2026-03-17"), levels("gpt-5.4-mini"));
        assert_eq!(levels("gpt-5-mini-2025-08-07"), MINIMAL);
        assert_eq!(levels("gemini-3.1-pro-preview"), STANDARD);
        assert_eq!(levels("gemma-4-26b-a4b-it"), &["minimal", "high"]);
        assert_eq!(levels("gpt-5.6-luna").last(), Some(&"max"));
        assert!(levels("gpt-5-unknown").is_empty());
    }
}
