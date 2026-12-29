#![forbid(unsafe_code)]
use phonofix::{Corrector, Lang};
use serde::Deserialize;
use std::{collections::HashMap, env, fs};
#[derive(Deserialize)]
struct Pair {
    heard: String,
    term: String,
    text: Option<String>,
}
#[derive(Deserialize)]
struct Group {
    terms: Vec<String>,
    pairs: Vec<Pair>,
}
fn engine(terms: &[String]) -> Result<Corrector, String> {
    let mut c = Corrector::new(Lang::En, serde_json::json!(terms))?;
    c.options.cross_script = true;
    Ok(c)
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args = env::args().skip(1);
    let data: serde_json::Value = serde_json::from_str(&fs::read_to_string(
        args.next().ok_or("expected cross_script.json")?,
    )?)?;
    let mut all = vec![];
    for name in ["zh", "katakana"] {
        let group: Group = serde_json::from_value(data[name].clone())?;
        let c = engine(&group.terms)?;
        for term in &group.terms {
            if !all.contains(term) {
                all.push(term.clone())
            }
        }
        let mut counts = [0; 3];
        for pair in &group.pairs {
            let input = pair.text.as_ref().unwrap_or(&pair.heard);
            let r = c.correct_with_changes(input, false)?;
            let idx = if r.text == input.replace(&pair.heard, &pair.term) {
                0
            } else if r.text == *input {
                2
            } else {
                1
            };
            counts[idx] += 1;
            if idx != 0 || env::var_os("VERBOSE").is_some() {
                println!(
                    "{} -> {} ({}) {:?}",
                    input,
                    r.text,
                    pair.term,
                    r.changes.iter().map(|x| x.score).collect::<Vec<_>>()
                )
            }
        }
        println!(
            "{name} 換對 {}／換錯 {}／沒換 {}",
            counts[0], counts[1], counts[2]
        );
    }
    if let Some(path) = args.next() {
        let raw = fs::read_to_string(path)?;
        let messages: Vec<String> =
            serde_json::from_str(&raw).unwrap_or_else(|_| raw.lines().map(String::from).collect());
        let c = engine(&all)?;
        let mut count = 0;
        let mut freq = HashMap::new();
        for text in &messages {
            let r = c.correct_with_changes(text, false)?;
            count += usize::from(r.text != *text);
            for ch in r.changes {
                *freq.entry((ch.original, ch.replacement)).or_insert(0usize) += 1
            }
        }
        println!("改動 {count}/{}", messages.len());
        let mut pairs: Vec<_> = freq.into_iter().collect();
        pairs.sort_by_key(|(k, n)| (std::cmp::Reverse(*n), k.clone()));
        for ((a, b), n) in pairs.into_iter().take(400) {
            println!("{n} {a} → {b}")
        }
    }
    Ok(())
}
