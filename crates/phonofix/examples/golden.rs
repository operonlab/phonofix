use phonofix::{Corrector, Lang};
use serde::Deserialize;
use serde_json::Value;
use std::{env, fs, process::ExitCode, time::Instant};

#[derive(Deserialize)]
struct Row {
    engine: Lang,
    terms: Value,
    text: String,
    expected: String,
    exact: String,
    #[serde(default)]
    protected_terms: Vec<String>,
}
fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let start = Instant::now();
    let path = env::args_os().nth(1).ok_or("usage: golden FILE.json")?;
    let rows: Vec<Row> = serde_json::from_slice(&fs::read(path)?)?;
    let total = rows.len();
    let mut diff = 0;
    let mut loaded = [false; 2];
    for (i, row) in rows.into_iter().enumerate() {
        let timer = Instant::now();
        let dict = phonofix::Dictionary::parse(row.terms)?;
        let c = Corrector::from_dict(row.engine, dict, &row.protected_terms)?;
        let seen = &mut loaded[row.engine as usize];
        if !*seen {
            println!("first {:?} build: {:.3?}", row.engine, timer.elapsed());
            *seen = true
        }
        let actual = c.correct(&row.text)?;
        let exact = c.correct_exact(&row.text)?;
        if actual != row.expected || exact != row.exact {
            diff += 1;
            if diff <= 20 {
                println!(
                    "#{} {:?} input={:?} expected={:?} actual={:?} exact_expected={:?} exact_actual={:?}",
                    i + 1,
                    row.engine,
                    row.text,
                    row.expected,
                    actual,
                    row.exact,
                    exact
                )
            }
        }
    }
    println!(
        "total={total} different={diff} elapsed={:.3?}",
        start.elapsed()
    );
    Ok(if diff == 0 {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    })
}
