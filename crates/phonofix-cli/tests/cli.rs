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

#[test]
fn trailing_punct_and_english_word_guard_across_modes() {
    let args = [
        "--lang",
        "auto",
        "--jobs",
        "2",
        "--term",
        "MCP",
        "--term",
        "Sonnet",
        "--term",
        "Typeless",
        "--word-guard",
        "看 mcp... 用 sonnet! 用 soonet. 用 sonnet+ 和 types\n",
    ];
    let want = "看 MCP... 用 Sonnet! 用 Sonnet. 用 Sonnet+ 和 types\n";
    let out = cli().args(args).output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), want);

    let mut child = cli()
        .args([
            "--lang",
            "auto",
            "--jobs",
            "2",
            "--stream",
            "--term",
            "MCP",
            "--term",
            "Sonnet",
            "--term",
            "Typeless",
            "--word-guard",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    child
        .stdin
        .take()
        .unwrap()
        .write_all("看 mcp... 用 sonnet! 用 soonet. 用 sonnet+ 和 types\n".as_bytes())
        .unwrap();
    let out = child.wait_with_output().unwrap();
    assert!(out.status.success(), "{out:?}");
    assert_eq!(String::from_utf8(out.stdout).unwrap(), want);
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

#[test]
fn streaming_flush_and_line_context() {
    use std::io::{BufRead, BufReader};
    let mut child = cli()
        .args([
            "--stream",
            "--terms",
            "tests/terms.yaml",
            "--exact",
            "--json",
        ])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .spawn()
        .unwrap();
    let mut input = child.stdin.take().unwrap();
    let mut stdout = BufReader::new(child.stdout.take().unwrap());
    for (line, expected, ending) in [
        ("Sonic 北車\r\n", "Sonnet 台北車站", "\r\n"),
        ("北車\n", "北車", "\n"),
        ("\n", "", "\n"),
    ] {
        input.write_all(line.as_bytes()).unwrap();
        let mut result = String::new();
        stdout.read_line(&mut result).unwrap();
        assert_eq!(&result[result.trim_end().len()..], ending);
        assert_eq!(
            serde_json::from_str::<serde_json::Value>(&result).unwrap()["text"],
            expected
        );
    }
    drop(input);
    assert!(child.wait().unwrap().success());
}

#[test]
fn stream_endings_and_errors() {
    let run = |data: &[u8]| {
        let mut child = cli()
            .args(["--stream", "--term", "test", "--exact"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        child.stdin.take().unwrap().write_all(data).unwrap();
        child.wait_with_output().unwrap()
    };
    assert_eq!(run(b"a\r\n\nb").stdout, b"a\r\n\nb");
    let bad = run(b"a\n\xff\n");
    assert!(!bad.status.success());
    assert!(String::from_utf8_lossy(&bad.stderr).contains("line 2"));
    for args in [
        vec!["--jobs", "0"],
        vec!["--stream", "text"],
        vec!["--stream", "--out-dir", "."],
        vec!["--force"],
        vec!["--out-dir", "."],
    ] {
        assert!(
            !cli()
                .args(["--term", "test"])
                .args(args)
                .output()
                .unwrap()
                .status
                .success()
        );
    }
}

#[test]
fn batch_preflight_and_partial_failure() {
    use std::fs;
    let root = std::env::temp_dir().join(format!("phonofix-batch-{}", std::process::id()));
    fs::create_dir(&root).unwrap();
    let a = root.join("a");
    let b = root.join("b");
    let dir = root.join("out");
    fs::create_dir(&dir).unwrap();
    for file in [&a, &b] {
        fs::write(file, "Sonic").unwrap();
    }
    let run = |args: &[&str]| {
        cli()
            .args([
                "--terms",
                "tests/terms.yaml",
                "--exact",
                "--jobs",
                "3",
                "--out-dir",
            ])
            .arg(&dir)
            .arg(&a)
            .args(args)
            .output()
            .unwrap()
    };
    let first = dir.join("a");
    let second = dir.join("b");
    fs::write(&second, "existing").unwrap();
    assert!(!run(&[b.to_str().unwrap()]).status.success());
    assert!(!run(&["--force", a.to_str().unwrap()]).status.success());
    assert!(!first.exists());
    assert_eq!(fs::read_to_string(&second).unwrap(), "existing");
    #[cfg(unix)]
    {
        fs::remove_file(&second).unwrap();
        std::os::unix::fs::symlink(&a, &second).unwrap();
        assert!(!run(&["--force", b.to_str().unwrap()]).status.success());
        assert!(!first.exists());
        assert!(second.is_symlink());
        fs::remove_file(&second).unwrap();
    }
    #[cfg(any(target_os = "macos", windows))]
    {
        let other = root.join("other");
        fs::create_dir(&other).unwrap();
        fs::write(other.join("A"), "Sonic").unwrap();
        let clash = other.join("A");
        assert!(!run(&[clash.to_str().unwrap()]).status.success());
        assert!(!first.exists());
    }
    // One name in two encodings: a single file on macOS, two files elsewhere.
    {
        let (one, two) = (root.join("caf\u{e9}"), root.join("nfd").join("cafe\u{301}"));
        fs::create_dir(root.join("nfd")).unwrap();
        fs::write(&one, "Sonic").unwrap();
        fs::write(&two, "Sonic").unwrap();
        let ok = run(&["--force", one.to_str().unwrap(), two.to_str().unwrap()]);
        assert_eq!(ok.status.success(), !cfg!(target_os = "macos"));
        assert_eq!(first.exists(), !cfg!(target_os = "macos"));
        let _ = fs::remove_file(&first);
    }
    #[cfg(unix)]
    {
        let kept = root.join("kept");
        fs::create_dir(&kept).unwrap();
        std::os::unix::fs::symlink(&kept, &first).unwrap();
        assert!(!run(&["--force"]).status.success());
        assert!(first.is_symlink());
        fs::remove_file(&first).unwrap();
    }
    fs::write(&second, "old").unwrap();
    assert!(run(&["--force", b.to_str().unwrap()]).status.success());
    assert_eq!(fs::read_to_string(&second).unwrap(), "Sonnet");
    let out = run(&["--json", root.join("missing").to_str().unwrap()]);
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("missing"));
    let value: serde_json::Value =
        serde_json::from_slice(&fs::read(dir.join("a.json")).unwrap()).unwrap();
    assert_eq!(value["text"], "Sonnet");
    assert_eq!(fs::read_to_string(&a).unwrap(), "Sonic");
    // Nothing temporary stays behind, whether the batch ran or was refused.
    assert!(fs::read_dir(&dir).unwrap().all(|f| {
        let name = f.unwrap().file_name();
        !name.to_string_lossy().starts_with(".phonofix")
    }));
    fs::remove_dir_all(root).unwrap();
}
