//! App-managed GGUFs. The UI can select a format, never a URL or a delete path.
use crate::Result;
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File, OpenOptions},
    io::{self, Read, Write},
    path::{Path, PathBuf},
    sync::{
        atomic::{AtomicU64, AtomicU8, Ordering::SeqCst},
        Arc, Mutex,
    },
    thread::{self, JoinHandle},
    time::Duration,
};

const BASE: &str = "https://huggingface.co/tencent/Hy-MT3-1.8B-GGUF/resolve/02969629feae5b30a9c084179517a5de188f8862";
const DISK: &str = "모델을 저장할 수 없습니다. 저장 공간과 폴더 권한을 확인하세요.";
const NETWORK: &str = "Hugging Face에 연결하지 못했습니다. 네트워크를 확인하고 다시 시도하세요.";
const INTERRUPTED: &str = "다운로드가 중단됐습니다. 연결을 확인한 뒤 이어받으세요.";
const INVALID: &str = "모델 파일이 손상됐습니다. 다시 다운로드하세요.";
const BUSY: &str = "다른 다운로드 작업이 끝난 뒤 다시 시도하세요.";
const SPACE: &str = "저장 공간이 부족합니다. 여유 공간을 확보한 뒤 다시 시도하세요.";

#[derive(Clone, Copy)]
struct Model {
    format: &'static str,
    size: u64,
    hash: &'static str,
}
const MODELS: [Model; 2] = [
    Model {
        format: "Q4_K_M",
        size: 1_348_432_160,
        hash: "bae6e591103654ff43ef0de7d1492f6e6df1f955505f6bb2cc52e86fc399a942",
    },
    Model {
        format: "Q8_0",
        size: 1_908_528_448,
        hash: "03e246991a57d31fe01ac203331e032eabd327ffd0098e570411b811f6119af8",
    },
];

impl Model {
    fn file(self) -> String {
        format!("Hy-MT3-1.8B-{}.gguf", self.format)
    }
    fn part(self, dir: &Path) -> PathBuf {
        dir.join(format!("{}.part", self.file()))
    }
}

const RUNNING: u8 = 0;
const PAUSE: u8 = 1;
const CANCEL: u8 = 2;
const VERIFY: u8 = 3;
const FINISH: u8 = 4;

#[derive(Default)]
struct Progress {
    phase: AtomicU8,
    bytes: AtomicU64,
}
impl Progress {
    fn stopped(&self) -> bool {
        matches!(self.phase.load(SeqCst), PAUSE | CANCEL)
    }
}
struct Transfer {
    model: Model,
    state: Arc<Progress>,
    worker: JoinHandle<Result<()>>,
}
#[derive(Default)]
struct Manager {
    active: Option<Transfer>,
    errors: [Option<&'static str>; 2],
}
static MANAGER: Mutex<Manager> = Mutex::new(Manager {
    active: None,
    errors: [None; 2],
});

fn remove(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(_) => Err(DISK),
    }
}

fn ensure_space(dir: &Path, bytes: u64) -> Result<()> {
    if fs2::available_space(dir).map_err(|_| DISK)? < bytes + 16 * 1024 * 1024 {
        return Err(SPACE);
    }
    Ok(())
}

fn fetch(model: Model, offset: u64) -> Result<ureq::Response> {
    let client = ureq::AgentBuilder::new()
        .https_only(true)
        .timeout_connect(Duration::from_secs(12))
        .timeout_read(Duration::from_secs(25))
        .redirects(8)
        .build();
    let mut req = client
        .get(&format!("{BASE}/{}?download=true", model.file()))
        .set("Accept-Encoding", "identity");
    if offset > 0 {
        req = req.set("Range", &format!("bytes={offset}-"));
    }
    req.call().map_err(|error| match error {
        ureq::Error::Status(401 | 403, _) => {
            "Hugging Face에서 다운로드를 거부했습니다. 잠시 후 다시 시도하세요."
        }
        ureq::Error::Status(404, _) => "Hugging Face에서 모델 파일을 찾지 못했습니다.",
        ureq::Error::Status(429, _) => "다운로드 요청이 많습니다. 잠시 후 다시 시도하세요.",
        _ => NETWORK,
    })
}

// Accept only the exact remainder. If a CDN ignores Range and sends the full
// file instead, start over rather than appending a duplicate prefix.
fn response_offset(res: &ureq::Response, offset: u64, total: u64) -> Result<u64> {
    let start = match res.status() {
        200 => 0,
        206 if res.header("Content-Range")
            == Some(&format!("bytes {offset}-{}/{total}", total - 1)) =>
        {
            offset
        }
        _ => return Err("서버가 잘못된 파일 범위를 반환했습니다. 다시 시도하세요."),
    };
    if res
        .header("Content-Length")
        .is_some_and(|n| n.parse::<u64>().ok() != Some(total - start))
    {
        return Err("서버의 모델 크기가 예상과 다릅니다.");
    }
    Ok(start)
}

fn transfer(
    model: Model,
    dir: &Path,
    state: &Progress,
    get: impl FnOnce(Model, u64) -> Result<ureq::Response>,
) -> Result<()> {
    let part = model.part(dir);
    let offset = fs::metadata(&part).map(|m| m.len()).unwrap_or(0);
    if offset > model.size {
        return Err(INVALID);
    }
    state.bytes.store(offset, SeqCst);
    let mut buf = vec![0; 256 * 1024];
    if offset < model.size {
        ensure_space(dir, model.size - offset)?;
        let res = get(model, offset)?;
        let mut pos = response_offset(&res, offset, model.size)?;
        if state.stopped() {
            return Ok(());
        }
        let mut input = res.into_reader();
        let mut out = OpenOptions::new()
            .create(true)
            .write(true)
            .append(pos > 0)
            .truncate(pos == 0)
            .open(&part)
            .map_err(|_| DISK)?;
        state.bytes.store(pos, SeqCst);
        while pos < model.size {
            if state.stopped() {
                return Ok(());
            }
            let n = input.read(&mut buf).map_err(|_| INTERRUPTED)?;
            if n == 0 {
                return Err(INTERRUPTED);
            }
            if pos + n as u64 > model.size {
                return Err(INVALID);
            }
            out.write_all(&buf[..n]).map_err(|_| DISK)?;
            pos += n as u64;
            state.bytes.store(pos, SeqCst);
        }
        out.sync_all().map_err(|_| DISK)?;
    }
    if state
        .phase
        .compare_exchange(RUNNING, VERIFY, SeqCst, SeqCst)
        .is_err()
    {
        return Ok(());
    }
    let mut file = File::open(&part).map_err(|_| DISK)?;
    let mut hasher = Sha256::new();
    loop {
        if state.stopped() {
            return Ok(());
        }
        let n = file.read(&mut buf).map_err(|_| DISK)?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    drop(file);
    if format!("{:x}", hasher.finalize()) != model.hash {
        return Err(INVALID);
    }
    if state
        .phase
        .compare_exchange(VERIFY, FINISH, SeqCst, SeqCst)
        .is_ok()
    {
        fs::rename(&part, dir.join(model.file())).map_err(|_| DISK)?;
    }
    Ok(())
}

fn run(
    model: Model,
    dir: &Path,
    state: &Progress,
    get: impl FnOnce(Model, u64) -> Result<ureq::Response>,
) -> Result<()> {
    let result = transfer(model, dir, state, get);
    let phase = state.phase.swap(FINISH, SeqCst);
    if phase == CANCEL || result == Err(INVALID) {
        remove(&model.part(dir))?;
    }
    if phase == CANCEL || phase == PAUSE {
        Ok(())
    } else {
        result
    }
}

// Separate process lock for multiple desktop instances. The file survives a
// crash but its OS lock is released, leaving the partial download resumable.
fn lock(dir: &Path) -> Result<File> {
    let file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(false)
        .open(dir.join("models.lock"))
        .map_err(|_| DISK)?;
    file.try_lock().map_err(|_| BUSY)?;
    Ok(file)
}

impl Manager {
    fn reap(&mut self) {
        if self.active.as_ref().is_some_and(|t| t.worker.is_finished()) {
            let task = self.active.take().unwrap();
            let i = MODELS
                .iter()
                .position(|m| m.format == task.model.format)
                .unwrap();
            self.errors[i] = task.worker.join().unwrap_or(Err(INTERRUPTED)).err();
        }
    }

    fn command(&mut self, dir: &Path, action: &str, format: &str) -> Result<Value> {
        self.reap();
        if action != "status" {
            let i = MODELS
                .iter()
                .position(|m| m.format == format)
                .ok_or("모델 형식을 확인하세요.")?;
            let model = MODELS[i];
            let path = dir.join(model.file());
            if let Some(task) = &self.active {
                if task.model.format != format || !matches!(action, "pause" | "cancel") {
                    return Err(BUSY);
                }
                let next = if action == "pause" { PAUSE } else { CANCEL };
                for phase in [RUNNING, VERIFY] {
                    if task
                        .state
                        .phase
                        .compare_exchange(phase, next, SeqCst, SeqCst)
                        .is_ok()
                    {
                        break;
                    }
                }
            } else {
                fs::create_dir_all(dir).map_err(|_| DISK)?;
                let guard = lock(dir)?;
                self.errors[i] = None;
                match action {
                    "start" if !path.exists() => {
                        let folder = dir.to_owned();
                        let state = Arc::new(Progress::default());
                        let progress = state.clone();
                        let worker = thread::Builder::new()
                            .name("lumi-model".into())
                            .spawn(move || {
                                let _guard = guard;
                                run(model, &folder, &progress, fetch)
                            })
                            .map_err(|_| "다운로드를 시작하지 못했습니다.")?;
                        self.active = Some(Transfer {
                            model,
                            state,
                            worker,
                        });
                    }
                    "start" | "pause" => {}
                    "cancel" => remove(&model.part(dir))?,
                    "delete" => remove(&path)?,
                    _ => return Err("모델 작업을 확인하세요."),
                }
            }
        }
        let mut items = json!({});
        for (i, model) in MODELS.iter().enumerate() {
            let path = dir.join(model.file());
            let installed = path.is_file();
            let mut bytes = fs::metadata(model.part(dir)).map(|m| m.len()).unwrap_or(0);
            let phase = if let Some(t) = self
                .active
                .as_ref()
                .filter(|t| t.model.format == model.format)
            {
                bytes = t.state.bytes.load(SeqCst);
                match t.state.phase.load(SeqCst) {
                    PAUSE => "pausing",
                    CANCEL => "cancelling",
                    VERIFY | FINISH => "verifying",
                    _ => "running",
                }
            } else if installed {
                "installed"
            } else if self.errors[i].is_some() {
                "failed"
            } else if bytes > 0 {
                "paused"
            } else {
                "missing"
            };
            items[model.format] = json!({"phase":phase,"bytes":bytes,"total":model.size,
                                       "path":installed.then_some(path),"message":self.errors[i]});
        }
        Ok(json!({"items":items,"active":self.active.as_ref().map(|t|t.model.format)}))
    }
}

pub fn downloads(dir: &Path, action: &str, format: &str) -> Value {
    MANAGER
        .lock()
        .unwrap_or_else(|p| p.into_inner())
        .command(dir, action, format)
        .unwrap_or_else(|error| json!({"error":error}))
}

#[cfg(target_os = "android")]
#[no_mangle]
pub extern "system" fn Java_dev_lumi_translator_ModelDownloads_command(
    mut env: jni::JNIEnv,
    _this: jni::objects::JObject,
    dir: jni::objects::JString,
    action: jni::objects::JString,
    format: jni::objects::JString,
) -> jni::sys::jstring {
    std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        let dir: String = env.get_string(&dir).ok()?.into();
        let action: String = env.get_string(&action).ok()?.into();
        let format: String = env.get_string(&format).ok()?.into();
        let value = downloads(Path::new(&dir), &action, &format);
        env.new_string(value.to_string()).ok().map(|s| s.into_raw())
    }))
    .ok()
    .flatten()
    .unwrap_or(std::ptr::null_mut())
}

#[cfg(test)]
mod tests {
    use super::*;
    const FIXTURE: Model = Model {
        format: "fixture",
        size: 9,
        hash: "3ce8c80b427a890daeb87536e5fcfe4ea812e0b1df55525e0041c24436c9c977",
    };

    fn temp(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "lumi-{name}-{}-{:?}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        fs::create_dir(&dir).unwrap();
        dir
    }
    fn full(data: &str) -> Result<ureq::Response> {
        Ok(ureq::Response::new(200, "OK", data).unwrap())
    }
    fn partial(start: u64) -> Result<ureq::Response> {
        Ok(format!("HTTP/1.1 206 Partial Content\r\nContent-Range: bytes {start}-8/9\r\nContent-Length: 5\r\n\r\n-test").parse().unwrap())
    }
    #[test]
    fn resume_after_interruption_checks_entire_file() {
        let dir = temp("resume");
        let part = FIXTURE.part(&dir);
        let path = dir.join(FIXTURE.file());
        let attempt = |get: fn(Model, u64) -> Result<ureq::Response>| {
            run(FIXTURE, &dir, &Progress::default(), get)
        };
        assert_eq!(attempt(|_, _| full("GGUF")), Err(INTERRUPTED));
        assert!(!path.exists());
        assert!(attempt(|_, _| partial(3)).is_err());
        assert_eq!(fs::read(&part).unwrap(), b"GGUF");
        attempt(|_, offset| {
            assert_eq!(offset, 4);
            partial(offset)
        })
        .unwrap();
        assert_eq!(fs::read(&path).unwrap(), b"GGUF-test");
        assert!(!part.exists());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn ignored_range_restarts_and_wrong_digest_is_removed() {
        let dir = temp("hash");
        let part = FIXTURE.part(&dir);
        let path = dir.join(FIXTURE.file());
        fs::write(&part, b"bad").unwrap();
        assert_eq!(
            run(FIXTURE, &dir, &Progress::default(), |_, _| full(
                "GGUF-fake"
            )),
            Err(INVALID)
        );
        assert!(!part.exists() && !path.exists());
        fs::write(&part, b"bad").unwrap();
        run(FIXTURE, &dir, &Progress::default(), |_, _| {
            full("GGUF-test")
        })
        .unwrap();
        assert_eq!(fs::read(path).unwrap(), b"GGUF-test");
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn pause_cancel_and_completed_partial() {
        let dir = temp("pause");
        let part = FIXTURE.part(&dir);
        fs::write(&part, b"GGUF").unwrap();
        for phase in [PAUSE, CANCEL] {
            let state = Progress::default();
            run(FIXTURE, &dir, &state, |_, _| {
                state.phase.store(phase, SeqCst);
                partial(4)
            })
            .unwrap();
            assert_eq!(part.exists(), phase == PAUSE);
        }
        fs::write(&part, b"GGUF-test").unwrap();
        run(FIXTURE, &dir, &Progress::default(), |_, _| {
            panic!("already complete")
        })
        .unwrap();
        assert!(dir.join(FIXTURE.file()).is_file());
        fs::remove_dir_all(dir).unwrap();
    }
    #[test]
    fn discovers_models_and_restricts_deletion_to_known_files() {
        let dir = temp("paths");
        let mut manager = Manager::default();
        let path = dir.join(MODELS[0].file());
        fs::write(&path, b"existing").unwrap();
        fs::write(MODELS[1].part(&dir), b"partial").unwrap();
        let items = manager.command(&dir, "status", "").unwrap();
        assert_eq!(items["items"]["Q4_K_M"]["path"], json!(path));
        assert_eq!(items["items"]["Q8_0"]["phase"], "paused");
        assert!(manager.command(&dir, "delete", "../unrelated").is_err());
        assert!(manager
            .command(&dir, "start", "https://example.org")
            .is_err());
        manager.command(&dir, "cancel", "Q8_0").unwrap();
        assert!(path.exists());
        manager.command(&dir, "delete", "Q4_K_M").unwrap();
        assert!(!path.exists());
        fs::remove_dir_all(dir).unwrap();
    }
}
