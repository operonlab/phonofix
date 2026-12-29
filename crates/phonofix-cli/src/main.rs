#![forbid(unsafe_code)]
use clap::{Parser, ValueEnum};
use phonofix::{Corrector, Dictionary, Lang, Result};
use std::{
    collections::HashSet,
    fs,
    io::{self, BufRead, Write},
    num::NonZeroUsize,
    path::{Path, PathBuf},
    process::ExitCode,
    thread,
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
    Correct(Correct),
    /// Replace whitespace-separated Mandarin syllables with dictionary terms.
    Pinyin {
        text: Option<String>,
        #[command(flatten)]
        input: Input,
    },
}
#[derive(clap::Args)]
struct Correct {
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
    /// Protect common Chinese and lowercase English words from phonetic edits.
    #[arg(long)]
    word_guard: bool,
    /// Limit workers across files and within each file.
    #[arg(long, default_value_t = default_jobs())]
    jobs: NonZeroUsize,
    /// Flush each stdin line immediately. Keywords apply only to that line.
    #[arg(long, conflicts_with_all = ["out_dir", "text"])]
    stream: bool,
    /// Correct files into this directory, keeping their names (append .json for JSON).
    #[arg(long, value_name = "DIR", requires = "text")]
    out_dir: Option<PathBuf>,
    /// Replace existing batch outputs, never inputs.
    #[arg(long, requires = "out_dir")]
    force: bool,
    /// Text, or one or more input files with --out-dir.
    #[arg(value_name = "TEXT_OR_FILE")]
    text: Vec<PathBuf>,
    #[command(flatten)]
    input: Input,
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
    match Cli::parse() {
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
            stdout.flush().map_err(|e| e.to_string())
        }
        Cli::Correct(args) => correct(args),
        Cli::Pinyin { input, text } => {
            let (dict, json) = dictionary(input)?;
            let result = Corrector::from_dict(Lang::Zh, dict.split_languages().1, &[])?
                .correct_pinyin(&read_text(text)?)?;
            print_result(json, &result.text, &result)
        }
    }
}

fn dictionary(Input { terms, term, json }: Input) -> Result<(Dictionary, bool)> {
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
    Ok((dict, json))
}

fn read_text(text: Option<String>) -> Result<String> {
    match text {
        Some(text) => Ok(text),
        None => io::read_to_string(io::stdin()).map_err(|e| format!("stdin: {e}")),
    }
}

fn correct(args: Correct) -> Result<()> {
    let Correct {
        lang,
        protect,
        exact,
        cross_script,
        word_guard,
        jobs,
        stream,
        out_dir,
        force,
        text,
        input,
    } = args;
    let jobs = jobs.get();
    let (dict, json) = dictionary(input)?;
    let options = phonofix::Options {
        cross_script,
        word_guard,
    };
    let mut engines = match lang {
        Language::En => vec![Corrector::from_dict(Lang::En, dict, &protect)?],
        Language::Zh => vec![Corrector::from_dict(Lang::Zh, dict, &protect)?],
        Language::Ja => vec![Corrector::from_dict(Lang::Ja, dict, &protect)?],
        Language::Ko => vec![Corrector::from_dict(Lang::Ko, dict, &protect)?],
        Language::Auto => Corrector::auto_all_with_jobs(dict, &protect, jobs)?,
    };
    for engine in &mut engines {
        engine.options = options;
    }
    let correct = |text: &str, n| Corrector::correct_all_with_jobs(&engines, text, exact, n);
    if stream {
        return stream_lines(json, |s| correct(s, jobs));
    }
    if let Some(dir) = out_dir {
        return batch(&text, &dir, json, force, jobs, correct);
    }
    if text.len() > 1 {
        return Err("multiple files require --out-dir".into());
    }
    let text = text
        .into_iter()
        .next()
        .map(|s| {
            s.into_os_string()
                .into_string()
                .map_err(|_| "invalid UTF-8 text")
        })
        .transpose()?;
    let result = correct(&read_text(text)?, jobs)?;
    print_result(json, &result.text, &result)
}

fn default_jobs() -> NonZeroUsize {
    thread::available_parallelism()
        .unwrap_or(NonZeroUsize::MIN)
        .min(NonZeroUsize::new(8).unwrap())
}

fn encode(result: phonofix::Correction, json: bool) -> Result<Vec<u8>> {
    if json {
        serde_json::to_vec(&result).map_err(|e| e.to_string())
    } else {
        Ok(result.text.into_bytes())
    }
}

fn stream_lines(json: bool, correct: impl Fn(&str) -> Result<phonofix::Correction>) -> Result<()> {
    let mut stdin = io::stdin().lock();
    let mut stdout = io::stdout().lock();
    let mut line = String::new();
    for number in 1usize.. {
        line.clear();
        if stdin
            .read_line(&mut line)
            .map_err(|e| format!("stdin line {number}: {e}"))?
            == 0
        {
            break;
        }
        let body = line
            .strip_suffix("\r\n")
            .or_else(|| line.strip_suffix('\n'))
            .unwrap_or(&line);
        let output = encode(correct(body)?, json)?;
        if let Err(e) = stdout
            .write_all(&output)
            .and_then(|_| stdout.write_all(&line.as_bytes()[body.len()..]))
            .and_then(|_| stdout.flush())
        {
            if e.kind() == io::ErrorKind::BrokenPipe {
                break;
            }
            return Err(e.to_string());
        }
    }
    Ok(())
}

#[cfg(unix)]
fn identity(meta: fs::Metadata) -> (u64, u64) {
    use std::os::unix::fs::MetadataExt;
    (meta.dev(), meta.ino())
}

/// Holds finished files until they are renamed into place. Removed when the batch ends.
struct Staging(PathBuf);
impl Staging {
    fn new(dir: &Path) -> Result<Self> {
        let path = dir.join(format!(".phonofix-{}.tmp", std::process::id()));
        #[cfg_attr(not(unix), allow(unused_mut))]
        let mut builder = fs::DirBuilder::new();
        #[cfg(unix)]
        std::os::unix::fs::DirBuilderExt::mode(&mut builder, 0o700);
        builder
            .create(&path)
            .map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Self(path))
    }
}
impl Drop for Staging {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn batch(
    files: &[PathBuf],
    dir: &Path,
    json: bool,
    force: bool,
    jobs: usize,
    correct: impl Fn(&str, usize) -> Result<phonofix::Correction> + Sync,
) -> Result<()> {
    fs::create_dir_all(dir).map_err(|e| format!("{}: {e}", dir.display()))?;
    let inputs: HashSet<_> = files.iter().filter_map(|p| p.canonicalize().ok()).collect();
    #[cfg(unix)]
    let identities: HashSet<_> = files
        .iter()
        .filter_map(|p| p.metadata().ok())
        .map(identity)
        .collect();
    let staging = Staging::new(dir)?;
    let mut outputs = Vec::new();
    for file in files {
        let mut name = file
            .file_name()
            .ok_or_else(|| format!("invalid filename: {}", file.display()))?
            .to_owned();
        if json {
            name.push(".json");
        }
        // Let the file system decide which names are one file: case and accents
        // written two ways (é, e + ´) differ between systems.
        let temp = staging.0.join(&name);
        fs::File::create_new(&temp).map_err(|e| match e.kind() {
            io::ErrorKind::AlreadyExists => format!("duplicate filename: {}", file.display()),
            _ => format!("{}: {e}", temp.display()),
        })?;
        let dest = dir.join(name);
        let meta = match dest.symlink_metadata() {
            Ok(m) => Some(m),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(format!("{}: {e}", dest.display())),
        };
        if meta.is_some() {
            if !force || dest.is_dir() {
                return Err(format!("{} already exists", dest.display()));
            }
            let resolved = dest
                .canonicalize()
                .map_err(|e| format!("{}: {e}", dest.display()))?;
            let is_input = inputs.contains(&resolved);
            #[cfg(unix)]
            let is_input = is_input
                || identities.contains(&identity(
                    resolved
                        .metadata()
                        .map_err(|e| format!("{}: {e}", dest.display()))?,
                ));
            if is_input {
                return Err(format!("refusing to overwrite input {}", dest.display()));
            }
        }
        outputs.push((temp, dest));
    }
    let workers = jobs.min(files.len());
    let process = |index: usize| -> Result<()> {
        let input = fs::read_to_string(&files[index]).map_err(|e| e.to_string())?;
        let mut data = encode(correct(&input, jobs / workers)?, json)?;
        if json {
            data.push(b'\n');
        }
        let (temp, dest) = &outputs[index];
        atomic_write(temp, dest, &data, force).map_err(|e| format!("{}: {e}", dest.display()))
    };
    let worker = |start| {
        let mut failed = false;
        for i in (start..files.len()).step_by(workers) {
            if let Err(e) = process(i) {
                eprintln!("{}: {e}", files[i].display());
                failed = true;
            }
        }
        failed
    };
    let failed = thread::scope(|scope| {
        let handles: Vec<_> = (1..workers)
            .map(|i| scope.spawn(move || worker(i)))
            .collect();
        let mut failed = worker(0);
        for handle in handles {
            failed |= handle.join().unwrap();
        }
        failed
    });
    if failed {
        Err("some files failed".into())
    } else {
        Ok(())
    }
}

fn atomic_write(temp: &Path, dest: &Path, data: &[u8], force: bool) -> io::Result<()> {
    // The placeholder may have been swapped for a link since the names were checked,
    // so never write through what is there: create_new refuses anything that exists.
    fs::remove_file(temp)?;
    fs::File::create_new(temp)?.write_all(data)?;
    // Reserve the name so a concurrent creator cannot lose an existing file.
    if !force {
        fs::File::create_new(dest)?;
    }
    let renamed = fs::rename(temp, dest);
    if !force && renamed.is_err() {
        let _ = fs::remove_file(dest);
    }
    renamed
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
