use std::{
    io::Write,
    process::{Command, Stdio},
};
fn cli() -> Command {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_phonofix"));
    cmd.arg("correct");
    cmd
}
#[test]
fn original_context_and_offsets() {
    let out = cli()
        .args([
            "--lang",
            "auto",
            "--terms",
            "tests/terms.yaml",
            "--json",
            "--exact",
            "🙂Sonic，北車",
        ])
        .output()
        .unwrap();
    assert!(out.status.success(), "{:?}", out);
    let result: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(result["text"], "🙂Sonnet，台北車站");
    let changes = &result["changes"];
    assert_eq!(changes[0]["start"], 4);
    assert_eq!(changes[0]["end"], 9);
    assert_eq!(changes[0]["original"], "Sonic");
    assert_eq!(changes[0]["replacement"], "Sonnet");
    assert_eq!(changes[1]["start"], 12);
    assert_eq!(changes[1]["end"], 18);
}
#[test]
fn stdin_protected() {
    let mut child = cli()
        .args(["--lang", "en", "--term", "Sonnet", "--protect", "Sonic"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"Sonic sonnet\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    assert_eq!(out.stdout, b"Sonic Sonnet\n");
}
#[test]
fn dictionary_errors() {
    for path in ["tests/bad.json", "tests/missing.yaml"] {
        let out = cli().args(["--terms", path, "text"]).output().unwrap();
        assert!(!out.status.success());
        assert!(out.stdout.is_empty());
        let msg = String::from_utf8(out.stderr).unwrap();
        assert!(msg.contains(path));
        if path.ends_with(".json") {
            assert!(msg.contains("台北車站"))
        }
    }
}

#[test]
fn pinyin_stdin() {
    let mut child = Command::new(env!("CARGO_BIN_EXE_phonofix"))
        .args(["pinyin", "--json", "--term", "台北車站"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all(b"wo3 zai4 tai1 bei3 che1 zhan4\n")
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success());
    let result: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(
        result,
        serde_json::json!({"text":"wo3 zai4 台北車站\n","changes":[{"start":9,"end":29,"alias":"台北車站","original":"tai1 bei3 che1 zhan4","replacement":"台北車站","score":0.0625}]})
    );
}
#[cfg(feature = "wordlist")]
#[test]
fn combined() {
    let out = cli()
        .args([
            "--lang",
            "auto",
            "--term",
            "Haiku",
            "--term",
            "通識",
            "--term",
            "失焦",
            "--word-guard",
            "--cross-script",
            "🙂嗨酷、ハイク、同時處理、師焦、haiku",
        ])
        .output()
        .unwrap();
    assert!(out.status.success());
    assert_eq!(
        String::from_utf8(out.stdout).unwrap(),
        "🙂Haiku、Haiku、同時處理、失焦、Haiku"
    );
}
fn check(args: &[&str], want: &str) {
    let out = cli().args(args).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), want);
}
#[test]
fn auto_context() {
    check(
        &["--terms", "tests/auto.json", "aaaaaaaaaaaaaaaaaaaa搭北車"],
        "A搭台北車站",
    );
}
#[test]
fn auto_aliases() {
    check(
        &[
            "--terms",
            "tests/auto.json",
            "--exact",
            "我用恩金克斯和克勞德跟engine x",
        ],
        "我用Nginx和Claude跟Nginx",
    );
    check(&["--terms", "tests/auto.json", "克勞得"], "Claude");
}
#[test]
fn protect_term() {
    check(
        &["--terms", "tests/ai.json", "--term", "AI", "AI時代"],
        "AI時代",
    );
    check(&["--terms", "tests/ai.json", "AI時代"], "人工智慧時代");
}
#[test]
fn nullable() {
    for file in ["tests/UPPER.JSON", "tests/null.yaml"] {
        check(&["--terms", file, "台北車站"], "台北車站");
    }
}
#[test]
fn licenses() {
    let out = Command::new(env!("CARGO_BIN_EXE_phonofix"))
        .arg("licenses")
        .output()
        .unwrap();
    assert!(out.status.success());
    let s = String::from_utf8(out.stdout).unwrap();
    for name in [
        "cmudict",
        "checkpoint20.npz",
        "pypinyin",
        "jieba",
        "TSCharacters",
        "mecab-ipadic",
        "NO WARRANTY",
        "Carnegie Mellon",
        "Apache License",
        "Copyright (c) 2019 by the project authors.",
        "UNICODE LICENSE V3",
        "WHATWG",
    ] {
        assert!(s.contains(name), "{name}");
    }
}

#[test]
fn packaged_notices_match_sources() {
    let notices =
        include_str!("../../../THIRD_PARTY_NOTICES.md").replace("crates/phonofix/data/", "data/");
    let out = Command::new(env!("CARGO_BIN_EXE_phonofix"))
        .arg("licenses")
        .output()
        .unwrap();
    assert!(out.status.success());
    let printed = String::from_utf8(out.stdout).unwrap().replace("\r\n", "\n");
    assert!(printed.contains(&notices.replace("\r\n", "\n")));
    assert!(printed.contains(&include_str!("../../../LICENSE").replace("\r\n", "\n")));
    for name in [
        "cmudict",
        "g2p_en",
        "ipadic",
        "jieba",
        "lindera",
        "opencc",
        "pypinyin",
        "rust-deps",
    ] {
        let body = std::fs::read_to_string(format!("../phonofix/data/{name}.LICENSE")).unwrap();
        assert_eq!(
            body,
            std::fs::read_to_string(format!("data/{name}.LICENSE")).unwrap()
        );
        assert!(notices.contains(&format!("](data/{name}.LICENSE)")));
        let body = body.replace("\r\n", "\n");
        assert!(printed.contains(body.trim()), "{name}");
    }
    for dir in [".", "../phonofix"] {
        assert_eq!(
            std::fs::read_to_string(format!("{dir}/THIRD_PARTY_NOTICES.md")).unwrap(),
            notices
        );
        let manifest = std::fs::read_to_string(format!("{dir}/Cargo.toml")).unwrap();
        assert!(manifest.contains("MIT AND BSD-2-Clause AND Apache-2.0 AND NAIST-2003"));
    }
}
#[test]
fn workflow() {
    let yaml = std::fs::read_to_string("../../.github/workflows/rust.yml").unwrap();
    let wf: serde_json::Value = serde_norway::from_str(&yaml).unwrap();
    let job = &wf["jobs"]["check"];
    for os in ["macos-latest", "windows-latest", "ubuntu-latest"] {
        assert!(
            job["strategy"]["matrix"]["os"]
                .as_array()
                .unwrap()
                .iter()
                .any(|v| v == os)
        );
    }
    for event in ["push", "pull_request"] {
        assert!(wf["on"].as_array().unwrap().iter().any(|v| v == event));
    }
    let steps = job["steps"].as_array().unwrap();
    for action in steps.iter().filter_map(|s| s["uses"].as_str()) {
        let (_, rev) = action.split_once('@').unwrap();
        assert_eq!(rev.len(), 40);
        assert!(rev.bytes().all(|b| b.is_ascii_hexdigit()));
    }
    for check in ["fmt", "clippy", "test", "--example golden"] {
        assert!(
            steps
                .iter()
                .any(|s| s["run"].as_str().is_some_and(|cmd| cmd.contains(check)))
        );
    }
}

#[test]
fn cli_ko_and_auto() {
    check(
        &[
            "--lang",
            "ko",
            "--term",
            "오징어게임",
            "오징어 게임을 봤어요",
        ],
        "오징어게임을 봤어요",
    );
    check(
        &[
            "--lang",
            "auto",
            "--term",
            "오징어게임",
            "--term",
            "Haiku",
            "--cross-script",
            "오징어 게임과 ハイク",
        ],
        "오징어게임과 Haiku",
    );
}

#[cfg(feature = "ja")]
#[test]
fn cli_ja_and_auto() {
    check(
        &["--lang", "ja", "--term", "御茶ノ水", "お茶の水で降りる"],
        "御茶ノ水で降りる",
    );
    check(
        &["--lang", "ja", "--term", "東京駅", "東京には駅がある"],
        "東京には駅がある",
    );
    let out = cli()
        .args(["--lang", "ja", "--term", "御茶ノ水", "--json", "お茶の水へ"])
        .output()
        .unwrap();
    assert!(out.status.success(), "{out:?}");
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["text"], "御茶ノ水へ");
    assert_eq!(v["changes"][0]["original"], "お茶の水");
    assert_eq!(v["changes"][0]["start"], 0);
    assert_eq!(v["changes"][0]["end"], "お茶の水".len());
}

#[cfg(not(feature = "ja"))]
#[test]
fn cli_ja_errors_without_feature() {
    let out = cli()
        .args(["--lang", "ja", "--term", "任天堂", "人点道"])
        .output()
        .unwrap();
    assert!(!out.status.success());
    let err = String::from_utf8(out.stderr).unwrap();
    assert!(err.contains("ja"), "{err}");
}
