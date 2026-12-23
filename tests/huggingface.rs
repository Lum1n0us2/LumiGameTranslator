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
        verify_document(format, &path);
        let deleted = lumi::downloads(&dir, "delete", format);
        assert_eq!(deleted["items"][format]["phase"], "missing");
    }
    fs::remove_dir_all(dir).unwrap();
}

fn verify_document(format: &str, path: &str) {
    // The second line alone is far above the original context limit. Stop
    // during it, then start a fresh job to check session cleanup and assembly.
    let long = format!(
        "Open the door.\n\n{}",
        "Please open the door. ".repeat(1700)
    );
    for (cancel, text) in [
        (true, long.as_str()),
        (false, "Open the door.\n\nClose the window."),
    ] {
        let start = lumi::begin_translation(
            &json!({
                "engine":"local","model":format,"path":path,"sourceLanguage":"English",
                "target":"Korean","text":text,"instructions":"Use polite Korean."
            })
            .to_string(),
        );
        let id = start["job"].as_u64().unwrap();
        let deadline = Instant::now() + Duration::from_secs(120);
        let mut output = String::new();
        let mut previous = 0;
        let mut stopping = false;
        loop {
            assert!(Instant::now() < deadline);
            let s = lumi::local_control(id, false);
            assert!(s["failure"].is_null() && s["error"].is_null(), "{s}");
            output.push_str(s["delta"].as_str().unwrap());
            let percent = s["percent"].as_u64().unwrap();
            assert!((previous..=100).contains(&percent));
            previous = percent;
            if s["finished"] == true {
                println!(
                    "::notice::{format} document cancel={cancel}, status {s}, result {output:?}"
                );
                assert_eq!(s["cancelled"], cancel);
                assert!(!output.contains('[') && !output.contains("Use polite Korean"));
                assert!(output.chars().any(|c| ('가'..='힣').contains(&c)));
                if cancel {
                    // A model can insert line breaks inside its answer. The
                    // committed range count tells us exactly where it stopped.
                    assert!(s["total"].as_u64().unwrap() > 3);
                    assert_eq!(s["done"], 1);
                    assert!(percent < 100 && stopping);
                    println!(
                        "::notice::{format} long source split into {} parts, stopped after {}.",
                        s["total"], s["done"]
                    );
                } else {
                    assert_eq!(percent, 100);
                    assert_eq!(s["done"], 2);
                    assert_eq!(
                        output
                            .split("\n\n")
                            .filter(|line| !line.trim().is_empty())
                            .count(),
                        2
                    );
                    println!("::notice::{format} restart and two-paragraph translation passed.");
                }
                break;
            }
            if cancel && !stopping && s["done"] == 1 {
                let ack = lumi::local_control(id, true);
                assert!(ack["error"].is_null());
                stopping = true;
            }
            thread::sleep(Duration::from_millis(25));
        }
    }
}
