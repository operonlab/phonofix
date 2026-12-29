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
        ("1000 x 3000", terms, &input, 2., 183),
        ("500 + 20-word phrase x 3000", &mixed, &input, 2., 60),
        ("100000 letters", &["Sonnet"], &long, 0.2, 0),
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
    Ok(if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
