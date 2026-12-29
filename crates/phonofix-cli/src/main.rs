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
        /// Select the dictionary language or detect it per term.
        #[arg(long, value_enum, default_value = "auto")]
        lang: Language,
        /// Leave this exact phrase untouched (repeatable).
        #[arg(long)]
        protect: Vec<String>,
        /// Apply literal aliases and conversions only.
        #[arg(long)]
        exact: bool,
        /// Recover English terms from Chinese or katakana pronunciations.
        #[arg(long)]
        cross_script: bool,
        /// Protect common Chinese words from phonetic edits.
        #[arg(long)]
        word_guard: bool,
        #[command(flatten)]
        input: Input,
    },
    /// Replace whitespace-separated Mandarin syllables with dictionary terms.
    Pinyin {
        #[command(flatten)]
        input: Input,
    },
}
#[derive(clap::Args)]
struct Input {
    /// Load a JSON or YAML dictionary.
    #[arg(long, required_unless_present = "term")]
    terms: Option<PathBuf>,
    /// Add a dictionary term (repeatable).
    #[arg(long)]
    term: Vec<String>,
    /// Print the corrected text and changes as JSON.
    #[arg(long)]
    json: bool,
    /// Read this text instead of standard input.
    text: Option<String>,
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
    let (
        Input {
            terms,
            term,
            json,
            text,
        },
        mode,
    ) = match Cli::parse() {
        Cli::Correct {
            lang,
            protect,
            exact,
            cross_script,
            word_guard,
            input,
        } => (
            input,
            Some((
                lang,
                protect,
                exact,
                phonofix::Options {
                    cross_script,
                    word_guard,
                },
            )),
        ),
        Cli::Pinyin { input } => (input, None),
    };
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
    let Some((lang, protect, exact, options)) = mode else {
        let result = Corrector::from_dict(Lang::Zh, dict.split_languages().1, &[])?
            .correct_pinyin(&input)?;
        return print_result(json, &result.text, &result);
    };
    let engine = |lang, dict| -> Result<Corrector> {
        let mut c = Corrector::from_dict(lang, dict, &protect)?;
        c.options = options;
        Ok(c)
    };
    let apply =
        |lang, dict, text: &str| engine(lang, dict)?.correct_in_context(text, &input, exact);
    let joint = options.cross_script || dict.0.iter().any(|(_, c)| !c.convert.is_empty());
    let result = match lang {
        Language::En => apply(Lang::En, dict, &input)?,
        Language::Zh => apply(Lang::Zh, dict, &input)?,
        Language::Auto => {
            let (en, zh) = dict.split_languages();
            if joint {
                engine(Lang::En, en)?.correct_joint(&engine(Lang::Zh, zh)?, &input, exact)?
            } else {
                let first = apply(Lang::En, en, &input)?;
                let second = apply(Lang::Zh, zh, &first.text)?;
                compose(&input, first, second)
            }
        }
    };
    print_result(json, &result.text, &result)
}
fn print_result(json: bool, text: &str, result: &impl serde::Serialize) -> Result<()> {
    let mut stdout = io::stdout().lock();
    if json {
        serde_json::to_writer(&mut stdout, &result).map_err(|e| e.to_string())?;
        writeln!(stdout)
    } else {
        stdout.write_all(text.as_bytes())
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
