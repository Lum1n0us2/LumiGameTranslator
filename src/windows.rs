use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    ptr::{null, null_mut},
};
use tao::{
    dpi::{LogicalSize, PhysicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    platform::windows::{IconExtWindows, WindowBuilderExtWindows},
    window::{Icon, WindowBuilder},
};
use windows_sys::Win32::{
    Foundation::LocalFree,
    Security::Cryptography::{
        CryptProtectData, CryptUnprotectData, CRYPTPROTECT_UI_FORBIDDEN, CRYPT_INTEGER_BLOB,
    },
};

type Result<T> = std::result::Result<T, &'static str>;
const KEY_ERROR: &str = "이 Windows 계정에서 설정을 암호화하거나 복원하지 못했습니다.";

fn protect(bytes: &mut [u8], encrypt: bool) -> Result<Vec<u8>> {
    let data = CRYPT_INTEGER_BLOB {
        cbData: bytes.len() as u32,
        pbData: bytes.as_mut_ptr(),
    };
    let mut out = CRYPT_INTEGER_BLOB {
        cbData: 0,
        pbData: null_mut(),
    };
    // DPAPI allocates the output for the current Windows user.
    unsafe {
        let success = if encrypt {
            CryptProtectData(
                &data,
                null(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        } else {
            CryptUnprotectData(
                &data,
                null_mut(),
                null(),
                null(),
                null(),
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut out,
            )
        };
        if success == 0 || out.pbData.is_null() {
            return Err(KEY_ERROR);
        }
        let owned = std::slice::from_raw_parts(out.pbData, out.cbData as usize).to_vec();
        LocalFree(out.pbData.cast());
        Ok(owned)
    }
}

fn data_dir(root: &std::path::Path) -> Result<PathBuf> {
    let dir = root.join("LumiTrans");
    // Reuse an existing profile without moving keys, GGUFs or partial downloads.
    if !dir.try_exists().map_err(|_| KEY_ERROR)? {
        let legacy = root.join("LumiGameTranslator");
        if legacy.try_exists().map_err(|_| KEY_ERROR)? && legacy.is_dir() {
            return Ok(legacy);
        }
    }
    fs::create_dir_all(&dir).map_err(|_| KEY_ERROR)?;
    Ok(dir)
}

fn settings_path() -> Result<PathBuf> {
    let root = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(KEY_ERROR)?);
    Ok(data_dir(&root)?.join("settings.dat"))
}

fn read_settings(file: &std::path::Path) -> Result<Value> {
    let mut data = match fs::read(file) {
        Ok(bytes) => bytes,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(json!({})),
        Err(_) => return Err(KEY_ERROR),
    };
    let settings: Value =
        serde_json::from_slice(&protect(&mut data, false)?).map_err(|_| KEY_ERROR)?;
    if !settings.is_object() {
        return Err(KEY_ERROR);
    }
    Ok(settings)
}

fn public_settings(mut settings: Value) -> Value {
    let fields = settings.as_object_mut().unwrap();
    // Keep v0.0.4 links when their original GGUF is still present. They are
    // never targets for the download manager's delete action.
    for format in ["Q4_K_M", "Q8_0"] {
        if fields
            .get(format)
            .and_then(Value::as_str)
            .is_some_and(|path| !std::path::Path::new(path).is_file())
        {
            fields.remove(format);
        }
    }
    for (key, flag) in [("openai", "hasOpenAI"), ("google", "hasGoogle")] {
        let present = fields
            .remove(key)
            .is_some_and(|s| s.as_str().is_some_and(|k| !k.is_empty()));
        fields.insert(flag.into(), json!(present));
    }
    settings["platform"] = json!("windows");
    settings
}

fn save_settings(file: &std::path::Path, patch: &Value) -> Result<Value> {
    let mut settings = read_settings(file)?;
    for (key, value) in patch.as_object().ok_or(KEY_ERROR)? {
        if !matches!(key.as_str(), "hasOpenAI" | "hasGoogle" | "platform") {
            settings[key] = value.clone();
        }
    }
    let tmp = file.with_extension(format!("{}.tmp", std::process::id()));
    let mut data = settings.to_string().into_bytes();
    fs::write(&tmp, protect(&mut data, true)?)
        .and_then(|_| fs::rename(tmp, file))
        .map_err(|_| KEY_ERROR)?;
    Ok(public_settings(settings))
}

fn dispatch(msg: &Value) -> Result<Value> {
    match msg["op"].as_str().unwrap_or_default() {
        "load" => Ok(public_settings(read_settings(&settings_path()?)?)),
        "save" => save_settings(&settings_path()?, &msg["data"]),
        "reasoning" => Ok(lumi::reasoning_options(
            msg["data"].as_str().unwrap_or_default(),
        )),
        "models" => {
            let provider = match msg["data"]["provider"].as_str() {
                Some(p @ ("openai" | "google")) => p,
                _ => return Err("모델 제공자를 확인하세요."),
            };
            let key = match msg["data"]["key"].as_str() {
                Some(key) => key.to_owned(),
                None => read_settings(&settings_path()?)?[provider]
                    .as_str()
                    .unwrap_or_default()
                    .to_owned(),
            };
            Ok(lumi::model_list(provider, &key))
        }
        "downloads" => Ok(lumi::downloads(
            &settings_path()?.with_file_name("models"),
            msg["data"]["action"].as_str().unwrap_or_default(),
            msg["data"]["format"].as_str().unwrap_or_default(),
        )),
        "localStatus" | "localStop" => Ok(lumi::local_control(
            msg["data"].as_u64().ok_or("번역 번호를 확인하세요.")?,
            msg["op"] == "localStop",
        )),
        "translate" => {
            let mut data = msg["data"].clone();
            let key = match data["engine"].as_str() {
                Some("gpt") => "openai",
                Some("gemini" | "gemma") => "google",
                _ => return Ok(lumi::begin_translation(&data.to_string())),
            };
            data["key"] = json!(read_settings(&settings_path()?)?[key]
                .as_str()
                .unwrap_or_default());
            Ok(lumi::reply(&data.to_string()))
        }
        "copy" => {
            clipboard_win::set_clipboard_string(msg["data"].as_str().unwrap_or_default())
                .map_err(|_| "클립보드에 복사하지 못했습니다.")?;
            Ok(json!({}))
        }
        _ => Err("요청을 확인하세요."),
    }
}

pub fn run() {
    let events = EventLoopBuilder::<String>::with_user_event().build();
    let scale = events.primary_monitor().map_or(1., |m| m.scale_factor());
    let icon = |logical: f64| {
        let px = (logical * scale).round() as u32;
        Icon::from_resource(1, Some(PhysicalSize::new(px, px))).ok()
    };
    let window = WindowBuilder::new()
        .with_title("LumiTrans")
        .with_window_icon(icon(16.))
        .with_taskbar_icon(icon(32.))
        .with_inner_size(LogicalSize::new(1040., 680.))
        .with_min_inner_size(LogicalSize::new(680., 510.))
        .build(&events)
        .unwrap();
    let proxy = events.create_proxy();
    let (tx, rx) = std::sync::mpsc::channel::<String>();
    std::thread::spawn(move || {
        for raw in rx {
            let Ok(message) = serde_json::from_str::<Value>(&raw) else {
                continue;
            };
            let Some(id) = message["id"].as_u64() else {
                continue;
            };
            let value = dispatch(&message).unwrap_or_else(|error| json!({"error":error}));
            let _ = proxy.send_event(format!("window.receive({id},{value})"));
        }
    });
    let view = wry::WebViewBuilder::new()
        .with_html(include_str!("../ui/index.html"))
        .with_navigation_handler(|url| url == "about:blank")
        .with_new_window_req_handler(|_, _| wry::NewWindowResponse::Deny)
        .with_devtools(false)
        .with_ipc_handler(move |req| {
            let _ = tx.send(req.into_body());
        })
        .build(&window)
        .expect("Install Microsoft Edge WebView2 Runtime");
    events.run(move |event, _, control| {
        *control = ControlFlow::Wait;
        match event {
            Event::WindowEvent {
                window_id,
                event: WindowEvent::CloseRequested,
                ..
            } if window_id == window.id() => *control = ControlFlow::Exit,
            Event::UserEvent(script) => {
                let _ = view.evaluate_script(&script);
            }
            _ => (),
        }
    });
}

#[test]
fn new_install_and_upgrade_keep_distinct_data_paths() {
    let root = std::env::temp_dir().join(format!("lumitrans-profile-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let legacy = root.join("LumiGameTranslator");
    let current = root.join("LumiTrans");
    fs::create_dir_all(legacy.join("models")).unwrap();
    let settings = legacy.join("settings.dat");
    save_settings(&settings, &json!({"openai":"test","instructions":"존댓말"})).unwrap();
    let found = data_dir(&root).unwrap();
    assert_eq!(found, legacy);
    assert!(found.join("models").is_dir());
    assert_eq!(
        read_settings(&found.join("settings.dat")).unwrap()["openai"],
        "test"
    );
    assert!(!current.exists());
    fs::create_dir(&current).unwrap();
    assert_eq!(data_dir(&root).unwrap(), current);
    let fresh = root.join("fresh");
    assert_eq!(data_dir(&fresh).unwrap(), fresh.join("LumiTrans"));
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn dpapi_reopens_settings_without_returning_secrets() {
    let file = std::env::temp_dir().join(format!("lumi-test-{}.dat", std::process::id()));
    assert!(!file.exists());
    let saved = save_settings(&file, &json!({"openai":"test-a","google":"test-b"})).unwrap();
    assert_eq!(saved["hasOpenAI"], true);
    assert_eq!(saved["hasGoogle"], true);
    assert!(saved.get("openai").is_none() && saved.get("google").is_none());
    save_settings(&file, &json!({"instructions":"존댓말","theme":"dark"})).unwrap();
    let restored = read_settings(&file).unwrap();
    assert_eq!(restored["openai"], "test-a");
    assert_eq!(restored["google"], "test-b");
    assert_eq!(restored["instructions"], "존댓말");
    let deleted = save_settings(&file, &json!({"openai":""})).unwrap();
    assert_eq!(deleted["hasOpenAI"], false);
    assert_eq!(deleted["hasGoogle"], true);
    fs::remove_file(file).unwrap();
}
