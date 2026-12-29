#![forbid(unsafe_code)]
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{cmp::Reverse, collections::HashMap};

macro_rules! embedded {
    ($flag:ident, $name:literal) => {{
        #[cfg($flag)]
        let data: Result<&'static [u8]> = Ok(include_bytes!(concat!("../data/", $name)));
        #[cfg(not($flag))]
        let data: Result<&'static [u8]> = Err(concat!("missing data file: ", $name).into());
        data
    }};
}

mod cross;
mod en;
mod g2p;
mod gru;
mod pinyin;
mod words;
mod zh;
pub use g2p::to_ipa;
pub use pinyin::pinyin;
pub use zh::{PinyinChange, PinyinCorrection};
impl Config {
    fn allowed(&self, lower: &str) -> bool {
        (self.keywords.is_empty() || self.keywords.iter().any(|s| lower.contains(s)))
            && !self.exclude_when.iter().any(|s| lower.contains(s))
    }
}
pub type Result<T> = std::result::Result<T, String>;

fn boundaries(s: &str) -> Vec<usize> {
    s.char_indices().map(|(i, _)| i).chain([s.len()]).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Lang {
    Zh,
    En,
}

#[derive(Default, Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub convert: Vec<String>,
    pub aliases: Vec<String>,
    pub keywords: Vec<String>,
    pub exclude_when: Vec<String>,
    pub weight: f64,
    pub max_variants: Option<usize>,
}
#[derive(Default, Clone, Debug)]
pub struct Dictionary(pub Vec<(String, Config)>);
impl Dictionary {
    pub fn parse(input: Value) -> Result<Self> {
        let mut map = serde_json::Map::new();
        match input {
            Value::Object(m) => map = m,
            Value::Array(terms) => {
                for (i, t) in terms.into_iter().enumerate() {
                    let term = t
                        .as_str()
                        .ok_or_else(|| format!("term [{i}] {t}: expected string"))?;
                    map.insert(term.into(), Value::Array(vec![]));
                }
            }
            _ => return Err("expected a term list or mapping".into()),
        }
        let mut result = Vec::new();
        for (term, value) in map {
            if term.is_empty() {
                return Err("empty term name".into());
            }
            let cfg: Config = match value {
                Value::Null => Ok(Config::default()),
                Value::Array(_) => serde_json::from_value(value).map(|aliases| Config {
                    aliases,
                    ..Config::default()
                }),
                Value::Object(_) => serde_json::from_value(value),
                _ => return Err(format!("term {term:?}: expected aliases or options")),
            }
            .map_err(|e| format!("term {term:?}: {e}"))?;
            result.push((term, cfg));
        }
        Ok(Self(result))
    }
}
#[derive(Debug, Serialize, Clone)]
pub struct Change {
    /// Inclusive UTF-8 byte offset in the input.
    pub start: usize,
    /// Exclusive UTF-8 byte offset in the input.
    pub end: usize,
    pub original: String,
    pub replacement: String,
    pub alias: String,
    pub score: f64,
}
#[derive(Debug, Serialize)]
pub struct Correction {
    pub text: String,
    pub changes: Vec<Change>,
}

struct Item {
    explicit: bool,
    id: usize,
    alias: String,
    len: usize,
    sound: Sound,
}
enum Sound {
    // Literal-only aliases must not re-enter via phonetic matching.
    AsciiLiteral,
    KanaLiteral,
    Zh(zh::Sound),
    En(en::Sound),
}
#[derive(Clone, Copy, Default)]
pub struct Options {
    pub cross_script: bool,
    pub word_guard: bool,
}
pub struct Corrector {
    pub options: Options,
    // In auto mode, entries after this boundary carry only routed aliases.
    native_terms: Option<usize>,
    lang: Lang,
    dict: Dictionary,
    items: Vec<Item>,
    protected: Vec<String>,
    fold_map: Option<&'static words::Map>,
}
impl Corrector {
    /// Accepts a JSON list of terms or a mapping to aliases or configurations.
    ///
    /// ```
    /// use phonofix::{Corrector, Lang};
    /// let c = Corrector::new(Lang::Zh, serde_json::json!({"台北車站": ["北車"]}))?;
    /// assert_eq!(c.correct_exact("去北車")?, "去台北車站");
    /// # Ok::<(), String>(())
    /// ```
    pub fn new(lang: Lang, terms: Value) -> Result<Self> {
        Self::from_dict(lang, Dictionary::parse(terms)?, &[])
    }
    pub fn from_dict(lang: Lang, mut dict: Dictionary, protect: &[String]) -> Result<Self> {
        let fold_map = dict
            .0
            .iter()
            .any(|(_, cfg)| cfg.convert.iter().any(|s| !s.is_empty()))
            .then(words::table)
            .transpose()?;

        let mut items = vec![];
        let mut protected = protect.to_vec();
        for (id, (term, cfg)) in dict.0.iter_mut().enumerate() {
            if term.is_empty() || !cfg.weight.is_finite() {
                return Err(format!("invalid term {term:?}"));
            }
            cfg.max_variants = cfg.max_variants.filter(|&n| n > 0);
            cfg.convert.retain(|s| !s.is_empty());
            let mut seen = std::collections::HashSet::new();
            cfg.aliases
                .retain(|s| !s.is_empty() && s != term && seen.insert(s.clone()));
            for s in cfg.keywords.iter_mut().chain(&mut cfg.exclude_when) {
                *s = s.to_lowercase();
                if !cfg.convert.is_empty()
                    && let Some(map) = fold_map
                {
                    *s = words::fold(s, map);
                }
            }
            protected.push(term.clone());
            let explicit = cfg.aliases.len();
            // A conversion-only entry must not introduce new homophone matches.
            if !cfg.convert.is_empty() && cfg.aliases.is_empty() {
                continue;
            }
            match lang {
                Lang::Zh => zh::expand(term, cfg)?,
                Lang::En => en::expand(term, cfg)?,
            }
            if let Some(n) = cfg.max_variants {
                cfg.aliases.truncate(n)
            }
            for (index, alias) in std::iter::once(&*term)
                .chain(&cfg.aliases)
                .filter(|s| !s.is_empty())
                .enumerate()
            {
                let sound = match lang {
                    Lang::Zh => Sound::Zh(zh::Sound::new(alias)?),
                    Lang::En => Sound::En(en::Sound::new(alias)?),
                };
                items.push(Item {
                    explicit: index > 0 && index <= explicit,
                    id,
                    alias: alias.clone(),
                    len: alias.chars().count(),
                    sound,
                });
            }
        }
        items.sort_by_key(|i| {
            Reverse(match &i.sound {
                Sound::Zh(_) | Sound::AsciiLiteral | Sound::KanaLiteral => i.len,
                Sound::En(s) => s.count,
            })
        });
        Ok(Self {
            options: Options::default(),
            native_terms: None,
            lang,
            dict,
            items,
            protected,
            fold_map,
        })
    }
    /// Build both auto engines. Move explicit Han aliases after expansion so
    /// the variant cap applies once and the English headword stays English.
    pub fn auto(dict: Dictionary, protect: &[String]) -> Result<(Self, Self)> {
        let (en, zh) = dict.split_languages();
        let mut en = Self::from_dict(Lang::En, en, protect)?;
        let mut zh = Self::from_dict(Lang::Zh, zh, protect)?;
        zh.native_terms = Some(zh.dict.0.len());
        for item in &mut zh.items {
            if item.explicit && item.alias.is_ascii() {
                item.sound = Sound::AsciiLiteral;
            }
        }
        if en.fold_map.is_some() {
            en.protected
                .extend(zh.dict.0.iter().map(|(term, _)| term.clone()));
        }
        let mut ids = HashMap::new();
        let mut keep = Vec::new();
        for mut item in std::mem::take(&mut en.items) {
            if item.explicit
                && item
                    .alias
                    .contains(|c| cross::katakana(c) || ('ぁ'..='ゖ').contains(&c))
            {
                item.sound = Sound::KanaLiteral;
                keep.push(item);
                continue;
            }
            if !item.explicit || !item.alias.contains(pinyin::han) {
                keep.push(item);
                continue;
            }
            item.id = *ids.entry(item.id).or_insert_with(|| {
                let id = zh.dict.0.len();
                let entry = en.dict.0[item.id].clone();
                if !entry.1.convert.is_empty() {
                    zh.fold_map = en.fold_map;
                }
                zh.dict.0.push(entry);
                id
            });
            item.sound = Sound::Zh(zh::Sound::new(&item.alias)?);
            zh.items.push(item);
        }
        en.items = keep;
        zh.items.sort_by_key(|i| Reverse(i.len));
        Ok((en, zh))
    }
    fn native(&self) -> &[(String, Config)] {
        &self.dict.0[..self.native_terms.unwrap_or(self.dict.0.len())]
    }
    pub fn correct(&self, text: &str) -> Result<String> {
        Ok(self.correct_with_changes(text, false)?.text)
    }
    pub fn correct_exact(&self, text: &str) -> Result<String> {
        Ok(self.correct_with_changes(text, true)?.text)
    }
    pub fn correct_with_changes(&self, text: &str, exact: bool) -> Result<Correction> {
        self.correct_in_context(text, text, exact)
    }
    /// Scores candidates against the supplied context, using scalar positions in text.
    pub fn correct_in_context(&self, text: &str, context: &str, exact: bool) -> Result<Correction> {
        Ok(self.scan(text, context, exact)?.finish())
    }
    /// Resolve overlapping candidates from both languages on the original input.
    pub fn correct_joint(&self, other: &Self, text: &str, exact: bool) -> Result<Correction> {
        let mut a = self.scan(text, text, exact)?;
        let b = other.scan(text, text, exact)?;
        for (x, y) in a.busy.iter_mut().zip(b.busy) {
            *x |= y
        }
        a.conversions.extend(b.conversions);
        a.changes.extend(b.changes);
        Ok(a.finish())
    }
    fn scan<'a>(&'a self, text: &'a str, context: &'a str, exact: bool) -> Result<Scan<'a>> {
        let mut scan = Scan::new(self, text, context);
        if (!exact
            && ((self.lang == Lang::Zh && self.options.word_guard)
                || (self.lang == Lang::En
                    && self.options.cross_script
                    && text.contains(pinyin::han))))
            || self
                .native()
                .iter()
                .any(|(_, c)| c.convert.iter().any(|s| s.contains(pinyin::han)))
        {
            scan.tokens = words::segment(text)?;
        }
        words::convert(&mut scan)?;
        let words = if self.lang == Lang::En {
            en::words(text)
        } else {
            vec![]
        };
        let edges = en::edges(&words);
        let mut hits = vec![];
        for item in &self.items {
            if item.alias == self.dict.0[item.id].0 || !scan.allowed[item.id] {
                continue;
            }
            let ignore_case = matches!(item.sound, Sound::AsciiLiteral)
                || (self.lang == Lang::En && item.explicit && item.alias.is_ascii());
            for (start, &byte) in scan.b.iter().enumerate() {
                let matches = if ignore_case {
                    text.as_bytes()[byte..]
                        .get(..item.len)
                        .is_some_and(|s| s.eq_ignore_ascii_case(item.alias.as_bytes()))
                } else {
                    text[byte..].starts_with(&item.alias)
                };
                if matches {
                    hits.push((start + item.len, Reverse(item.len), item));
                }
            }
        }
        hits.sort_by_key(|&(end, len, _)| (end, len));
        for (end, Reverse(len), item) in hits {
            let left = &text[..scan.b[end - len]];
            let right = &text[scan.b[end]..];
            if match item.sound {
                Sound::AsciiLiteral => {
                    !left.ends_with(|c: char| c.is_ascii_alphanumeric())
                        && !right.starts_with(|c: char| c.is_ascii_alphanumeric())
                }
                Sound::KanaLiteral => {
                    (!item.alias.starts_with(cross::katakana) || !left.ends_with(cross::katakana))
                        && (!item.alias.ends_with(cross::katakana)
                            || !right.starts_with(cross::katakana))
                }
                Sound::Zh(_) => {
                    let routed = self.native_terms.is_some()
                        && (!item.alias.contains(pinyin::han)
                            || !self.dict.0[item.id].0.contains(pinyin::han));
                    let competes = || {
                        scan.conversions
                            .iter()
                            .any(|c| c.start < end && end - len < c.end)
                    };
                    (zh::valid(&item.alias) || (item.explicit && (routed || competes())))
                        && (exact
                            || item.explicit
                            || !self.options.word_guard
                            || !scan.tokens[end - len].guarded(end - len, end))
                }
                Sound::En(_) => edges.contains(&(end - len)) && edges.contains(&end),
            } {
                scan.add(item, end - len, end, 0.0)
            }
        }
        if !exact {
            match self.lang {
                Lang::Zh => zh::fuzzy(&mut scan, &self.items)?,
                Lang::En => en::fuzzy(&mut scan, &self.items, &words)?,
            }
        }
        if !exact && self.lang == Lang::En && self.options.cross_script {
            cross::find(&mut scan)?
        }
        Ok(scan)
    }
}

// Work in Unicode scalar indices until conflict resolution. Only public offsets are bytes.
struct Scan<'a> {
    engine: &'a Corrector,
    text: &'a str,
    context: &'a str,
    b: Vec<usize>,
    ctx: Vec<usize>,
    tokens: Vec<words::Token>,
    conversions: Vec<Change>,
    busy: Vec<bool>,
    folded_busy: Vec<bool>,
    allowed: Vec<bool>,
    best: HashMap<(usize, usize, usize), usize>,
    changes: Vec<Change>,
}
impl<'a> Scan<'a> {
    fn new(engine: &'a Corrector, text: &'a str, context: &'a str) -> Self {
        let lower = context.to_lowercase();
        let folded = engine.fold_map.map(|m| words::fold(&lower, m));
        let allowed = engine
            .dict
            .0
            .iter()
            .map(|(_, c)| {
                c.allowed(if c.convert.is_empty() {
                    &lower
                } else {
                    folded.as_deref().unwrap_or(&lower)
                })
            })
            .collect();
        let b = boundaries(text);
        let mut busy = vec![false; b.len() - 1];
        for term in engine.protected.iter().filter(|s| !s.is_empty()) {
            let len = term.chars().count();
            for (i, &byte) in b.iter().enumerate() {
                if text[byte..].starts_with(term) {
                    busy[i..i + len].fill(true)
                }
            }
        }
        Self {
            engine,
            text,
            context,
            b,
            ctx: boundaries(context),
            tokens: vec![],
            conversions: vec![],
            busy,
            folded_busy: vec![],
            allowed,
            best: HashMap::new(),
            changes: vec![],
        }
    }
    fn bonus(&self, c: &Config, start: usize, end: usize) -> f64 {
        if c.keywords.is_empty() {
            return 0.0;
        }
        let en = self.engine.lang == Lang::En;
        let w = if en { 50 } else { 10 };
        let left = start.saturating_sub(w).min(self.ctx.len() - 1);
        let right = (end + w).min(self.ctx.len() - 1);
        let window = &self.context[self.ctx[left]..self.ctx[right]];
        let lower;
        let window = if !c.convert.is_empty()
            && let Some(map) = self.engine.fold_map
        {
            lower = words::fold(&window.to_lowercase(), map);
            &lower
        } else if en {
            lower = window.to_lowercase();
            &lower
        } else {
            window
        };
        c.keywords
            .iter()
            .filter_map(|k| {
                let pos = left + window[..window.find(k)?].chars().count();
                Some(if pos < start {
                    (start - pos) as isize - k.chars().count() as isize
                } else {
                    pos.saturating_sub(end) as isize
                })
            })
            .min()
            .map_or(0.0, |d| 0.8 * (1.0 - d as f64 / w as f64 * 0.6))
    }
    fn add(&mut self, item: &Item, start: usize, end: usize, error: f64) {
        if !self.allowed[item.id] || self.busy[start..end].contains(&true) {
            return;
        }
        let (term, cfg) = &self.engine.dict.0[item.id];
        if !cfg.convert.is_empty()
            && self
                .folded_busy
                .get(start..end)
                .is_some_and(|span| span.contains(&true))
        {
            return;
        }
        let score = error - cfg.weight - self.bonus(cfg, start, end);
        let index = *self
            .best
            .entry((start, end, item.id))
            .or_insert(self.changes.len());
        if let Some(old) = self.changes.get_mut(index) {
            if score < old.score {
                old.score = score;
                old.alias.clone_from(&item.alias)
            }
        } else {
            self.changes.push(Change {
                start,
                end,
                score,
                alias: item.alias.clone(),
                replacement: term.clone(),
                original: self.text[self.b[start]..self.b[end]].into(),
            });
        }
    }
    fn finish(mut self) -> Correction {
        let rank = |a: &Change, b: &Change| {
            a.score
                .partial_cmp(&b.score)
                .unwrap_or(std::cmp::Ordering::Equal)
                .then((b.end - b.start).cmp(&(a.end - a.start)))
        };
        self.changes.sort_by(rank);
        if !self.conversions.is_empty() {
            self.conversions.sort_by(|a, b| {
                (b.end - b.start)
                    .cmp(&(a.end - a.start))
                    .then_with(|| rank(a, b))
            });
            // Promote only literals that outrank an overlapping conversion.
            // Keep score ordering elsewhere, including unrelated fuzzy matches.
            let mut ordered = Vec::new();
            for conversion in self.conversions {
                self.changes.retain(|c| {
                    if c.original.eq_ignore_ascii_case(&c.alias)
                        && c.start < conversion.end
                        && conversion.start < c.end
                        && c.end - c.start > conversion.end - conversion.start
                    {
                        ordered.push(c.clone());
                        false
                    } else {
                        true
                    }
                });
                ordered.push(conversion);
            }
            ordered.append(&mut self.changes);
            self.changes = ordered;
        }
        self.changes.retain_mut(|c| {
            let span = &mut self.busy[c.start..c.end];
            if span.contains(&true) {
                return false;
            }
            span.fill(true);
            c.start = self.b[c.start];
            c.end = self.b[c.end];
            true
        });
        self.changes.sort_by_key(|c| c.start);
        let mut text = String::new();
        let mut last = 0;
        for c in &self.changes {
            text.push_str(&self.text[last..c.start]);
            text.push_str(&c.replacement);
            last = c.end
        }
        text.push_str(&self.text[last..]);
        Correction {
            text,
            changes: self.changes,
        }
    }
}
fn distance(a: &str, b: &str) -> usize {
    let b: Vec<_> = b.chars().collect();
    let mut row: Vec<_> = (0..=b.len()).collect();
    for (i, x) in a.chars().enumerate() {
        let mut prev = row[0];
        row[0] = i + 1;
        for (j, &y) in b.iter().enumerate() {
            let d = (prev + usize::from(x != y)).min(1 + row[j].min(row[j + 1]));
            prev = row[j + 1];
            row[j + 1] = d;
        }
    }
    row[b.len()]
}

impl Dictionary {
    pub fn split_languages(self) -> (Self, Self) {
        let (en, zh) = self
            .0
            .into_iter()
            .partition(|(s, _)| !s.contains(pinyin::han));
        (Self(en), Self(zh))
    }
}
