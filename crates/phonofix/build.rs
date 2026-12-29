#![forbid(unsafe_code)]
use std::path::Path;

// Let a partial source distribution report missing data on first use of
// the affected backend, without disabling the other language.
fn main() {
    for (flag, file) in [
        ("has_chars", "pinyin_chars.json"),
        ("has_phrases", "pinyin_phrases.json"),
        ("has_cmu", "cmudict.dict"),
        ("has_gru", "gru.bin"),
        ("has_ts", "ts_chars.txt"),
        ("has_words", "jieba_dict.txt"),
    ] {
        println!("cargo::rustc-check-cfg=cfg({flag})");
        println!("cargo::rerun-if-changed=data/{file}");
        if Path::new("data").join(file).is_file() {
            println!("cargo::rustc-cfg={flag}");
        }
    }
}
