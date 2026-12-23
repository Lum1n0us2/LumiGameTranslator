use serde::Deserialize;
use serde_json::{json, Value};
use std::{ffi::CString, io::Read, time::Duration};

mod download;
pub use download::downloads;
mod models;
pub use models::model_list;
mod reasoning;
pub use reasoning::reasoning_options;

#[derive(Deserialize, PartialEq)]
#[serde(rename_all = "lowercase")]
enum Engine {
    Gpt,
    Gemini,
    Gemma,
    Local,
}

#[derive(Deserialize)]
struct Request {
    engine: Engine,
    text: String,
    #[serde(rename = "sourceLanguage")]
    source_language: String,
    target: String,
    #[serde(default)]
    instructions: String,
    #[serde(default)]
    model: String,
    #[serde(default)]
    effort: String,
    #[serde(default)]
    key: String,
    #[serde(default)]
    path: String,
}

type Result<T> = std::result::Result<T, &'static str>;

const LANGUAGES: [&str; 4] = ["Chinese", "Japanese", "English", "Korean"];

fn prompt(r: &Request) -> Result<String> {
    if r.text.trim().is_empty() || r.text.contains('\0') {
        return Err("번역할 원문을 입력하세요.");
    }
    if !LANGUAGES.contains(&r.source_language.as_str()) || !LANGUAGES.contains(&r.target.as_str()) {
        return Err("원문 언어와 번역 언어를 확인하세요.");
    }
    if r.source_language == r.target {
        return Err("원문 언어와 번역 언어를 다르게 선택하세요.");
    }
    if r.instructions.chars().count() > 4000 || r.instructions.contains('\0') {
        return Err("번역 지침은 4,000자 이내로 입력하세요.");
    }
    let instructions = r.instructions.trim();
    // Hy-MT3 can echo Korean when an English prompt asks for Chinese. Use
    // Tencent's Chinese task template and keep the target next to the text.
    if r.engine == Engine::Local && r.target == "Chinese" {
        let source = match r.source_language.as_str() {
            "Korean" => "韩语",
            "Japanese" => "日语",
            "English" => "英语",
            _ => return Err("원문 언어를 확인하세요."),
        };
        let mut task = format!("原文语言：{source}。\n");
        if !instructions.is_empty() {
            task.push_str(&format!("翻译要求：{instructions}\n"));
        }
        return Ok(format!(
            "{task}将以下文本翻译为中文，注意只需要输出翻译后的结果，不要额外解释：\n\n{}",
            r.text
        ));
    }
    let mut task = format!("Translate the following text from {} into {}. Note that you should only output the translated result without any additional explanation.", r.source_language, r.target);
    if !instructions.is_empty() {
        task.push_str("\n\n[Translation instructions]\n");
        task.push_str(instructions);
        task.push_str("\n\n[Source text]");
        return Ok(format!("{task}\n{}", r.text));
    }
    Ok(format!("{task}\n\n{}", r.text))
}

struct ApiCall {
    url: String,
    header: &'static str,
    credential: String,
    body: Value,
}

fn api_call(r: &Request, input: &str) -> Result<ApiCall> {
    let key = r.key.trim();
    if key.is_empty() || !key.bytes().all(|c| c.is_ascii_graphic()) {
        return Err("설정에서 API 키를 확인하세요.");
    }
    let id = r.model.trim();
    let prefix = match r.engine {
        Engine::Gpt => "gpt-",
        Engine::Gemini => "gemini-",
        Engine::Gemma => "gemma-",
        Engine::Local => return Err("로컬 모델은 API를 사용하지 않습니다."),
    };
    if !id.starts_with(prefix) || id.len() <= prefix.len() || !models::valid_id(id) {
        return Err("설정에서 모델 목록을 새로고침하고 모델을 선택하세요.");
    }
    let mut call = if r.engine == Engine::Gpt {
        ApiCall {
            url: "https://api.openai.com/v1/responses".into(),
            header: "Authorization",
            credential: format!("Bearer {key}"),
            body: json!({"model":id,"input":input,"store":false}),
        }
    } else {
        ApiCall {
            url: format!(
                "https://generativelanguage.googleapis.com/v1beta/models/{id}:generateContent"
            ),
            header: "x-goog-api-key",
            credential: key.into(),
            // generateContent has no store field. Civic integrity now has
            // its own flag in GenerationConfig instead of a harm category.
            body: json!({
                "contents":[{"role":"user","parts":[{"text":input}]}],
                "safetySettings": [
                    {"category":"HARM_CATEGORY_HARASSMENT","threshold":"OFF"},
                    {"category":"HARM_CATEGORY_HATE_SPEECH","threshold":"OFF"},
                    {"category":"HARM_CATEGORY_SEXUALLY_EXPLICIT","threshold":"OFF"},
                    {"category":"HARM_CATEGORY_DANGEROUS_CONTENT","threshold":"OFF"}
                ],
                "generationConfig":{"enableEnhancedCivicAnswers":false}
            }),
        }
    };
    reasoning::apply(&mut call.body, id, &r.effort);
    Ok(call)
}

fn parse_response(engine: &Engine, data: &Value) -> Result<String> {
    let mut result = String::new();
    if engine == &Engine::Gpt {
        if data["status"] == "incomplete" {
            return Err("번역이 중단됐습니다. 원문을 나누어 번역하세요.");
        }
        for item in data["output"].as_array().into_iter().flatten() {
            for part in item["content"].as_array().into_iter().flatten() {
                if part["type"] == "output_text" {
                    result.push_str(part["text"].as_str().unwrap_or_default());
                }
            }
        }
    } else {
        let candidate = &data["candidates"][0];
        if candidate["finishReason"] == "MAX_TOKENS" {
            return Err("원문을 나누어 번역하세요.");
        }
        for part in candidate["content"]["parts"]
            .as_array()
            .into_iter()
            .flatten()
        {
            if part["thought"] != true {
                result.push_str(part["text"].as_str().unwrap_or_default());
            }
        }
    }
    nonempty(result)
}

fn nonempty(text: String) -> Result<String> {
    if text.trim().is_empty() {
        Err("번역 결과가 없습니다. 원문이나 모델을 변경하세요.")
    } else {
        Ok(text.trim().to_owned())
    }
}

fn cloud(r: &Request, input: &str) -> Result<String> {
    let call = api_call(r, input)?;
    let agent = ureq::AgentBuilder::new()
        .redirects(0)
        .timeout(Duration::from_secs(90))
        .build();
    let res = agent
        .post(&call.url)
        .set(call.header, &call.credential)
        .send_json(call.body)
        .map_err(|e| match e {
            ureq::Error::Status(401 | 403, _) => "API 키와 모델 접근 권한을 확인하세요.",
            ureq::Error::Status(400 | 404, _) => {
                "API 키를 확인하고 목록에서 다른 모델을 선택하세요."
            }
            ureq::Error::Status(413, _) => {
                "요청이 너무 큽니다. 원문을 나누거나 번역 지침을 줄이세요."
            }
            ureq::Error::Status(429, _) => "사용 한도를 확인하고 잠시 후 다시 시도하세요.",
            ureq::Error::Status(_, _) => "번역 서비스에서 요청을 처리하지 못했습니다.",
            _ => "번역 서비스에 연결할 수 없습니다. 인터넷 연결을 확인하세요.",
        })?;
    let data = serde_json::from_reader(res.into_reader().take(2_000_000))
        .map_err(|_| "번역 서비스의 응답을 읽을 수 없습니다.")?;
    parse_response(&r.engine, &data)
}

fn local(r: &Request, input: &str) -> Result<String> {
    #[cfg(all(windows, target_arch = "x86_64"))]
    if !(is_x86_feature_detected!("avx2")
        && is_x86_feature_detected!("fma")
        && is_x86_feature_detected!("f16c")
        && is_x86_feature_detected!("bmi2"))
    {
        return Err("이 CPU는 로컬 모델을 지원하지 않습니다. 클라우드 모델을 선택하세요.");
    }
    let bits = match r.model.as_str() {
        "Q4_K_M" => 4,
        "Q8_0" => 8,
        _ => return Err("양자화 형식을 선택하세요."),
    };
    let mut magic = [0; 4];
    if std::fs::File::open(&r.path)
        .and_then(|mut f| f.read_exact(&mut magic))
        .is_err()
        || &magic != b"GGUF"
    {
        return Err("설정에서 Hy-MT3 GGUF 모델을 다운로드하세요.");
    }
    let path = CString::new(r.path.as_str()).map_err(|_| "파일 경로를 확인하세요.")?;
    let prompt = CString::new(input).map_err(|_| "원문을 확인하세요.")?;
    #[cfg(target_os = "android")]
    let library = std::path::PathBuf::from("liblumi_inference.so");
    #[cfg(not(target_os = "android"))]
    let library = std::env::current_exe()
        .map_err(|_| "설치 경로를 확인하세요.")?
        .with_file_name(libloading::library_filename("lumi_inference"));
    let mut buf = vec![0u8; 65536];
    type Translate = unsafe extern "C" fn(
        *const std::ffi::c_char,
        i32,
        *const std::ffi::c_char,
        *mut u8,
        i32,
    ) -> i32;
    // Load only the packaged library. Both C strings and the writable output
    // buffer live for the entire synchronous call to native/translate.cpp.
    let len = unsafe {
        let lib = libloading::Library::new(library)
            .map_err(|_| "llama.cpp를 불러올 수 없습니다. 앱 설치 파일을 확인하세요.")?;
        let translate: libloading::Symbol<Translate> = lib
            .get(b"lumi_translate")
            .map_err(|_| "llama.cpp 버전이 맞지 않습니다.")?;
        translate(
            path.as_ptr(),
            bits,
            prompt.as_ptr(),
            buf.as_mut_ptr(),
            buf.len() as i32,
        )
    };
    match len {
        -1 => Err("모델을 열 수 없습니다. GGUF 파일을 확인하세요."),
        -2 => Err("모델 파일과 선택한 양자화 형식이 다릅니다."),
        -3 => Err("로컬 모델의 토큰 한도를 초과했습니다. 원문을 나누거나 번역 지침을 줄이세요."),
        0..=65536 => nonempty(String::from_utf8_lossy(&buf[..len as usize]).to_string()),
        _ => Err("로컬 번역에 실패했습니다. 여유 메모리를 확인하세요."),
    }
}

fn translate(request: &str) -> Result<String> {
    let r: Request = serde_json::from_str(request).map_err(|_| "번역 설정을 확인하세요.")?;
    let input = prompt(&r)?;
    match r.engine {
        Engine::Local => local(&r, &input),
        _ => cloud(&r, &input),
    }
}

pub fn reply(request: &str) -> Value {
    match translate(request) {
        Ok(text) => json!({"text":text}),
        Err(message) => json!({"error":message}),
    }
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_dev_lumi_translator_MainActivity_reasoningOptions(
    mut env: jni::JNIEnv,
    _this: jni::objects::JObject,
    model: jni::objects::JString,
) -> jni::sys::jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let id: String = env.get_string(&model).ok()?.into();
        env.new_string(reasoning_options(&id).to_string())
            .ok()
            .map(|s| s.into_raw())
    }))
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut())
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_dev_lumi_translator_MainActivity_listModels(
    mut env: jni::JNIEnv,
    _this: jni::objects::JObject,
    provider: jni::objects::JString,
    key: jni::objects::JString,
) -> jni::sys::jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let provider: String = env.get_string(&provider).ok()?.into();
        let key: String = env.get_string(&key).ok()?.into();
        let result = model_list(&provider, &key);
        env.new_string(result.to_string())
            .ok()
            .map(|s| s.into_raw())
    }))
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut())
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_dev_lumi_translator_MainActivity_translate(
    mut env: jni::JNIEnv,
    _this: jni::objects::JObject,
    input: jni::objects::JString,
) -> jni::sys::jstring {
    let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let raw: String = env.get_string(&input).ok()?.into();
        env.new_string(reply(&raw).to_string())
            .ok()
            .map(|s| s.into_raw())
    }));
    result.ok().flatten().unwrap_or(std::ptr::null_mut())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn request(engine: &str, model: &str) -> Request {
        serde_json::from_value(json!({"engine":engine,"model":model,"text":"Hello\nworld","sourceLanguage":"English","target":"Korean","key":"sample"})).unwrap()
    }
    #[test]
    fn language_directions_and_invalid_pairs() {
        let mut r = request("gpt", "gpt-5-mini");
        for from in LANGUAGES {
            for to in LANGUAGES {
                r.source_language = from.into();
                r.target = to.into();
                if from == to {
                    assert!(prompt(&r).is_err());
                } else {
                    let input = prompt(&r).unwrap();
                    assert!(input.contains(&format!("from {from} into {to}.")));
                }
            }
        }
        for (from, to) in [("auto", "Korean"), ("Japanese", "Spanish"), ("", "English")] {
            r.source_language = from.into();
            r.target = to.into();
            assert!(prompt(&r).is_err());
        }
    }
    #[test]
    fn hy_mt3_chinese_prompt_preserves_source_and_instructions() {
        for (source, name) in [
            ("Korean", "韩语"),
            ("Japanese", "日语"),
            ("English", "英语"),
        ] {
            let mut r = request("local", "Q4_K_M");
            r.source_language = source.into();
            r.target = "Chinese".into();
            r.instructions = "고유명사는 유지하세요.".into();
            let input = prompt(&r).unwrap();
            assert!(input.starts_with(&format!("原文语言：{name}。")));
            assert!(input.contains(&r.instructions));
            assert!(input.contains("翻译为中文"));
            assert!(input.ends_with(&format!("\n\n{}", r.text)));
        }
    }
    #[test]
    fn openai_responses() {
        let r = request("gpt", "gpt-4.1-mini");
        let call = api_call(&r, &prompt(&r).unwrap()).unwrap();
        assert_eq!(call.credential, "Bearer sample");
        assert_eq!(call.body["store"], false);
        assert!(call.body.get("safety").is_none());
        assert!(call.body["input"]
            .as_str()
            .unwrap()
            .ends_with("Hello\nworld"));
        let data = json!({"output":[{"type":"reasoning"},{"content":[{"type":"output_text","text":"안녕"}]}]});
        assert_eq!(parse_response(&r.engine, &data).unwrap(), "안녕");
    }
    #[test]
    fn selected_effort_is_sent_only_in_the_matching_provider_field() {
        for (engine, model, effort, config) in [
            ("gpt", "gpt-5.4-mini", "xhigh", json!({"effort":"xhigh"})),
            ("gpt", "gpt-5.1", "none", json!({"effort":"none"})),
            (
                "gemini",
                "gemini-2.5-flash",
                "0",
                json!({"thinkingBudget":0}),
            ),
            (
                "gemini",
                "gemini-2.5-pro",
                "2048",
                json!({"thinkingBudget":2048}),
            ),
            (
                "gemini",
                "gemini-3-flash-preview",
                "low",
                json!({"thinkingLevel":"LOW"}),
            ),
            (
                "gemma",
                "gemma-4-31b-it",
                "high",
                json!({"thinkingLevel":"HIGH"}),
            ),
        ] {
            let mut r = request(engine, model);
            let default = api_call(&r, "test").unwrap().body;
            assert!(default.get("reasoning").is_none());
            assert!(default["generationConfig"].get("thinkingConfig").is_none());
            assert!(reasoning_options(model)["levels"]
                .as_array()
                .unwrap()
                .contains(&json!(effort)));
            r.effort = effort.into();
            let mut body = api_call(&r, "test").unwrap().body;
            let section = if engine == "gpt" {
                &mut body
            } else {
                &mut body["generationConfig"]
            };
            let field = if engine == "gpt" {
                "reasoning"
            } else {
                "thinkingConfig"
            };
            assert_eq!(section.as_object_mut().unwrap().remove(field), Some(config));
            assert_eq!(body, default);
        }
    }
    #[test]
    fn google_models() {
        for (name, id) in [("gemini", "gemini-2.5-flash"), ("gemma", "gemma-3-27b-it")] {
            let r = request(name, id);
            let call = api_call(&r, "Hello").unwrap();
            assert!(call.url.ends_with(&format!("/{id}:generateContent")));
            assert!(!call.url.contains("sample"));
            assert_eq!(call.header, "x-goog-api-key");
            assert!(call.body.get("store").is_none());
            let settings = call.body["safetySettings"].as_array().unwrap();
            assert_eq!(settings.len(), 4);
            assert!(settings.iter().all(|s| s["threshold"] == "OFF"));
            assert_eq!(
                call.body["generationConfig"]["enableEnhancedCivicAnswers"],
                false
            );
            let data = json!({"candidates":[{"content":{"parts":[{"thought":true,"text":"skip"},{"text":"안"},{"text":"녕"}]}}]});
            assert_eq!(parse_response(&r.engine, &data).unwrap(), "안녕");
        }
    }
    #[test]
    fn separates_instructions_from_text_for_all_engines() {
        for (engine, id) in [
            ("gpt", "gpt-4.1-mini"),
            ("gemini", "gemini-2.5-flash"),
            ("gemma", "gemma-3-27b-it"),
            ("local", "Q8_0"),
            ("local", "Q4_K_M"),
        ] {
            let mut r = request(engine, id);
            let plain = prompt(&r).unwrap();
            assert!(plain.contains("from English into Korean."));
            r.instructions = "  \n".into();
            assert_eq!(plain, prompt(&r).unwrap());
            r.instructions = "존댓말로 번역하세요.\n아이템 이름은 유지하세요.".into();
            let formatted = prompt(&r).unwrap();
            assert!(
                formatted.ends_with(&format!("{}\n\n[Source text]\n{}", r.instructions, r.text))
            );
            if r.engine != Engine::Local {
                let body = api_call(&r, &formatted).unwrap().body;
                let content = if r.engine == Engine::Gpt {
                    &body["input"]
                } else {
                    &body["contents"][0]["parts"][0]["text"]
                };
                assert_eq!(content, &formatted);
            }
            r.instructions = "가𠮷".repeat(2000);
            r.text = "안녕하세요.\n".repeat(5000);
            let long = prompt(&r).unwrap();
            assert!(long.contains(&r.instructions));
            assert!(long.ends_with(&r.text));
            r.instructions.push('가');
            assert!(prompt(&r).is_err());
        }
    }
    #[test]
    fn input_and_model_guards() {
        let mut r = request("gemma", "gemma-3/../../test");
        assert!(api_call(&r, "hi").is_err());
        r.model = "gemma-3-27b-it".into();
        r.key = "bad\r\nheader".into();
        assert!(api_call(&r, "hi").is_err());
        for invalid in ["", "  \n", "abc\0def"] {
            r.text = invalid.into();
            assert!(prompt(&r).is_err());
        }
        assert!(parse_response(&Engine::Gpt, &json!({})).is_err());
    }
    #[test]
    fn local_never_uses_cloud() {
        for format in ["Q4_K_M", "Q8_0"] {
            assert!(api_call(&request("local", format), "hi").is_err());
            let msg = reply(
                &json!({"engine":"local","model":format,"text":"hi","sourceLanguage":"English","target":"Korean"}).to_string(),
            );
            assert!(msg["error"].as_str().unwrap().contains("GGUF"));
        }
    }
}
