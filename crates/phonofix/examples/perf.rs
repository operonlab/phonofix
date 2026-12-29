#![forbid(unsafe_code)]
use phonofix::{Corrector, Lang};
use std::{process::ExitCode, time::Instant};

fn main() -> Result<ExitCode, String> {
    let words: Vec<_> = include_str!("../data/cmudict.dict")
        .lines()
        .filter_map(|line| line.split_whitespace().next())
        .filter(|w| w.bytes().all(|b| b.is_ascii_lowercase()) && w.len() >= 4)
        .step_by(23)
        .take(4000)
        .collect();
    let (terms, body) = words
        .split_at_checked(1000)
        .filter(|(_, b)| b.len() == 3000)
        .ok_or("too few CMU words")?;
    let input = body.join(" ");
    let phrase = terms.iter().take(20).copied().collect::<Vec<_>>().join(" ");
    let mut mixed = terms.iter().take(500).copied().collect::<Vec<_>>();
    mixed.push(&phrase);
    let long = "a".repeat(100_000);
    let mut ok = true;
    for (name, dict, text, limit, expected) in [
        ("en 1000 x 3000", terms, &input, 2., 183),
        ("en 500 + 20-word phrase x 3000", &mixed, &input, 2., 60),
        ("en 100000 letters", &["Sonnet"], &long, 0.2, 0),
    ] {
        let now = Instant::now();
        let c = Corrector::new(Lang::En, serde_json::json!(dict))?;
        let build = now.elapsed();
        let result = c.correct_with_changes(text, false)?;
        let elapsed = now.elapsed().as_secs_f64();
        println!(
            "{name}: {elapsed:.6}s including build {build:?}, {} changes, limit {limit}s",
            result.changes.len()
        );
        // Counts from the unoptimized matcher on this fixed CMU sample.
        ok &= elapsed <= limit && result.changes.len() == expected;
    }

    // Terms that share a long beginning, against text that contains that beginning.
    {
        let near: Vec<String> = terms.iter().map(|w| format!("Kubernetes {w}")).collect();
        let text = body.join(" kuber netties ");
        let now = Instant::now();
        let c = Corrector::new(Lang::En, serde_json::json!(near))?;
        let result = c.correct_with_changes(&text, false)?;
        let (elapsed, limit) = (now.elapsed().as_secs_f64(), 3.0);
        println!(
            "en 1000 shared-prefix phrases: {elapsed:.6}s, {} changes, limit {limit}s",
            result.changes.len()
        );
        ok &= elapsed <= limit;
    }

    // Korean worst-case: 1,000 same-syllable-count terms (all 4-syllable, diverse onsets)
    // against 100,000 chars made of 4-syllable eojeols <= 3s.
    {
        let syls: Vec<char> = (0..1000)
            .map(|i| char::from_u32(0xAC00 + (i as u32 * 28)).unwrap_or('가'))
            .collect();
        let mut ko_terms = serde_json::Map::new();
        for i in 0..1000 {
            let a = syls[i % 50];
            let b = syls[(i / 50) % 20 + 50];
            let c = syls[(i * 7) % 100];
            let d = syls[(i * 13 + 5) % 100];
            let term = format!("{a}{b}{c}{d}");
            ko_terms.insert(term, serde_json::json!({}));
        }
        let ko_text = "어제저녁 친구들과 커피한잔 마시면서 이야기를 나눴어요 ".repeat(3500);
        assert!(ko_text.chars().count() >= 100_000);
        let now = Instant::now();
        let c = Corrector::new(Lang::Ko, serde_json::Value::Object(ko_terms))?;
        let build = now.elapsed();
        let result = c.correct_with_changes(&ko_text, false)?;
        let elapsed = now.elapsed().as_secs_f64();
        let limit = 3.0;
        println!(
            "ko 1000 same-len x 100k chars: {elapsed:.6}s including build {build:?}, {} changes, limit {limit}s",
            result.changes.len()
        );
        ok &= elapsed <= limit;
    }

    // Japanese worst-case benchmarks (when `ja` feature is enabled):
    // 1. 1,000 same-length Japanese terms (both shared-prefix and diverse-prefix) x 100,000 chars <= 3s
    // 2. 3,000 aliases x 100,000 chars (exact + fuzzy) <= 5s
    #[cfg(feature = "ja")]
    {
        let kana: Vec<char> =
            "アカサタナハマヤラワイキシチニヒミリウクスツヌフムユルエケセテネヘメレオコソトノホモヨロ"
                .chars()
                .collect();
        let mut ja_terms = serde_json::Map::new();
        for i in 0..1000 {
            let k1 = kana[i % kana.len()];
            let k2 = kana[(i / kana.len()) % kana.len()];
            let term = format!("東京大学{i:03}");
            let reading = format!("トウキョウダイガク{k1}{k2}");
            ja_terms.insert(term, serde_json::json!({"reading": [reading]}));
        }
        let ja_text =
            "昨日は雨が降っていたので家でゆっくり本を読みながらお茶を飲みました。".repeat(3000);
        assert!(ja_text.chars().count() >= 100_000);
        let now = Instant::now();
        let c = Corrector::new(Lang::Ja, serde_json::Value::Object(ja_terms))?;
        let build = now.elapsed();
        let result = c.correct_with_changes(&ja_text, false)?;
        let elapsed = now.elapsed().as_secs_f64();
        let limit = 3.0;
        println!(
            "ja 1000 shared-prefix same-len x 100k chars: {elapsed:.6}s including build {build:?}, {} changes, limit {limit}s",
            result.changes.len()
        );
        ok &= elapsed <= limit;

        // The shared beginning itself occurs in the text, so every term is a candidate.
        let near_text = "東京大学で研究する。昨日は雨が降っていた。".repeat(2500);
        let now = Instant::now();
        let result = c.correct_with_changes(&near_text, false)?;
        let elapsed = now.elapsed().as_secs_f64();
        println!(
            "ja 1000 near-identical candidates x 50k chars: {elapsed:.6}s, {} changes, limit {limit}s",
            result.changes.len()
        );
        ok &= elapsed <= limit;

        let mut ja_diverse = serde_json::Map::new();
        for i in 0..1000 {
            let k1 = kana[i % kana.len()];
            let k2 = kana[(i * 3 + 1) % kana.len()];
            let k3 = kana[(i * 7 + 2) % kana.len()];
            let k4 = kana[(i * 11 + 3) % kana.len()];
            let k5 = kana[(i * 17 + 4) % kana.len()];
            let term = format!("固有名詞{i:03}");
            let reading = format!("{k1}{k2}{k3}{k4}{k5}");
            ja_diverse.insert(term, serde_json::json!({"reading": [reading]}));
        }
        let now = Instant::now();
        let c = Corrector::new(Lang::Ja, serde_json::Value::Object(ja_diverse))?;
        let build = now.elapsed();
        let result = c.correct_with_changes(&ja_text, false)?;
        let elapsed = now.elapsed().as_secs_f64();
        println!(
            "ja 1000 diverse same-len x 100k chars: {elapsed:.6}s including build {build:?}, {} changes, limit {limit}s",
            result.changes.len()
        );
        ok &= elapsed <= limit;

        // 3,000 aliases x 100,000 chars (fuzzy + exact) <= 5s.
        let mut ja_aliases = serde_json::Map::new();
        for i in 0..1000 {
            let k1 = kana[i % kana.len()];
            let k2 = kana[(i / kana.len()) % kana.len()];
            let k3 = kana[(i * 7 + 3) % kana.len()];
            let term = format!("企業名{i:03}");
            ja_aliases.insert(
                term,
                serde_json::json!({
                    "reading": [format!("キギョウメイ{k1}{k2}")],
                    "aliases": [
                        format!("別名{k1}{k2}{k3}"),
                        format!("略称{k2}{k1}{k3}"),
                        format!("呼称{k3}{k2}{k1}")
                    ]
                }),
            );
        }
        let now = Instant::now();
        let c = Corrector::new(Lang::Ja, serde_json::Value::Object(ja_aliases))?;
        let build = now.elapsed();
        let r_exact = c.correct_with_changes(&ja_text, true)?;
        let r_fuzzy = c.correct_with_changes(&ja_text, false)?;
        let elapsed = now.elapsed().as_secs_f64();
        let limit = 5.0;
        println!(
            "ja 3000 aliases x 100k chars (exact+fuzzy): {elapsed:.6}s including build {build:?}, exact={} fuzzy={}, limit {limit}s",
            r_exact.changes.len(),
            r_fuzzy.changes.len()
        );
        ok &= elapsed <= limit;
    }

    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
