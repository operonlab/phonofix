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

#[cfg(feature = "ja")]
#[test]
fn japanese_variants_particles_and_boundaries() {
    // Must not swallow surrounding particles or cross punctuation/whitespace/newlines.
    let station = Corrector::new(Lang::Ja, json!(["東京駅"])).unwrap();
    assert_eq!(
        station.correct("東京には駅がある").unwrap(),
        "東京には駅がある"
    );
    assert_eq!(station.correct("東京、駅がある").unwrap(), "東京、駅がある");
    assert_eq!(station.correct("東京 駅がある").unwrap(), "東京 駅がある");
    assert_eq!(station.correct("東京\n駅がある").unwrap(), "東京\n駅がある");

    // Orthographic variants match by homophone without special cases.
    let variants = Corrector::new(
        Lang::Ja,
        json!({
            "髙島屋": {"reading": ["たかしまや"]},
            "文藝春秋": {"reading": ["ぶんげいしゅんじゅう"]},
            "御茶ノ水": {"reading": ["おちゃのみず"]},
            "薬屋のひとりごと": {"reading": ["くすりやのひとりごと"]}
        }),
    )
    .unwrap();
    for (input, expected) in [
        ("高島屋で買った", "髙島屋で買った"),
        ("文芸春秋を読む", "文藝春秋を読む"),
        ("お茶の水で降りる", "御茶ノ水で降りる"),
        ("薬屋の独り言が好き", "薬屋のひとりごとが好き"),
    ] {
        assert_eq!(variants.correct(input).unwrap(), expected, "{input}");
    }

    // Without reading, dictionary segmentation still works for regular/variant kanji.
    let no_reading = Corrector::new(Lang::Ja, json!(["髙島屋", "文藝春秋", "御茶ノ水"])).unwrap();
    assert_eq!(no_reading.correct("高島屋へ行く").unwrap(), "髙島屋へ行く");
    assert_eq!(
        no_reading.correct("文芸春秋を買う").unwrap(),
        "文藝春秋を買う"
    );
    assert_eq!(
        no_reading.correct("お茶の水で待つ").unwrap(),
        "御茶ノ水で待つ"
    );

    // Single common noun or verb token must not be replaced by phonetic match.
    let guard = Corrector::new(
        Lang::Ja,
        json!({
            "特製テスト語": {"reading": ["かいしゃ"]},
            "動詞テスト語": {"reading": ["たべる"]}
        }),
    )
    .unwrap();
    assert_eq!(guard.correct("会社に行く").unwrap(), "会社に行く");
    assert_eq!(guard.correct("ご飯を食べる").unwrap(), "ご飯を食べる");
}

#[cfg(feature = "ja")]
#[test]
fn japanese_features_config_and_protect() {
    let dict = phonofix::Dictionary::parse(json!({
        "任天堂": {
            "reading": ["にんてんどう"],
            "aliases": ["ニンテンド"],
            "keywords": ["ゲーム"]
        },
        "京都駅": {
            "convert": ["京駅"],
            "exclude_when": ["仮名"]
        }
    }))
    .unwrap();
    let c = Corrector::from_dict(Lang::Ja, dict, &["人点道".into()]).unwrap();
    // Protect blocks phonetic replacement.
    assert_eq!(c.correct("ゲームの人点道").unwrap(), "ゲームの人点道");
    // Explicit alias works in both exact and fuzzy modes, and as phonetic target.
    assert_eq!(
        c.correct_exact("ゲームのニンテンド").unwrap(),
        "ゲームの任天堂"
    );
    assert_eq!(c.correct("ゲームのニンテント").unwrap(), "ゲームの任天堂");
    // Keywords gate replacement.
    assert_eq!(c.correct("ニンテンドの話").unwrap(), "ニンテンドの話");
    // Convert + exclude_when.
    assert_eq!(c.correct_exact("京駅に着いた").unwrap(), "京都駅に着いた");
    assert_eq!(
        c.correct_exact("仮名の京駅に着いた").unwrap(),
        "仮名の京駅に着いた"
    );
}

#[cfg(not(feature = "ja"))]
#[test]
fn japanese_unavailable_without_feature() {
    let err = Corrector::new(Lang::Ja, json!(["任天堂"]))
        .err()
        .expect("Lang::Ja should error without ja feature");
    assert!(err.contains("ja"), "{err}");

    // Auto mode without Japanese terms must succeed even without ja feature.
    let dict = phonofix::Dictionary::parse(json!(["오징어게임", "Sonnet"])).unwrap();
    let engines = Corrector::auto_all(dict, &[]).unwrap();
    assert_eq!(
        Corrector::correct_all(&engines, "오징어 게임 and sonic", false)
            .unwrap()
            .text,
        "오징어게임 and Sonnet"
    );

    // Auto mode with Japanese terms must error clearly without ja feature.
    let ja_dict =
        phonofix::Dictionary::parse(json!({"髙島屋": {"reading": ["たかしまや"]}})).unwrap();
    let err = Corrector::auto_all(ja_dict, &[])
        .err()
        .expect("Japanese term in auto should error without ja feature");
    assert!(err.contains("ja"), "{err}");
}

#[test]
fn korean_phonology_spacing_particles_and_features() {
    let c = Corrector::new(
        Lang::Ko,
        json!({
            "오징어게임": {},
            "배달의민족": {},
            "엔씨소프트": {},
            "이정재": {},
            "카카오뱅크": {"aliases": ["카뱅"], "keywords": ["은행"]},
            "서울역": {"convert": ["서울기차역"], "exclude_when": ["폐역"]}
        }),
    )
    .unwrap();
    // Spaces inside terms, English letters, digits, particles preserved.
    assert_eq!(
        c.correct("어제 오징어 게임을 봤어요.").unwrap(),
        "어제 오징어게임을 봤어요."
    );
    assert_eq!(
        c.correct("배달의 민족에서 시켰어요.").unwrap(),
        "배달의민족에서 시켰어요."
    );
    assert_eq!(
        c.correct("NC소프트부터 2정제까지").unwrap(),
        "엔씨소프트부터 이정재까지"
    );
    // Do not cross punctuation.
    assert_eq!(
        c.correct("오징어, 게임이 좋아요.").unwrap(),
        "오징어, 게임이 좋아요."
    );
    // Exact alias + keywords + convert + exclude_when.
    assert_eq!(
        c.correct_exact("은행 카뱅에서").unwrap(),
        "은행 카카오뱅크에서"
    );
    assert_eq!(c.correct_exact("카뱅에서").unwrap(), "카뱅에서");
    assert_eq!(
        c.correct_exact("서울기차역까지 가요").unwrap(),
        "서울역까지 가요"
    );
    assert_eq!(
        c.correct_exact("폐역 서울기차역까지").unwrap(),
        "폐역 서울기차역까지"
    );
    // Explicit alias as phonetic target (not just literal).
    let alias_phonetic = Corrector::new(Lang::Ko, json!({"카카오뱅크": ["카카뱅크"]})).unwrap();
    assert_eq!(
        alias_phonetic.correct("카카뱅그에서").unwrap(),
        "카카오뱅크에서"
    );
    // Reading override for Korean.
    let r = Corrector::new(Lang::Ko, json!({"BTS": {"reading": ["방탄소년단"]}})).unwrap();
    assert_eq!(
        r.correct("방탄소념단을 좋아해요").unwrap(),
        "BTS을 좋아해요"
    );
    // Protect works.
    let p = Corrector::from_dict(
        Lang::Ko,
        phonofix::Dictionary::parse(json!(["엔씨소프트"])).unwrap(),
        &["NC소프트".into()],
    )
    .unwrap();
    assert_eq!(p.correct("NC소프트").unwrap(), "NC소프트");
}

#[test]
fn auto_language_detection_and_routing() {
    use phonofix::{Config, Dictionary};
    assert_eq!(
        Dictionary::detect_lang(
            "東京",
            &Config {
                lang: Some(Lang::Ja),
                ..Default::default()
            }
        ),
        Lang::Ja
    );
    assert_eq!(
        Dictionary::detect_lang(
            "髙島屋",
            &Config {
                reading: vec!["たかしまや".into()],
                ..Default::default()
            }
        ),
        Lang::Ja
    );
    assert_eq!(
        Dictionary::detect_lang("お茶の水", &Config::default()),
        Lang::Ja
    );
    assert_eq!(
        Dictionary::detect_lang("오징어게임", &Config::default()),
        Lang::Ko
    );
    assert_eq!(
        Dictionary::detect_lang("台北車站", &Config::default()),
        Lang::Zh
    );
    assert_eq!(
        Dictionary::detect_lang("Sonnet", &Config::default()),
        Lang::En
    );
}

#[cfg(all(feature = "ja", feature = "wordlist"))]
#[test]
fn auto_four_languages_joint() {
    let dict = phonofix::Dictionary::parse(json!({
        "台北車站": ["北車"],
        "Haiku": [],
        "髙島屋": {"reading": ["たかしまや"]},
        "오징어게임": []
    }))
    .unwrap();
    let mut engines = Corrector::auto_all(dict, &[]).unwrap();
    assert_eq!(engines.len(), 4);
    for e in &mut engines {
        e.options.cross_script = true;
    }
    let out = Corrector::correct_all(
        &engines,
        "去北車、ハイク、高島屋で買う、오징어 게임을 보다",
        false,
    )
    .unwrap();
    assert_eq!(
        out.text,
        "去台北車站、Haiku、髙島屋で買う、오징어게임을 보다"
    );
}

// --- Regression tests for review items 2–12 (each fails if its fix is removed) ---

#[cfg(feature = "ja")]
#[test]
fn review_item2_ja_convert_and_alias_token_boundaries() {
    let conv = Corrector::new(Lang::Ja, json!({"東京大学": {"convert": ["東大"]}})).unwrap();
    for exact in [true, false] {
        assert_eq!(
            conv.correct_with_changes("東大", exact).unwrap().text,
            "東京大学"
        );
        assert_eq!(
            conv.correct_with_changes("東大生", exact).unwrap().text,
            "東京大学生"
        );
        assert_eq!(
            conv.correct_with_changes("東大阪市", exact).unwrap().text,
            "東大阪市"
        );
        assert_eq!(
            conv.correct_with_changes("関東大会", exact).unwrap().text,
            "関東大会"
        );
    }
    let alias = Corrector::new(Lang::Ja, json!({"東京大学": ["東大"]})).unwrap();
    assert_eq!(
        alias
            .correct_exact("東大と東大生と東大阪市と関東大会")
            .unwrap(),
        "東京大学と東京大学生と東大阪市と関東大会"
    );
}

#[cfg(feature = "ja")]
#[test]
fn review_item3_ja_mid_window_particle_cannot_be_deleted() {
    let station = Corrector::new(Lang::Ja, json!(["東京駅"])).unwrap();
    assert_eq!(
        station.correct("東京に駅がある。").unwrap(),
        "東京に駅がある。"
    );
    assert_eq!(
        station.correct("東京の駅で会う。").unwrap(),
        "東京の駅で会う。"
    );
    assert_eq!(
        station.correct("東京には駅がある。").unwrap(),
        "東京には駅がある。"
    );

    let names = Corrector::new(
        Lang::Ja,
        json!({
            "星野源": {"reading": ["ほしのげん"]},
            "庵野秀明": {"reading": ["あんのひであき"]}
        }),
    )
    .unwrap();
    assert_eq!(
        names.correct("昨日、星の源について話しました。").unwrap(),
        "昨日、星野源について話しました。"
    );
    assert_eq!(
        names
            .correct("昨日、案の日でやきについて話しました。")
            .unwrap(),
        "昨日、庵野秀明について話しました。"
    );
}

#[cfg(feature = "ja")]
#[test]
fn review_item4_ja_unicode_normalization_and_protect() {
    let c = Corrector::new(Lang::Ja, json!({"任天堂": {"reading": ["にんてんどう"]}})).unwrap();
    for input in [
        "ニンテンドウ",
        "ニンテント\u{3099}ウ",
        "ニンテント\u{3099}ー",
        "ﾆﾝﾃﾝﾄﾞｳ",
    ] {
        let r = c.correct_with_changes(input, false).unwrap();
        assert_eq!(r.text, "任天堂", "{input:?}");
        assert_eq!(r.changes.len(), 1);
        assert_eq!(r.changes[0].start, 0);
        assert_eq!(r.changes[0].end, input.len());
    }
    let dict =
        phonofix::Dictionary::parse(json!({"任天堂": {"reading": ["にんてんどう"]}})).unwrap();
    let p = Corrector::from_dict(Lang::Ja, dict, &["ニンテント\u{3099}ウ".into()]).unwrap();
    assert_eq!(p.correct("ニンテンドウ").unwrap(), "ニンテンドウ");
    assert_eq!(
        p.correct("ニンテント\u{3099}ウ").unwrap(),
        "ニンテント\u{3099}ウ"
    );
    assert_eq!(p.correct("ﾆﾝﾃﾝﾄﾞｳ").unwrap(), "ﾆﾝﾃﾝﾄﾞｳ");
}

#[cfg(feature = "ja")]
#[test]
fn review_item5_ja_span_selection_and_tail_kana_before_particle() {
    let c = Corrector::new(Lang::Ja, json!({"宮崎駿": {"reading": ["みやざきはやお"]}})).unwrap();
    assert_eq!(
        c.correct("宮崎はやおの映画を見た。").unwrap(),
        "宮崎駿の映画を見た。"
    );
    assert_eq!(
        c.correct("昨日、宮崎はやをについて話しました。").unwrap(),
        "昨日、宮崎駿について話しました。"
    );
    assert_eq!(c.correct("宮崎はやお店").unwrap(), "宮崎はやお店");

    let c = Corrector::new(
        Lang::Ja,
        json!({"藤井聡平": {"reading": ["ふじいそうへい"]}, "東京駅": []}),
    )
    .unwrap();
    assert_eq!(
        c.correct("昨日、富士井装へについて話した。").unwrap(),
        "昨日、藤井聡平について話した。"
    );
    for text in [
        "東京へは行かない。",
        "東京への道",
        "東京へ行く",
        "東京に来た。",
        "東京へ行きました",
    ] {
        assert_eq!(c.correct(text).unwrap(), text);
    }
}

#[test]
fn review_item8_ko_complex_coda_lg_and_others() {
    let c = Corrector::new(Lang::Ko, json!(["읽고", "읽기", "닭고기"])).unwrap();
    assert_eq!(c.correct("일꼬").unwrap(), "읽고");
    assert_eq!(c.correct("익꼬").unwrap(), "읽고");
    assert_eq!(c.correct("일끼").unwrap(), "읽기");
    assert_eq!(c.correct("익끼").unwrap(), "읽기");
    assert_eq!(c.correct("닥꼬기").unwrap(), "닭고기");

    let others = Corrector::new(
        Lang::Ko,
        json!(["밟다", "훑이다", "싫다", "많아", "값이", "없는"]),
    )
    .unwrap();
    assert_eq!(others.correct("밥따").unwrap(), "밟다");
    assert_eq!(others.correct("훌치다").unwrap(), "훑이다");
    assert_eq!(others.correct("실타").unwrap(), "싫다");
    assert_eq!(others.correct("마나").unwrap(), "많아");
    assert_eq!(others.correct("갑씨").unwrap(), "값이");
    assert_eq!(others.correct("엄는").unwrap(), "없는");
}

#[test]
fn review_item9_ko_literal_alias_and_convert_with_punctuation() {
    let c = Corrector::new(
        Lang::Ko,
        json!({"케이뱅크": {"aliases": ["K-Bank"], "convert": ["K.Bank"]}}),
    )
    .unwrap();
    for exact in [false, true] {
        assert_eq!(
            c.correct_with_changes("K-Bank, K.Bank. K-Bank는 K.Bank는 xK-Bank K-Banks", exact)
                .unwrap()
                .text,
            "케이뱅크, 케이뱅크. 케이뱅크는 케이뱅크는 xK-Bank K-Banks"
        );
    }
}

#[test]
fn review_item10_ko_nfd_and_compat_jamo_equivalence() {
    let c = Corrector::new(Lang::Ko, json!(["이정재"])).unwrap();
    let nfd = "\u{110B}\u{1175}\u{110C}\u{1165}\u{11BC}\u{110C}\u{1166}";
    let compat = "ㅇㅣㅈㅓㅇㅈㅔ";
    for input in ["이정제", nfd, compat] {
        let r = c.correct_with_changes(input, false).unwrap();
        assert_eq!(r.text, "이정재", "{input:?}");
        assert_eq!(r.changes.len(), 1);
        assert_eq!(r.changes[0].start, 0);
        assert_eq!(r.changes[0].end, input.len());
    }
    let dict = phonofix::Dictionary::parse(json!(["이정재"])).unwrap();
    let p = Corrector::from_dict(Lang::Ko, dict, &[nfd.into()]).unwrap();
    assert_eq!(p.correct("이정제").unwrap(), "이정제");
    assert_eq!(p.correct(compat).unwrap(), compat);
}

#[test]
fn review_item11_ko_short_spacing_acronyms_and_digits() {
    let c = Corrector::new(
        Lang::Ko,
        json!(["이정재", "엔씨", "십이", "엔씨소프트", "오징어게임"]),
    )
    .unwrap();
    assert_eq!(c.correct("이 정재").unwrap(), "이정재");
    assert_eq!(c.correct("이 정제").unwrap(), "이 정제");
    assert_eq!(c.correct("NC").unwrap(), "엔씨");
    assert_eq!(c.correct("NB").unwrap(), "NB");
    assert_eq!(c.correct("12").unwrap(), "12");
    assert_eq!(c.correct("NC소프트").unwrap(), "엔씨소프트");
    assert_eq!(c.correct("오징어 게임").unwrap(), "오징어게임");
}

#[test]
fn review_item12_nearest_keyword_for_convert_and_jako() {
    let c = Corrector::new(
        Lang::Ko,
        json!({
            "서울대": {"convert": ["SNU"], "keywords": ["서울"]},
            "신라대": {"convert": ["SNU"], "keywords": ["신라"]}
        }),
    )
    .unwrap();
    assert_eq!(
        c.correct("서울 여행을 다녀왔는데 신라 서울 SNU").unwrap(),
        "서울 여행을 다녀왔는데 신라 서울 서울대"
    );
    let ko_fuzzy = Corrector::new(
        Lang::Ko,
        json!({
            "서울대": {"aliases": ["에스엔유"], "keywords": ["서울"]},
            "신라대": {"aliases": ["에스엔유"], "keywords": ["신라"]}
        }),
    )
    .unwrap();
    assert_eq!(
        ko_fuzzy
            .correct_exact("서울 여행 신라 서울 에스엔유")
            .unwrap(),
        "서울 여행 신라 서울 서울대"
    );
}

// --- Regression tests for common-word prefix/suffix residual guards (Rules 1-5) ---

#[cfg(feature = "ja")]
#[test]
fn ja_residual_guard_prevents_common_word_dilution_and_preserves_homophones() {
    let place = Corrector::new(
        Lang::Ja,
        json!([
            "東京駅",
            "大阪駅",
            "日本銀行",
            "学校法人",
            "会社法",
            "先生方"
        ]),
    )
    .unwrap();
    // Rules 1, 2, 4, 5 + owner additions (東京へ行く): none of these may be miscorrected.
    for s in [
        "日本企業は全ての大陸にある。",
        "東京行きに乗る。",
        "大阪行きが欠航した。",
        "東京港に着いた。",
        "会社名を入力する。",
        "日本の気候は温和だ。",
        "日本の銀行は大きい。",
        "学校を一から見直す。",
        "高校法人を設立する。",
        "先生が何と言ったか。",
        "日本人観光客が多い。",
        "東京へ行く。",
    ] {
        assert_eq!(place.correct(s).unwrap(), s, "{s}");
    }

    // Exact homophone residuals must still be preserved (Rule 1).
    let homophones = Corrector::new(
        Lang::Ja,
        json!({
            "坂本龍一": {"reading": ["さかもとりゅういち"]},
            "清澄白河": {"reading": ["きよすみしらかわ"]},
            "文藝春秋": {"reading": ["ぶんげいしゅんじゅう"]},
            "井上": {"reading": ["いのうえ"]}
        }),
    )
    .unwrap();
    assert_eq!(
        homophones.correct("坂本隆一の音楽").unwrap(),
        "坂本龍一の音楽"
    );
    assert_eq!(
        homophones.correct("清澄白川で降りる").unwrap(),
        "清澄白河で降りる"
    );
    assert_eq!(
        homophones.correct("文芸春秋を読む").unwrap(),
        "文藝春秋を読む"
    );
    // Owner addition: へ before について/が/を... is treated as trailing name sound
    // without leaving a stray へ behind, while へ before は/verb stays a particle.
    assert_eq!(
        homophones.correct("昨日、いのうへについて話した").unwrap(),
        "昨日、井上について話した"
    );
    assert_eq!(
        homophones.correct("昨日、いのうへは行った").unwrap(),
        "昨日、いのうへは行った"
    );
}

#[test]
fn ko_residual_guard_prevents_particle_and_prefix_dilution() {
    let place =
        Corrector::new(Lang::Ko, json!(["일본어", "한국인", "한국은행", "서울역"])).unwrap();
    // Rules 1, 3, 5: trailing particle with shared prefix, suffix dilution, and
    // distinct 1-2 syllable residuals stay untouched.
    for s in [
        "너는 일본에 산다.",
        "일본은 여름에 덥다.",
        "도쿄는 일본의 수도다.",
        "한국은 이웃이에요.",
        "한국에 가고 싶어요.",
        "한국어 잘하시네요!",
        "한국어는 재미있어요.",
        "톰은 일본인입니다.",
        "일부러 그랬구나!",
        "전국은행에 갔다.",
        "한국은행원입니다.",
    ] {
        assert_eq!(place.correct(s).unwrap(), s, "{s}");
    }

    // Genuine phonetic mishearings with shared prefixes/suffixes still fix cleanly.
    let valid = Corrector::new(
        Lang::Ko,
        json!(["세종대왕", "이재용", "엔씨소프트", "카카오뱅크", "강남역"]),
    )
    .unwrap();
    assert_eq!(valid.correct("세종태왕").unwrap(), "세종대왕");
    assert_eq!(valid.correct("이제용").unwrap(), "이재용");
    assert_eq!(valid.correct("엔시소프트").unwrap(), "엔씨소프트");
    assert_eq!(valid.correct("카카오븐크").unwrap(), "카카오뱅크");
    assert_eq!(valid.correct("강남력").unwrap(), "강남역");
}

#[cfg(feature = "ja")]
#[test]
fn ja_names_do_not_cross_an_object_particle() {
    let c = Corrector::new(Lang::Ja, json!(["京都駅", "高校野球"])).unwrap();
    for text in ["彼のことを気にする。", "辞職することを要求した。"] {
        assert_eq!(c.correct(text).unwrap(), text);
    }
}

#[cfg(feature = "ja")]
#[test]
fn ja_names_before_titles() {
    let c = Corrector::new(Lang::Ja, json!({"宮崎駿": {"reading": ["みやざきはやお"]}})).unwrap();
    for tail in ["さん", "監督", "です", "の映画"] {
        assert_eq!(
            c.correct(&format!("宮崎はやお{tail}")).unwrap(),
            format!("宮崎駿{tail}")
        );
    }
    assert_eq!(c.correct("宮崎はやお店").unwrap(), "宮崎はやお店");
}

#[test]
fn ko_names_before_titles() {
    let c = Corrector::new(
        Lang::Ko,
        json!({"이정재": [], "케이뱅크": {"aliases": ["K-Bank"]}}),
    )
    .unwrap();
    for tail in ["씨", "님", "씨가", "감독은", "선수", "선생님"] {
        assert_eq!(
            c.correct(&format!("이정제{tail}")).unwrap(),
            format!("이정재{tail}")
        );
    }
    assert_eq!(c.correct("K-Bank님").unwrap(), "케이뱅크님");
}
