#![forbid(unsafe_code)]
use clap::{Parser, ValueEnum};
use phonofix::{Change, Correction, Corrector, Dictionary, Lang, Result};
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process::ExitCode,
};

#[derive(Clone, Copy, ValueEnum)]
enum Language {
    Zh,
    En,
    Auto,
}

#[derive(Parser)]
#[command(name = "phonofix", version)]
enum Cli {
    /// Correct text from a positional argument or standard input.
    Correct {
        #[arg(long, value_enum, default_value = "auto")]
        lang: Language,
        #[arg(long, required_unless_present = "term")]
        terms: Option<PathBuf>,
        #[arg(long)]
        term: Vec<String>,
        #[arg(long)]
        protect: Vec<String>,
        #[arg(long)]
        exact: bool,
        #[arg(long)]
        json: bool,
        text: Option<String>,
    },
}
fn read_dict(path: &Path) -> Result<Dictionary> {
    let data = fs::read_to_string(path).map_err(|e| e.to_string())?;
    let value = match path.extension().and_then(|s| s.to_str()) {
        Some("json") => serde_json::from_str(&data).map_err(|e| e.to_string())?,
        Some("yaml" | "yml") => serde_norway::from_str(&data).map_err(|e| e.to_string())?,
        _ => return Err("expected .json, .yaml or .yml".into()),
    };
    Dictionary::parse(value)
}

// Merge overlapping edits in the intermediate text. A second pass may even
// replace a strict substring of an English replacement.
fn compose(original: &str, first: Correction, second: Correction) -> Correction {
    let mut spans = vec![];
    let (mut src, mut mid) = (0, 0);
    for change in first.changes {
        let start = mid + change.start - src;
        mid = start + change.replacement.len();
        src = change.end;
        spans.push((start, mid, false, change));
    }
    for change in second.changes {
        spans.push((change.start, change.end, true, change))
    }
    spans.sort_by_key(|s| s.0);
    let mut changes = vec![];
    let mut pos = 0;
    let (mut old, mut new, mut prev) = (0, 0, 0);
    while pos < spans.len() {
        let start = spans[pos].0;
        let mut end = spans[pos].1;
        let mut info = &spans[pos].3;
        let mut old_delta = 0;
        let mut new_delta = 0;
        while pos < spans.len() && spans[pos].0 < end {
            let (_, right, later, c) = &spans[pos];
            end = end.max(*right);
            let delta = c.replacement.len() as isize - c.original.len() as isize;
            if *later {
                new_delta += delta;
                info = c
            } else {
                old_delta -= delta
            }
            pos += 1;
        }
        let left = old + (start - prev);
        let at = new + (start - prev);
        old = (left + end - start).saturating_add_signed(old_delta);
        new = (at + end - start).saturating_add_signed(new_delta);
        prev = end;
        if original[left..old] != second.text[at..new] {
            changes.push(Change {
                start: left,
                end: old,
                original: original[left..old].into(),
                replacement: second.text[at..new].into(),
                alias: info.alias.clone(),
                score: info.score,
            });
        }
    }
    Correction {
        text: second.text,
        changes,
    }
}

fn run() -> Result<()> {
    let Cli::Correct {
        lang,
        terms,
        term,
        protect,
        exact,
        json,
        text,
    } = Cli::parse();
    let mut dict = if let Some(path) = terms {
        read_dict(&path).map_err(|e| format!("{}: {e}", path.display()))?
    } else {
        Dictionary::default()
    };
    for t in term {
        if t.is_empty() {
            return Err("--term: empty term".into());
        }
        if !dict.0.iter().any(|(s, _)| s == &t) {
            dict.0.push((t, Default::default()))
        }
    }
    let input = match text {
        Some(s) => s,
        None => {
            let mut s = String::new();
            io::stdin()
                .read_to_string(&mut s)
                .map_err(|e| format!("stdin: {e}"))?;
            s
        }
    };
    let apply = |lang, dict, text: &str| {
        Corrector::from_dict(lang, dict, &protect)?.correct_in_context(text, &input, exact)
    };
    let result = match lang {
        Language::En => apply(Lang::En, dict, &input)?,
        Language::Zh => apply(Lang::Zh, dict, &input)?,
        Language::Auto => {
            let (en, zh) = dict.split_languages();
            let first = apply(Lang::En, en, &input)?;
            let second = apply(Lang::Zh, zh, &first.text)?;
            compose(&input, first, second)
        }
    };
    let mut stdout = io::stdout().lock();
    if json {
        serde_json::to_writer(&mut stdout, &result).map_err(|e| e.to_string())?;
        writeln!(stdout)
    } else {
        stdout.write_all(result.text.as_bytes())
    }
    .and_then(|_| stdout.flush())
    .map_err(|e| e.to_string())
}
fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("phonofix: {e}");
            ExitCode::FAILURE
        }
    }
}
