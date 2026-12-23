use serde_json::{json, Value};
use std::{
    fs,
    path::PathBuf,
    ptr::{null, null_mut},
};
use tao::{
    dpi::LogicalSize,
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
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

fn settings_path() -> Result<PathBuf> {
    let dir = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or(KEY_ERROR)?)
        .join("LumiGameTranslator");
    fs::create_dir_all(&dir).map_err(|_| KEY_ERROR)?;
    Ok(dir.join("settings.dat"))
}

fn dispatch(msg: &Value) -> Result<Value> {
    match msg["op"].as_str().unwrap_or_default() {
        "load" => {
            let file = settings_path()?;
            if !file.exists() {
                return Ok(json!({}));
            }
            let mut data = fs::read(file).map_err(|_| KEY_ERROR)?;
            serde_json::from_slice(&protect(&mut data, false)?).map_err(|_| KEY_ERROR)
        }
        "save" => {
            let file = settings_path()?;
            let tmp = file.with_extension("tmp");
            let mut data = msg["data"].to_string().into_bytes();
            fs::write(&tmp, protect(&mut data, true)?)
                .and_then(|_| fs::rename(tmp, file))
                .map_err(|_| KEY_ERROR)?;
            Ok(json!({}))
        }
        "pick" => {
            let picked = rfd::FileDialog::new()
                .add_filter("GGUF", &["gguf"])
                .pick_file();
            Ok(json!({"path":picked}))
        }
        "translate" => Ok(lumi::reply(&msg["data"].to_string())),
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
    let window = WindowBuilder::new()
        .with_title("Lumi Game Translator")
        .with_inner_size(LogicalSize::new(880., 800.))
        .with_min_inner_size(LogicalSize::new(360., 510.))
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
