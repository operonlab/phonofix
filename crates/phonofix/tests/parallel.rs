use phonofix::{Corrector, Dictionary, Result};
use serde_json::json;

fn compare(engines: &[Corrector], text: &str, exact: bool) -> Result<()> {
    let expected = Corrector::correct_all_with_jobs(engines, text, exact, 1)?;
    assert!(!expected.changes.is_empty());
    let bytes = serde_json::to_vec(&expected).unwrap();
    for n in [2, 3, 4, 8] {
        let actual = Corrector::correct_all_with_jobs(engines, text, exact, n)?;
        assert!(
            bytes == serde_json::to_vec(&actual).unwrap(),
            "jobs={n}, exact={exact}"
        );
    }
    Ok(())
}

#[cfg(feature = "ja")]
#[test]
fn mixed_context_and_offsets() -> Result<()> {
    let dict = Dictionary::parse(json!({
        "Sonnet":{"aliases":["Sonic"],"keywords":["key"]},
        "Wrong":{"aliases":["Sonic"],"exclude_when":["stop"],"weight":10.0},
        "台北車站":{"aliases":["北車"],"keywords":["key"]},
        "東京駅":{"lang":"ja","aliases":["東京驛"],"keywords":["key"]},
        "강남역":{"convert":["강남"],"keywords":["key"]}
    }))?;
    let engines = Corrector::auto_all_with_jobs(dict, &["keep Sonic".into()], 4)?;
    assert_eq!(engines.len(), 4);
    let lines = [
        "🙂北車\r\n",
        "key\n",
        "Sonic\n",
        "keep Sonic\r\n",
        "東京驛\n",
        "강남\n",
        "\n",
        "ﾊﾟﾋﾟ\n",
        "sonnet\n",
    ];
    let mut seed = 42u32;
    let mut text = String::new();
    for _ in 0..1250 {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        text.push_str(lines[seed as usize % lines.len()]);
    }
    text.push_str("stop\nkey\nSonic");
    for exact in [true, false] {
        compare(&engines, &text, exact)?;
    }
    compare(&engines, &format!("{} key Sonic", "🙂".repeat(5000)), true)
}

#[test]
fn cross_line_context_matches_unsplit_scan() -> Result<()> {
    for alias in ["北車", "北\n車"] {
        let dict = Dictionary::parse(
            json!({"Taipei":{"lang":"zh","aliases":[alias],"keywords":["key"]}}),
        )?;
        let c = Corrector::auto_all(dict, &[])?.remove(0);
        let text = format!("{}key\r\n{alias}\n", "🙂".repeat(2000));
        let reference = c.correct_with_changes(&text, true)?;
        assert!(reference.changes[0].score < 0.);
        let engines = [c];
        compare(&engines, &text, true)?;
        assert_eq!(
            Corrector::correct_all_with_jobs(&engines, &text, true, 8)?.changes[0]
                .score
                .to_bits(),
            reference.changes[0].score.to_bits()
        );
    }
    Ok(())
}

#[test]
fn unfiltered_reference_and_protection() -> Result<()> {
    use phonofix::Lang;
    let cases = [
        (Lang::En, json!({"Sonnet":["Sonic"]}), "Sonic"),
        (Lang::Zh, json!({"台北車站":["北車"]}), "北車"),
        (Lang::Ko, json!({"강남역":["강남"]}), "강남"),
        #[cfg(feature = "ja")]
        (Lang::Ja, json!({"東京駅":["東京驛"]}), "東京驛"),
    ];
    for (lang, dict, alias) in cases {
        let engine = Corrector::new(lang, dict)?;
        let text = format!(
            "{}{}\r\n{}{}",
            "🙂\n".repeat(1000),
            alias,
            " \n".repeat(1100),
            alias
        );
        let reference = engine.correct_with_changes(&text, false)?;
        assert!(!reference.changes.is_empty());
        let actual = Corrector::correct_all_with_jobs(&[engine], &text, false, 8)?;
        assert_eq!(
            serde_json::to_vec(&actual).unwrap(),
            serde_json::to_vec(&reference).unwrap()
        );
    }
    let engine = Corrector::from_dict(
        Lang::En,
        Dictionary::parse(json!({"Sonnet":["Sonic"]}))?,
        &["keep\nSonic".to_owned()],
    )?;
    let text = format!("{}keep\nSonic\nSonic", "🙂".repeat(2000));
    let result = Corrector::correct_all_with_jobs(&[engine], &text, true, 8)?;
    assert!(result.text.ends_with("keep\nSonic\nSonnet"));
    Ok(())
}
