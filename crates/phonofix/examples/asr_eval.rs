#![forbid(unsafe_code)]
use phonofix::{Corrector, Dictionary, Lang};
use serde::Deserialize;
use serde_json::Value;
use std::{collections::BTreeMap, env, fs, process::ExitCode, time::Instant};

#[derive(Deserialize)]
struct Pair {
    term: String,
    text: String,
    asr: String,
    heard_right: bool,
}

#[derive(Deserialize)]
struct LangSection {
    terms: Value,
    pairs: Vec<Pair>,
}

#[derive(Default)]
struct Stats {
    total: usize,
    heard_right: usize,
    fixed_right: usize,
    dirty: usize,
    broken: usize,
}

fn parse_lang(s: &str) -> Result<Lang, String> {
    match s {
        "zh" => Ok(Lang::Zh),
        "en" => Ok(Lang::En),
        "ja" => Ok(Lang::Ja),
        "ko" => Ok(Lang::Ko),
        _ => Err(format!("unsupported language {s:?} (expected zh|en|ja|ko)")),
    }
}

fn main() -> Result<ExitCode, Box<dyn std::error::Error>> {
    let mut positional = Vec::new();
    let mut no_reading = false;
    let mut after: Option<String> = None;
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        if arg == "--no-reading" {
            no_reading = true;
        } else if arg == "--after" {
            let Some(val) = args.next() else {
                eprintln!("--after requires a string argument");
                return Ok(ExitCode::FAILURE);
            };
            after = Some(val);
        } else if let Some(val) = arg.strip_prefix("--after=") {
            after = Some(val.to_owned());
        } else {
            positional.push(arg);
        }
    }
    if positional.len() < 2 || positional.len() > 3 {
        eprintln!("usage: asr_eval FILE.json LANG [NEGATIVES.txt] [--no-reading] [--after STR]");
        return Ok(ExitCode::FAILURE);
    }
    let data_path = &positional[0];
    let lang_str = &positional[1];
    let neg_path = positional.get(2);
    let lang = parse_lang(lang_str)?;

    let root: Value = serde_json::from_slice(&fs::read(data_path)?)?;
    let section: LangSection = serde_json::from_value(
        root.get(lang_str)
            .cloned()
            .ok_or_else(|| format!("missing section {lang_str:?} in {data_path}"))?,
    )?;

    let mut dict = Dictionary::parse(section.terms)?;
    if no_reading {
        for (_, cfg) in &mut dict.0 {
            cfg.reading.clear();
        }
    }

    let total_start = Instant::now();
    let build_start = Instant::now();
    let corrector = Corrector::from_dict(lang, dict, &[])?;
    let build_elapsed = build_start.elapsed();

    let eval_start = Instant::now();
    let mut groups: BTreeMap<String, Stats> = BTreeMap::new();
    let mut overall = Stats::default();
    let mut missed = Vec::new();
    let mut dirty_list = Vec::new();
    let mut broken_list = Vec::new();

    for pair in &section.pairs {
        let r = corrector.correct_with_changes(&pair.text, false)?;
        if env::var_os("VERBOSE").is_some() {
            println!(
                "  [{}] {} | {} => {}",
                pair.asr, pair.term, pair.text, r.text
            );
        }
        let g = groups.entry(pair.asr.clone()).or_default();
        g.total += 1;
        overall.total += 1;
        if pair.heard_right {
            g.heard_right += 1;
            overall.heard_right += 1;
            if r.text == pair.text {
                g.fixed_right += 1;
                overall.fixed_right += 1;
            } else {
                g.broken += 1;
                overall.broken += 1;
                broken_list.push((pair, r));
            }
        } else if r.changes.is_empty() {
            missed.push((pair, r));
        } else {
            // Strict clean-fix check: single replacement matching pair.term,
            // and if `--after` is set, the replaced term must be immediately
            // followed by that exact suffix in the output.
            let single_right = r.changes.len() == 1 && r.changes[0].replacement == pair.term;
            let after_ok = if let Some(ref suf) = after {
                if single_right {
                    let ch = &r.changes[0];
                    // After replacing [ch.start..ch.end], the suffix right after replacement
                    // in `r.text` equals `&pair.text[ch.end..]`.
                    pair.text[ch.end..].starts_with(suf)
                } else {
                    false
                }
            } else {
                r.text.contains(&pair.term)
            };
            if single_right && after_ok {
                g.fixed_right += 1;
                overall.fixed_right += 1;
            } else {
                g.dirty += 1;
                overall.dirty += 1;
                dirty_list.push((pair, r));
            }
        }
    }
    let eval_elapsed = eval_start.elapsed();

    println!(
        "=== asr_eval lang={lang_str} reading={} after={:?} build={build_elapsed:.3?} eval={eval_elapsed:.3?} ===",
        if no_reading { "off" } else { "on" },
        after.as_deref().unwrap_or("")
    );
    for (asr, st) in &groups {
        let pct = if st.total > 0 {
            st.fixed_right as f64 * 100.0 / st.total as f64
        } else {
            0.0
        };
        println!(
            "  [{asr}] 聽對 {}/{} | 修後對 {}/{} ({pct:.1}%) | 沒修乾淨 {} | 弄壞 {}",
            st.heard_right, st.total, st.fixed_right, st.total, st.dirty, st.broken
        );
    }
    let all_pct = if overall.total > 0 {
        overall.fixed_right as f64 * 100.0 / overall.total as f64
    } else {
        0.0
    };
    println!(
        "  [ALL] 聽對 {}/{} | 修後對 {}/{} ({all_pct:.1}%) | 沒修乾淨 {} | 弄壞 {}",
        overall.heard_right,
        overall.total,
        overall.fixed_right,
        overall.total,
        overall.dirty,
        overall.broken
    );

    if !broken_list.is_empty() {
        println!("\n--- 弄壞清單 ({}) ---", broken_list.len());
        for (pair, r) in &broken_list {
            let ch: Vec<_> = r
                .changes
                .iter()
                .map(|c| format!("{}→{}({:.3})", c.original, c.replacement, c.score))
                .collect();
            println!(
                "  [{}] {} | {} => {} | {:?}",
                pair.asr, pair.term, pair.text, r.text, ch
            );
        }
    }

    println!("\n--- 換了但沒修乾淨清單 ({}) ---", dirty_list.len());
    for (pair, r) in &dirty_list {
        let ch: Vec<_> = r
            .changes
            .iter()
            .map(|c| format!("{}→{}({:.3})", c.original, c.replacement, c.score))
            .collect();
        println!(
            "  [{}] {} | {} => {} | {:?}",
            pair.asr, pair.term, pair.text, r.text, ch
        );
    }

    println!("\n--- 沒修到清單 ({}) ---", missed.len());
    for (pair, _r) in &missed {
        println!("  [{}] {} | {}", pair.asr, pair.term, pair.text);
    }

    if let Some(path) = neg_path {
        let raw = fs::read_to_string(path)?;
        let lines: Vec<&str> = raw.lines().filter(|l| !l.is_empty()).collect();
        let neg_start = Instant::now();
        let mut changed_lines = 0usize;
        let mut all_changes = Vec::new();
        for (idx, line) in lines.iter().enumerate() {
            let r = corrector.correct_with_changes(line, false)?;
            if r.text != *line {
                changed_lines += 1;
                for c in r.changes {
                    all_changes.push((idx + 1, *line, c));
                }
            }
        }
        let neg_elapsed = neg_start.elapsed();
        let total_with_load = build_elapsed + neg_elapsed;
        println!(
            "\n--- 日常句 ({path}) ---\n  被改 {changed_lines}/{} 句 | 總替換 {} 處 | 掃描 {neg_elapsed:.3?} | 含載入 {total_with_load:.3?}",
            lines.len(),
            all_changes.len()
        );
        for (lineno, line, c) in &all_changes {
            println!(
                "  L{lineno}: {} → {} (score={:.3}) | {line}",
                c.original, c.replacement, c.score
            );
        }
    }

    println!("\n總耗時: {:.3?}", total_start.elapsed());
    Ok(ExitCode::SUCCESS)
}
