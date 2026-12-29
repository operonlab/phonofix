use phonofix::pinyin;
use serde_json::Value;
#[test]
fn pinyin_golden() {
    let rows: Value =
        serde_json::from_str(include_str!("../../../tests/golden/pinyin.json")).unwrap();
    for (s, want) in rows.as_object().unwrap() {
        assert_eq!(&serde_json::json!(pinyin(s).unwrap()), want, "{s}");
    }
}
use phonofix::{Corrector, Lang};
fn check(lang: Lang) {
    let rows: Vec<Value> =
        serde_json::from_str(include_str!("../../../tests/golden/correct.json")).unwrap();
    let mut count = 0;
    for row in rows {
        if serde_json::from_value::<Lang>(row["engine"].clone()).unwrap() != lang {
            continue;
        }
        let c = Corrector::new(lang, row["terms"].clone()).unwrap();
        let s = row["text"].as_str().unwrap();
        assert_eq!(c.correct_exact(s).unwrap(), row["exact"], "{s}");
        assert_eq!(c.correct(s).unwrap(), row["expected"], "{s}");
        count += 1;
    }
    assert!(count > 0);
    println!("{lang:?} {count} rows");
}
#[test]
fn chinese() {
    check(Lang::Zh)
}
#[test]
fn g2p() {
    let rows: Value =
        serde_json::from_str(include_str!("../../../tests/golden/g2p_en.json")).unwrap();
    for (s, want) in rows.as_object().unwrap() {
        assert_eq!(phonofix::to_ipa(s).unwrap(), *want, "{s}");
    }
    println!("{} words", rows.as_object().unwrap().len());
}
#[test]
fn english() {
    check(Lang::En)
}
