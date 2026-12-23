//! One library and one llama.cpp session per document.
use super::{Engine, INFERENCE, STOPPED};
use crate::{Request, Result};
use libloading::Library;
use std::{
    ffi::{c_char, c_void, CString},
    io::Read,
    sync::atomic::{AtomicBool, Ordering},
};

type Open = unsafe extern "C" fn(
    *const c_char,
    i32,
    bool,
    extern "C" fn(&AtomicBool) -> bool,
    &AtomicBool,
    *mut *mut c_void,
) -> i32;
type Part = unsafe extern "C" fn(*mut c_void, *const c_char, *mut u8, i32) -> i32;
type Close = unsafe extern "C" fn(*mut c_void);
const VERSION: &str = "llama.cpp 버전이 맞지 않습니다. 앱을 다시 설치하세요.";

extern "C" fn cancelled(stop: &AtomicBool) -> bool {
    stop.load(Ordering::Relaxed)
}

pub(super) struct Session<'a> {
    _library: Library,
    raw: *mut c_void,
    stop: &'a AtomicBool,
    part: Part,
    close: Close,
    context: usize,
    buffer: Vec<u8>,
}

impl Drop for Session<'_> {
    fn drop(&mut self) {
        // The library and cancellation flag are still alive here.
        unsafe { (self.close)(self.raw) };
    }
}

impl<'a> Session<'a> {
    pub(super) fn open(r: &Request, stop: &'a AtomicBool) -> Result<Self> {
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
        #[cfg(target_os = "android")]
        let path_lib = std::path::PathBuf::from("liblumi_inference.so");
        #[cfg(not(target_os = "android"))]
        let path_lib = std::env::current_exe()
            .map_err(|_| "설치 경로를 확인하세요.")?
            .with_file_name(libloading::library_filename("lumi_inference"));
        let mut raw = std::ptr::null_mut();
        // Resolve all functions before acquiring the native resource. The flag
        // outlives the session, and is the only data read by inference threads.
        let (library, part, close, context) = unsafe {
            let lib = Library::new(path_lib)
                .map_err(|_| "llama.cpp를 불러올 수 없습니다. 앱 설치 파일을 확인하세요.")?;
            let open = *lib.get::<Open>(b"lumi_open").map_err(|_| VERSION)?;
            let part = *lib
                .get::<Part>(b"lumi_translate_part")
                .map_err(|_| VERSION)?;
            let close = *lib.get::<Close>(b"lumi_close").map_err(|_| VERSION)?;
            let large = r.text.len() + r.instructions.len() >= 4096;
            let size = open(path.as_ptr(), bits, large, cancelled, stop, &mut raw);
            let context = match size {
                4096 | 8192 if !raw.is_null() => size as usize,
                -1 => return Err("모델을 열 수 없습니다. GGUF 파일을 확인하세요."),
                -2 => return Err("모델 파일과 선택한 양자화 형식이 다릅니다."),
                -5 => return Err(STOPPED),
                _ => return Err(INFERENCE),
            };
            (lib, part, close, context)
        };
        Ok(Self {
            _library: library,
            raw,
            stop,
            part,
            close,
            context,
            buffer: vec![0; 65536],
        })
    }

    fn invoke(&mut self, prompt: &str, count: bool) -> Result<i32> {
        if cancelled(self.stop) {
            return Err(STOPPED);
        }
        let prompt = CString::new(prompt).map_err(|_| "원문을 확인하세요.")?;
        let out = if count {
            std::ptr::null_mut()
        } else {
            self.buffer.as_mut_ptr()
        };
        // The C ABI borrows a NUL-terminated prompt and a bounded writable
        // output for this call only. A null output selects token counting.
        Ok(unsafe { (self.part)(self.raw, prompt.as_ptr(), out, self.buffer.len() as i32) })
    }
}

impl Engine for Session<'_> {
    fn context(&self) -> usize {
        self.context
    }
    fn count(&mut self, prompt: &str) -> Result<usize> {
        match self.invoke(prompt, true)? {
            n if n > 0 => Ok(n as usize),
            _ => Err(INFERENCE),
        }
    }
    fn generate(&mut self, prompt: &str) -> Result<Option<String>> {
        match self.invoke(prompt, false)? {
            -3 => Ok(None),
            -5 => Err(STOPPED),
            n if n >= 0 && n as usize <= self.buffer.len() => {
                let text =
                    std::str::from_utf8(&self.buffer[..n as usize]).map_err(|_| INFERENCE)?;
                Ok(Some(crate::nonempty(text.to_owned())?))
            }
            _ => Err(INFERENCE),
        }
    }
}
