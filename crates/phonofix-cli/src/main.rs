#![forbid(unsafe_code)]
use clap::{Parser, ValueEnum};
use phonofix::{Corrector, Dictionary, Lang, Result};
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
    Ja,
    Ko,
    Auto,
}

#[derive(Parser)]
#[command(name = "phonofix", version)]
enum Cli {
    /// Print the embedded data notices and license texts.
    Licenses,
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
    let value = match path
        .extension()
        .and_then(|s| s.to_str())
        .map(str::to_ascii_lowercase)
        .as_deref()
    {
        Some("json") => serde_json::from_str(&data).map_err(|e| e.to_string())?,
        Some("yaml" | "yml") => serde_norway::from_str(&data).map_err(|e| e.to_string())?,
        _ => return Err("expected .json, .yaml or .yml".into()),
    };
    Dictionary::parse(value)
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
        Cli::Licenses => {
            let mut stdout = io::stdout().lock();
            for (name, body) in [
                ("", include_str!("../THIRD_PARTY_NOTICES.md")),
                ("Phonofix", include_str!("../LICENSE")),
                ("cmudict", include_str!("../data/cmudict.LICENSE")),
                ("g2p_en", include_str!("../data/g2p_en.LICENSE")),
                ("ipadic", include_str!("../data/ipadic.LICENSE")),
                ("jieba", include_str!("../data/jieba.LICENSE")),
                ("lindera", include_str!("../data/lindera.LICENSE")),
                ("opencc", include_str!("../data/opencc.LICENSE")),
                ("pypinyin", include_str!("../data/pypinyin.LICENSE")),
                ("rust-deps", include_str!("../data/rust-deps.LICENSE")),
            ] {
                writeln!(stdout, "{name}\n{body}").map_err(|e| e.to_string())?;
            }
            return stdout.flush().map_err(|e| e.to_string());
        }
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
    let result = match lang {
        Language::En => engine(Lang::En, dict)?.correct_with_changes(&input, exact)?,
        Language::Zh => engine(Lang::Zh, dict)?.correct_with_changes(&input, exact)?,
        Language::Ja => engine(Lang::Ja, dict)?.correct_with_changes(&input, exact)?,
        Language::Ko => engine(Lang::Ko, dict)?.correct_with_changes(&input, exact)?,
        Language::Auto => {
            let mut engines = Corrector::auto_all(dict, &protect)?;
            for c in &mut engines {
                c.options = options;
            }
            Corrector::correct_all(&engines, &input, exact)?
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
