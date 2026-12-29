use phonofix::{Corrector, Dictionary, Lang, pinyin};
use serde_json::json;

#[test]
fn phrases_neutral_and_non_han() {
    let (s, t) = pinyin("重庆女ABC123🙂é的略").unwrap();
    assert_eq!(s, ["chong", "qing", "nv", "ABC123🙂é", "de", "lve"]);
    assert_eq!(t, [2, 4, 3, 5, 5, 4]);
}

#[test]
fn protected_overlaps_and_context() {
    let terms=Dictionary::parse(json!({
 "新站":{"aliases":["北車","站前"],"max_variants":1,"weight":0.2,"keywords":["搭"],"exclude_when":["便當"]},
 "舊站":["北車"]
 })).unwrap();
    let c = Corrector::from_dict(Lang::Zh, terms, &["北車站".into()]).unwrap();
    assert_eq!(
        c.correct_exact("搭北車站北車站前").unwrap(),
        "搭北車站北車站前"
    );
    assert_eq!(c.correct_exact("搭北車與站前").unwrap(), "搭新站與站前");
    assert_eq!(c.correct_exact("搭北車買便當").unwrap(), "搭舊站買便當");
    assert_eq!(c.correct_exact("北車").unwrap(), "舊站");
}
#[test]
fn sticky_and_explicit_variants() {
    let c = Corrector::new(Lang::Zh, json!(["不好意思", "對不起"])).unwrap();
    assert_eq!(c.correct_exact("報思，對七").unwrap(), "不好意思，對不起");
    let c = Corrector::new(
        Lang::En,
        json!({"Foo":{"aliases":["bar","baz"],"max_variants":1}}),
    )
    .unwrap();
    assert_eq!(
        c.correct_exact("bar baz foo foobar").unwrap(),
        "Foo baz foo foobar"
    );
}
#[test]
fn arbitrary_utf8_and_long_inputs() {
    let en = Corrector::new(Lang::En, json!(["Sonnet", "AI"])).unwrap();
    let zh = Corrector::new(Lang::Zh, json!({"台北車站":["北車"],"手機":[] })).unwrap();
    let ko = Corrector::new(Lang::Ko, json!(["오징어게임", "엔씨소프트"])).unwrap();
    #[cfg(feature = "ja")]
    let ja = Corrector::new(
        Lang::Ja,
        json!({"任天堂":{"reading":["にんてんどう"]},"髙島屋":{"reading":["たかしまや"]}}),
    )
    .unwrap();
    let mut seed = 48291u32;
    let mut next = || {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        seed as usize
    };
    let pool = [
        '\0', '🎧', '\u{301}', '北', '車', 'A', 'I', '1', '\n', 'ᄀ', 'İ', ' ', '#', '\u{200d}',
        '+', '。',
    ];
    let mut inputs = vec![
        String::new(),
        "🦀é".repeat(100_000),
        "x".repeat(100_000),
        "中文".repeat(10_000),
        " a".repeat(10_000),
    ];
    for _ in 0..128 {
        let mut s = String::new();
        for _ in 0..next() % 100 {
            let n = next();
            s.push(if n % 3 == 0 {
                char::from_u32((n % 0x110000) as u32).unwrap_or('�')
            } else {
                pool[n % pool.len()]
            });
        }
        s.push_str("Sonic北車");
        inputs.push(s)
    }
    #[cfg(feature = "ja")]
    let engines = [&en, &zh, &ko, &ja];
    #[cfg(not(feature = "ja"))]
    let engines = [&en, &zh, &ko];
    for text in inputs {
        for c in engines {
            let r = c.correct_with_changes(&text, false).unwrap();
            let mut replay = text.clone();
            for ch in r.changes.iter().rev() {
                assert_eq!(&text[ch.start..ch.end], ch.original);
                replay.replace_range(ch.start..ch.end, &ch.replacement);
            }
            assert_eq!(replay, r.text);
            c.correct_exact(&text).unwrap();
        }
    }
}

#[cfg(feature = "ja")]
#[test]
fn equally_close_japanese_terms_resolve_in_dictionary_order() {
    for names in [["佐藤一郎", "佐藤市郎"], ["佐藤市郎", "佐藤一郎"]] {
        for _ in 0..12 {
            let c = Corrector::new(Lang::Ja, json!(names)).unwrap();
            assert_eq!(
                c.correct("さとういちろうさん").unwrap(),
                format!("{}さん", names[0])
            );
        }
    }
}

#[test]
fn english_preserves_unmatched_trailing_punctuation() {
    let cases = [
        (json!(["MCP"]), "看 mcp... 這些", "看 MCP... 這些", "mcp"),
        (
            json!(["Sonnet"]),
            "用 sonnet! 好",
            "用 Sonnet! 好",
            "sonnet",
        ),
        (
            json!(["Sonnet"]),
            "用 soonet. 好",
            "用 Sonnet. 好",
            "soonet",
        ),
        (
            json!(["Sonnet"]),
            "用 sonnet+ 做",
            "用 Sonnet+ 做",
            "sonnet",
        ),
        (
            json!(["Claude Code"]),
            "use cloud code... now",
            "use Claude Code... now",
            "cloud code",
        ),
        (json!(["C++"]), "use c++.", "use C++.", "c++"),
        (json!(["C++"]), "use c++", "use C++", "c++"),
        (json!(["C#"]), "use c#", "use C#", "c#"),
        (
            json!(["Node.js"]),
            "use node.js。",
            "use Node.js。",
            "node.js",
        ),
        (json!(["Go!"]), "go!", "Go!", "go!"),
        (json!(["Yahoo!"]), "yahoo!", "Yahoo!", "yahoo!"),
    ];
    for (terms, input, want, orig) in cases {
        let c = Corrector::new(Lang::En, terms).unwrap();
        let res = c.correct_with_changes(input, false).unwrap();
        assert_eq!(res.text, want, "input={input}");
        assert_eq!(res.changes.len(), 1, "input={input}");
        let ch = &res.changes[0];
        assert_eq!(ch.original, orig, "input={input}");
        assert_eq!(&input[ch.start..ch.end], orig, "input={input}");
    }

    let c = Corrector::new(Lang::En, json!(["C"])).unwrap();
    assert_eq!(c.correct("c++ and c#").unwrap(), "c++ and c#");
}

#[test]
fn english_word_guard_skips_lowercase_cmudict_single_words() {
    let dict = Dictionary::parse(json!({
        "Typeless": [],
        "Opus": [],
        "session": [],
        "Sonnet": [],
        "MCP": [],
        "same page": [],
        "Claude Code": [],
        "Codex": [],
        "AliasTarget": ["types"],
        "ConvertTarget": {"convert": ["opens"]},
    }))
    .unwrap();

    let mut plain = Corrector::from_dict(Lang::En, dict.clone(), &[]).unwrap();
    plain.options.word_guard = false;
    assert_eq!(
        plain
            .correct("types opens section sonnet mcp send page cloud code Sonic Kodak")
            .unwrap(),
        "AliasTarget ConvertTarget session Sonnet MCP same page Claude Code Sonnet Codex"
    );

    let mut guarded = Corrector::from_dict(Lang::En, dict, &[]).unwrap();
    guarded.options.word_guard = true;
    assert_eq!(
        guarded
            .correct("types opens section sonnet mcp send page cloud code Sonic Kodak")
            .unwrap(),
        "AliasTarget ConvertTarget section Sonnet MCP same page Claude Code Sonnet Codex"
    );

    let fuzzy_dict = Dictionary::parse(json!({
        "Typeless": [],
        "Opus": [],
        "session": [],
        "Sonnet": [],
        "MCP": [],
        "same page": [],
        "Claude Code": [],
        "Codex": [],
    }))
    .unwrap();
    let mut unguarded = Corrector::from_dict(Lang::En, fuzzy_dict.clone(), &[]).unwrap();
    unguarded.options.word_guard = false;
    assert_eq!(unguarded.correct("types").unwrap(), "Typeless");
    assert_eq!(unguarded.correct("opens").unwrap(), "Opus");
    assert_eq!(unguarded.correct("section").unwrap(), "session");

    let mut guarded = Corrector::from_dict(Lang::En, fuzzy_dict, &[]).unwrap();
    guarded.options.word_guard = true;
    assert_eq!(
        guarded
            .correct("types types. opens section sonnet. mcp send page cloud code Sonic Kodak")
            .unwrap(),
        "types types. opens section Sonnet. MCP same page Claude Code Sonnet Codex"
    );
}
