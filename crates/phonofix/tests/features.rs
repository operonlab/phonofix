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
    assert_eq!(
        (a.start, a.end, a.original.as_str()),
        (19, 29, "bei3  che1")
    );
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
#[test]
fn long_oov() {
    assert!(phonofix::to_ipa(&"a".repeat(41)).unwrap().is_empty());
    assert!(!phonofix::to_ipa(&"a".repeat(40)).unwrap().is_empty());
}
#[cfg(feature = "wordlist")]
#[test]
fn folded_context() {
    let d=phonofix::Dictionary::parse(json!({"程式":{"convert":["程序"],"exclude_when":["訴訟"]},"軟體":{"convert":["軟件"],"keywords":["電腦"]},"影片":{"convert":["視頻"]},"別詞":{"aliases":["软件"],"weight":0.1}})).unwrap();
    for protect in ["視頻", "视频"] {
        let c = Corrector::from_dict(Lang::Zh, d.clone(), &[protect.into()]).unwrap();
        assert_eq!(c.correct("按照诉讼程序走").unwrap(), "按照诉讼程序走");
        assert_eq!(c.correct("电脑软件").unwrap(), "电脑軟體");
        assert_eq!(
            c.correct("這個视频很好，視頻").unwrap(),
            "這個视频很好，視頻"
        );
        assert_eq!(
            c.correct_with_changes("电脑软件", true).unwrap().changes[0].score,
            -0.8
        );
    }
}
#[cfg(feature = "wordlist")]
#[test]
fn folded_term() {
    let c = Corrector::new(Lang::Zh, json!({"軟體":{"convert":["軟件"]},"AI軟件":[]})).unwrap();
    assert_eq!(c.correct_exact("AI軟件和AI软件").unwrap(), "AI軟件和AI软件");
}
#[cfg(feature = "wordlist")]
#[test]
fn compound() {
    let c=Corrector::new(Lang::Zh,json!({"品質":{"convert":["質量"]},"支援":{"convert":["支持"]},"程式":{"convert":["程序"]},"影片":{"convert":["視頻"]}})).unwrap();
    assert_eq!(
        c.correct("物質量、支持率、小程序、程序員、視頻網站")
            .unwrap(),
        "物質量、支持率、小程序、程式員、影片網站"
    );
}
#[cfg(feature = "wordlist")]
#[test]
fn longer_literal() {
    let c = Corrector::new(
        Lang::Zh,
        json!({"巨集":{"convert":["宏"]},"宏觀經濟":{"aliases":["宏 觀"],"weight":9.0}}),
    )
    .unwrap();
    assert_eq!(c.correct_exact("宏 觀").unwrap(), "宏觀經濟");
}
#[cfg(feature = "wordlist")]
#[test]
fn longer_conversion() {
    let c = Corrector::new(
        Lang::Zh,
        json!({"資料庫":{"convert":["數據庫"]},"資料":{"convert":["數據"],"weight":0.5}}),
    )
    .unwrap();
    assert_eq!(
        c.correct_with_changes("數據庫", false).unwrap().changes[0].end,
        9
    );
}
#[test]
fn kana_common() {
    let mut c = Corrector::new(
        Lang::En,
        json!([
            "Claude", "Rust", "Haiku", "Flask", "Whisper", "Quota", "Quarter"
        ]),
    )
    .unwrap();
    c.options.cross_script = true;
    let s = "クラウド、リスト、ハイキング、ハイテク、フランク、ウィスキー、クォーター";
    assert_eq!(c.correct(s).unwrap(), s);
}
#[test]
fn kana_parts() {
    let mut c = Corrector::new(Lang::En, json!(["Claude", "Haiku", "Opus"])).unwrap();
    c.options.cross_script = true;
    assert_eq!(
        c.correct("クロード・ハイク、ハイク・モデル").unwrap(),
        "Claude・Haiku、Haiku・モデル"
    );
}
#[test]
fn kana_targets() {
    let mut c = Corrector::new(
        Lang::En,
        json!({"Nginx":["engine x"],"DOCKER":[],"CLAUDE":[],"OPENAI":[],"MCP":[]}),
    )
    .unwrap();
    c.options.cross_script = true;
    assert_eq!(
        c.correct("エンジンエックス、ドッカー、クロード、オープンエーアイ、エムシーピー")
            .unwrap(),
        "Nginx、DOCKER、CLAUDE、OPENAI、エムシーピー"
    );
}
#[test]
fn pinyin_boundaries() {
    let c = Corrector::new(Lang::Zh, json!({"台北車站":["北車"],"女人":[],"綠色":[]})).unwrap();
    for (s, want) in [
        ("wo3 zai4 tai1 bei3 che1 zhan4.", "wo3 zai4 台北車站."),
        ("「NÜ3 ren2」 LÜ4 se4", "「女人」 綠色"),
        (
            "wo3 zai4 tai1 bei3\nche1 zhan4",
            "wo3 zai4 tai1 bei3\nche1 zhan4",
        ),
    ] {
        assert_eq!(c.correct_pinyin(s).unwrap().text, want);
    }
}

#[cfg(feature = "wordlist")]
#[test]
fn auto_fold_and_protect_alias() {
    let dict=phonofix::Dictionary::parse(json!({"Claude":{"aliases":["克勞德"],"convert":["競品"],"keywords":["電腦"]},"影片":{"aliases":["视频"],"convert":["視頻"]},"軟體":{"convert":["軟件"]},"AI軟件":[]})).unwrap();
    let (en, zh) = Corrector::auto(dict, &["視頻".into()]).unwrap();
    assert_eq!(
        en.correct_joint(&zh, "电脑克勞德、视频、AI软件", true)
            .unwrap()
            .text,
        "电脑Claude、视频、AI软件"
    );
    assert_eq!(en.correct_joint(&zh, "视频", false).unwrap().text, "视频");
}
#[test]
fn auto_spaced_english_alias() {
    let dict =
        phonofix::Dictionary::parse(json!({"人工智慧":["artificial intelligence"]})).unwrap();
    let (en, zh) = Corrector::auto(dict, &[]).unwrap();
    assert_eq!(
        en.correct_joint(&zh, "artificial intelligence時代", true)
            .unwrap()
            .text,
        "人工智慧時代"
    );
}
#[test]
fn pinyin_replay() {
    let c = Corrector::new(Lang::Zh, json!({"台北車站":["北車"],"女人":[]})).unwrap();
    let text = "🚉「bei3 che1」， NÜ3 ren2!";
    let r = c.correct_pinyin(text).unwrap();
    assert_eq!(r.text, "🚉「台北車站」， 女人!");
    assert_eq!(r.changes[0].alias, "北車");
    for ch in r.changes {
        assert_eq!(&text[ch.start..ch.end], ch.original);
    }
}
#[test]
fn adjacent_punctuation() {
    let c = Corrector::new(Lang::Zh, json!(["女人", "綠色"])).unwrap();
    assert_eq!(
        c.correct_pinyin("NÜ3 ren2，LÜ4 se4!").unwrap().text,
        "女人，綠色!"
    );
}
#[test]
fn modern_kana() {
    let extra: std::collections::HashSet<_> = include_str!("../data/katakana_extra.txt")
        .split_whitespace()
        .collect();
    assert!(extra.len() >= 80);
    for s in ["クラウド", "アプリ", "スマホ", "ブラウザ"] {
        assert!(extra.contains(s));
    }
}
#[cfg(feature = "wordlist")]
#[test]
fn mixed_term_stays_intact() {
    let c = Corrector::new(Lang::Zh, json!({"軟體":{"convert":["軟件"]},"AI軟件":[]})).unwrap();
    assert_eq!(c.correct("AI軟件和AI软件").unwrap(), "AI軟件和AI软件");
}
#[cfg(feature = "wordlist")]
#[test]
fn auto_unrelated_conversion() {
    for terms in [
        json!({"AI":[],"人工智慧":["AI"]}),
        json!({"AI":[],"人工智慧":["AI"],"無關詞":{"convert":["別的詞"]}}),
    ] {
        let (en, zh) = Corrector::auto(phonofix::Dictionary::parse(terms).unwrap(), &[]).unwrap();
        assert!(
            en.correct_joint(&zh, "AI時代", false)
                .unwrap()
                .changes
                .is_empty()
        );
    }
}
#[cfg(feature = "wordlist")]
#[test]
fn conversion_over_homophone() {
    let c = Corrector::new(
        Lang::Zh,
        json!({"影片":{"convert":["視頻"]},"視屏":{"weight":9}}),
    )
    .unwrap();
    assert_eq!(c.correct("視頻").unwrap(), "影片");
}

#[test]
fn review_pinyin_han_edges() {
    let c = Corrector::new(Lang::Zh, json!({"台北車站":["北車"]})).unwrap();
    for (left, right) in [("我去", ""), ("", "在哪"), ("去", "玩")] {
        let r = c
            .correct_pinyin(&format!("{left}tai1 bei3 che1 zhan4{right}"))
            .unwrap();
        assert_eq!(r.text, format!("{left}台北車站{right}"));
    }
}

#[test]
fn review_kana_dots() {
    let mut c = Corrector::new(Lang::En, json!(["Haiku", "Claude"])).unwrap();
    c.options.cross_script = true;
    #[cfg(feature = "wordlist")]
    assert_eq!(c.correct("項目・ハイク").unwrap(), "項目・Haiku");
    let s = "・ハイク\n・クロード\n・・ハイク・・";
    let r = c.correct_with_changes(s, false).unwrap();
    assert_eq!(r.text, "・Haiku\n・Claude\n・・Haiku・・");
    for ch in r.changes {
        assert!(!s[ch.start..ch.end].contains('・'));
    }
}

#[test]
fn review_ascii_auto() {
    let dict = phonofix::Dictionary::parse(
        json!({"人工智慧":["artificial intelligence","AI"],"視窗":["win"]}),
    )
    .unwrap();
    let (en, zh) = Corrector::auto(dict, &[]).unwrap();
    for exact in [false, true] {
        let s = "nonartificial intelligence WAIT OPENAI AI時代 window win視窗 1AI ai5 我Ai和WIN Artificial Intelligence";
        assert_eq!(
            en.correct_joint(&zh, s, exact).unwrap().text,
            "nonartificial intelligence WAIT OPENAI 人工智慧時代 window 視窗視窗 1AI ai5 我人工智慧和視窗 人工智慧"
        );
    }
}

#[test]
fn review_kana_auto() {
    let dict = phonofix::Dictionary::parse(
        json!({"Haiku":["ハイク","はいく"],"Nginx":["エンジンエックス"]}),
    )
    .unwrap();
    let (en, zh) = Corrector::auto(dict, &[]).unwrap();
    for exact in [true, false] {
        assert_eq!(
            en.correct_joint(
                &zh,
                "ハイクとエンジンエックス・はいく ハイキング アハイク ハイクス",
                exact
            )
            .unwrap()
            .text,
            "HaikuとNginx・Haiku ハイキング アハイク ハイクス"
        );
    }
}

#[test]
fn review_long_alias() {
    let c = Corrector::new(
        Lang::En,
        json!({"BoxA":{"aliases":["my colour box"],"weight":9.0},"color":{"convert":["colour"]}}),
    )
    .unwrap();
    for s in ["My Colour Box", "MY COLOUR BOX"] {
        assert_eq!(c.correct(s).unwrap(), "BoxA");
    }
}

#[test]
fn review_unicode_convert() {
    let c = Corrector::new(
        Lang::En,
        json!({"Café":{"convert":["café"]},"color":{"convert":["colour"]}}),
    )
    .unwrap();
    assert_eq!(c.correct_exact("CAFÉ café").unwrap(), "Café Café");
    let r = c.correct_with_changes("İ COLOUR", true).unwrap();
    assert_eq!(r.text, "İ color");
    assert_eq!(r.changes[0].start, 3);
}
#[cfg(feature = "wordlist")]
#[test]
fn short_forms() {
    let c = Corrector::new(
        Lang::Zh,
        json!({
            "台北車站":{"convert":["北車"]},
            "永和豆漿":{"convert":["永豆","勇鬥"],"keywords":["吃","喝","早餐"]},
            "勇者鬥惡龍":{"convert":["勇鬥","永豆"],"keywords":["玩","遊戲","破關"]}
        }),
    )
    .unwrap();
    for (input, expected) in [
        ("我在北車等你", "我在台北車站等你"),
        ("我在被車撞", "我在被車撞"),
        ("東北車站", "東北車站"),
        ("早餐去吃勇鬥", "早餐去吃永和豆漿"),
        ("昨天玩永豆", "昨天玩勇者鬥惡龍"),
        ("一邊玩勇鬥一邊吃永豆", "一邊玩勇者鬥惡龍一邊吃永和豆漿"),
        ("永豆很讚", "永豆很讚"),
    ] {
        assert_eq!(c.correct(input).unwrap(), expected);
    }
}
