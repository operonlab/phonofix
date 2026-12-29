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
    assert_eq!(result["text"], "🙂新詞，台北車站");
    let changes = &result["changes"];
    assert_eq!(changes[0]["start"], 4);
    assert_eq!(changes[0]["end"], 9);
    assert_eq!(changes[0]["original"], "Sonic");
    assert_eq!(changes[0]["replacement"], "新詞");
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
        serde_json::json!({"text":"wo3 zai4 台北車站\n","changes":[{"start":2,"end":6,"original":"tai1 bei3 che1 zhan4","replacement":"台北車站","score":0.0625}]})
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
