//! Opt in only. Downloads about 3.26 GB from Tencent, never packaged in a release.
use serde_json::json;
use std::{
    fs, thread,
    time::{Duration, Instant},
};

#[test]
#[ignore = "live Hugging Face and llama.cpp check"]
fn official_models() {
    let exe = std::env::current_exe().unwrap();
    let library = std::env::var("LUMI_TEST_LIBRARY").unwrap();
    fs::copy(
        library,
        exe.with_file_name(libloading::library_filename("lumi_inference")),
    )
    .unwrap();
    let dir = std::env::temp_dir().join(format!("lumi-live-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    for format in ["Q4_K_M", "Q8_0"] {
        let deadline = Instant::now() + Duration::from_secs(600);
        let mut paused = false;
        let mut retries = 0;
        let mut state = lumi::downloads(&dir, "start", format);
        let path = loop {
            let item = &state["items"][format];
            assert!(state["error"].is_null(), "{state}");
            if item["phase"] == "installed" {
                break item["path"].as_str().unwrap().to_owned();
            }
            assert!(Instant::now() < deadline, "{state}");
            let mut action = "status";
            if item["phase"] == "failed" {
                println!("::warning::{format} {}", item["message"]);
                assert!(retries < 2, "{state}");
                retries += 1;
                thread::sleep(Duration::from_secs(4));
                action = "start";
            } else if item["phase"] == "running"
                && item["bytes"].as_u64().unwrap() > 4_000_000
                && !paused
            {
                action = "pause";
                paused = true;
            } else if item["phase"] == "paused" {
                action = "start";
            }
            thread::sleep(Duration::from_millis(150));
            state = lumi::downloads(&dir, action, format);
        };
        println!(
            "::notice::{format} downloaded and verified, {} bytes",
            fs::metadata(&path).unwrap().len()
        );
        for (from, to, text) in [
            ("English", "Korean", "Open the door."),
            ("Chinese", "Japanese", "请打开门。"),
            ("Japanese", "English", "ドアを開けてください。"),
            ("Korean", "Chinese", "문을 열어 주세요."),
        ] {
            let output = lumi::reply(
                &json!({"engine":"local","model":format,"path":path,
                "sourceLanguage":from,"target":to,"text":text})
                .to_string(),
            );
            println!("::notice::{format} {from} to {to}: {output}");
            // Check for at least one character in the requested writing system.
            let result = output["text"].as_str().unwrap_or_default();
            assert!(
                result.chars().any(|c| match to {
                    "Korean" => ('가'..='힣').contains(&c),
                    "Japanese" => ('ぁ'..='ヿ').contains(&c),
                    "English" => c.is_ascii_alphabetic(),
                    "Chinese" => ('一'..='鿿').contains(&c),
                    _ => false,
                }),
                "{output}"
            );
        }
        let deleted = lumi::downloads(&dir, "delete", format);
        assert_eq!(deleted["items"][format]["phase"], "missing");
    }
    fs::remove_dir_all(dir).unwrap();
}
