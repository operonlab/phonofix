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
