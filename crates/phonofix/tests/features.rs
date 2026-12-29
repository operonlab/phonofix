use phonofix::{Corrector, Lang};
use serde_json::json;
#[cfg(feature = "wordlist")]
#[test]
fn conversions() {
    let c = Corrector::new(
        Lang::Zh,
        json!({
            "軟體":{"convert":["軟件"]},"影片":{"convert":["視頻"]},"品質":{"convert":["質量"]},
            "程式":{"convert":["程序"],"exclude_when":["法律"]},"使用者":{"convert":["用戶"]},
            "記憶體":{"convert":["內存"]},"支援":{"convert":["支持"]},"巨集":{"convert":["宏"]},
            "演算法":{"convert":["算法"]},"專案":{"convert":["項目"]}
        }),
    )
    .unwrap();
    for (input, expected) in [
        ("這個視頻的質量很好", "這個影片的品質很好"),
        ("软件和视频的质量", "軟體和影片的品質"),
        ("伺服器的資源不夠", "伺服器的資源不夠"),
        ("宏偉的建築", "宏偉的建築"),
        ("使用戶外電源", "使用戶外電源"),
        ("程序員寫算法", "程式員寫演算法"),
        ("演算法很快", "演算法很快"),
        ("按照法律程序走", "按照法律程序走"),
        ("我支持這個項目", "我支援這個專案"),
        ("宏、內存", "巨集、記憶體"),
        ("视频、視屏、事頻", "影片、視屏、事頻"),
        ("演算法、演算法", "演算法、演算法"),
    ] {
        assert_eq!(c.correct_exact(input).unwrap(), expected);
        assert_eq!(c.correct(input).unwrap(), expected)
    }
}
#[cfg(feature = "wordlist")]
#[test]
fn priority() {
    let c=Corrector::new(Lang::Zh,json!({"影片":{"aliases":["短片"],"convert":["視頻"],"keywords":["看"]},"新詞":{"aliases":["視頻"],"weight":9}})).unwrap();
    assert_eq!(c.correct("看短片和視頻").unwrap(), "看影片和影片");
    assert_eq!(c.correct("視頻").unwrap(), "新詞");
}
#[test]
fn english() {
    let c = Corrector::new(Lang::En, json!({"color":{"convert":["colour"]}})).unwrap();
    assert_eq!(
        c.correct_exact("COLOUR colours discolour Colour2").unwrap(),
        "color colours discolour Colour2"
    );
}
#[cfg(feature = "wordlist")]
#[test]
fn guard() {
    let mut c = Corrector::new(Lang::Zh, json!(["通識", "失焦"])).unwrap();
    assert_eq!(
        c.correct("同時處理，畫面師焦了").unwrap(),
        "通識處理，畫面失焦了"
    );
    c.options.word_guard = true;
    assert_eq!(
        c.correct("同時處理，畫面師焦了").unwrap(),
        "同時處理，畫面失焦了"
    );
    let mut c = Corrector::new(Lang::Zh, json!({"通識":["同時"]})).unwrap();
    c.options.word_guard = true;
    assert_eq!(c.correct("同時處理").unwrap(), "通識處理");
    assert_eq!(c.correct_exact("同時處理").unwrap(), "通識處理");
}
#[cfg(not(feature = "wordlist"))]
#[test]
fn unavailable() {
    let mut c = Corrector::new(Lang::Zh, json!(["通識"])).unwrap();
    c.options.word_guard = true;
    assert!(c.correct("同時").unwrap_err().contains("wordlist"));
    let c = Corrector::new(Lang::Zh, json!({"影片":{"convert":["視頻"]}})).unwrap();
    assert!(c.correct_exact("視頻").unwrap_err().contains("wordlist"));
    let mut c = Corrector::new(Lang::En, json!(["Haiku"])).unwrap();
    c.options.cross_script = true;
    assert!(c.correct("嗨酷").unwrap_err().contains("wordlist"));
    assert_eq!(c.correct("ハイク").unwrap(), "Haiku");
}
#[test]
fn phonetic_input() {
    let c = Corrector::new(
        Lang::Zh,
        json!({"台北車站":["北車"],"你好":[],"影片":{"convert":["視頻"]}}),
    )
    .unwrap();
    let r = c
        .correct_pinyin(" ni hao   ni1 hao1\nbei3  che1  ni9 hao3 shi4 pin2 ")
        .unwrap();
    assert_eq!(r.text, " 你好   ni1 hao1\n台北車站  ni9 hao3 shi4 pin2 ");
    let a = &r.changes[1];
    assert_eq!((a.start, a.end, a.original.as_str()), (4, 6, "bei3  che1"));
    assert_eq!(r.changes[0].score, 0.);
    assert_eq!(
        c.correct_pinyin("tai1 bei3 che1 zhan4").unwrap().changes[0].score,
        0.0625
    );
    assert_eq!(
        c.correct_pinyin("tai bei chx zhan").unwrap().text,
        "tai bei chx zhan"
    );
}
#[cfg(feature = "wordlist")]
#[test]
fn cross() {
    let mut c = Corrector::new(Lang::En, json!(["Haiku", "issues", "Kafka", "MCP"])).unwrap();
    assert_eq!(c.correct("嗨酷").unwrap(), "嗨酷");
    c.options.cross_script = true;
    assert_eq!(c.correct_exact("嗨酷").unwrap(), "嗨酷");
    assert_eq!(
        c.correct("嗨酷、ハイク、海口、衣袖、卡夫卡、エムシーピー")
            .unwrap(),
        "Haiku、Haiku、海口、衣袖、卡夫卡、エムシーピー"
    );
    let mut tie = Corrector::new(Lang::En, json!(["Haiku", "haiku"])).unwrap();
    tie.options.cross_script = true;
    assert_eq!(tie.correct("嗨酷").unwrap(), "嗨酷");
    let z = Corrector::new(Lang::Zh, json!({"新詞":{"aliases":["嗨酷"],"weight":1}})).unwrap();
    assert_eq!(c.correct_joint(&z, "嗨酷", false).unwrap().text, "新詞");
}
#[cfg(feature = "wordlist")]
#[test]
fn benchmark() {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../../tests/golden/cross_script.json")).unwrap();
    for (name, min, negatives, n) in [
        ("zh", 7, include_str!("zh.txt"), 200),
        ("katakana", 15, include_str!("ja.txt"), 80),
    ] {
        let mut c = Corrector::new(Lang::En, data[name]["terms"].clone()).unwrap();
        c.options.cross_script = true;
        let mut hits = 0;
        for pair in data[name]["pairs"].as_array().unwrap() {
            let heard = pair["heard"].as_str().unwrap();
            let input = pair["text"].as_str().unwrap_or(heard);
            let out = c.correct(input).unwrap();
            if out != input {
                assert_eq!(out, input.replace(heard, pair["term"].as_str().unwrap()));
                hits += 1
            }
        }
        assert!(hits >= min);
        let cases: std::collections::HashSet<_> = negatives.split_whitespace().collect();
        assert!(cases.len() >= n);
        let errors: Vec<_> = cases
            .into_iter()
            .filter_map(|s| {
                let out = c.correct(s).unwrap();
                (out != s).then_some((s, out))
            })
            .collect();
        assert!(errors.is_empty(), "{errors:?}");
    }
}

#[cfg(feature = "wordlist")]
#[test]
fn combined_dictionary_negatives() {
    let data: serde_json::Value =
        serde_json::from_str(include_str!("../../../tests/golden/cross_script.json")).unwrap();
    let terms: Vec<_> = ["zh", "katakana"]
        .into_iter()
        .flat_map(|key| data[key]["terms"].as_array().unwrap())
        .collect();
    let mut c = Corrector::new(Lang::En, json!(terms)).unwrap();
    c.options.cross_script = true;
    for s in include_str!("ja.txt")
        .split_whitespace()
        .chain(include_str!("zh.txt").split_whitespace())
    {
        assert_eq!(c.correct(s).unwrap(), s);
    }
}
