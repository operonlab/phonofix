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
mod ja;
mod ko;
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
    Ja,
    Ko,
}

#[derive(Default, Clone, Debug, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub convert: Vec<String>,
    pub aliases: Vec<String>,
    pub reading: Vec<String>,
    pub lang: Option<Lang>,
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
    Ja(ja::Sound),
    Ko(ko::Sound),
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
        if lang == Lang::Ja {
            ja::ensure_available()?;
        }
        let fold_map = matches!(lang, Lang::Zh | Lang::En)
            .then(|| {
                dict.0
                    .iter()
                    .any(|(_, cfg)| cfg.convert.iter().any(|s| !s.is_empty()))
            })
            .filter(|&needed| needed)
            .map(|_| words::table())
            .transpose()?;

        let mut items = vec![];
        let mut protected = protect.to_vec();
        for (id, (term, cfg)) in dict.0.iter_mut().enumerate() {
            if term.is_empty() || !cfg.weight.is_finite() {
                return Err(format!("invalid term {term:?}"));
            }
            cfg.max_variants = cfg.max_variants.filter(|&n| n > 0);
            cfg.convert.retain(|s| !s.is_empty());
            cfg.reading.retain(|s| !s.is_empty());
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
            if !cfg.convert.is_empty() && cfg.aliases.is_empty() && cfg.reading.is_empty() {
                continue;
            }
            match lang {
                Lang::Zh => zh::expand(term, cfg)?,
                Lang::En => en::expand(term, cfg)?,
                Lang::Ja => ja::expand(term, cfg)?,
                Lang::Ko => ko::expand(term, cfg)?,
            }
            if let Some(n) = cfg.max_variants {
                cfg.aliases.truncate(n)
            }
            for (index, alias) in std::iter::once(&*term)
                .chain(&cfg.aliases)
                .filter(|s| !s.is_empty())
                .enumerate()
            {
                let readings: &[String] = if index == 0 { &cfg.reading } else { &[] };
                let sound = match lang {
                    Lang::Zh => Sound::Zh(zh::Sound::new(alias)?),
                    Lang::En => Sound::En(en::Sound::new(alias)?),
                    Lang::Ja => Sound::Ja(ja::Sound::new(alias, readings)?),
                    Lang::Ko => Sound::Ko(ko::Sound::new(alias, readings)),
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
                Sound::Zh(_)
                | Sound::Ja(_)
                | Sound::Ko(_)
                | Sound::AsciiLiteral
                | Sound::KanaLiteral => i.len,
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
    /// Build engines for all languages present in the dictionary. Only languages
    /// with at least one assigned entry are instantiated.
    pub fn auto_all(dict: Dictionary, protect: &[String]) -> Result<Vec<Self>> {
        let mut en_entries = Vec::new();
        let mut zh_entries = Vec::new();
        let mut ja_entries = Vec::new();
        let mut ko_entries = Vec::new();
        let all_terms: Vec<String> = dict.0.iter().map(|(t, _)| t.clone()).collect();
        for (term, cfg) in dict.0 {
            match Dictionary::detect_lang(&term, &cfg) {
                Lang::En => en_entries.push((term, cfg)),
                Lang::Zh => zh_entries.push((term, cfg)),
                Lang::Ja => ja_entries.push((term, cfg)),
                Lang::Ko => ko_entries.push((term, cfg)),
            }
        }
        let en_routes_han = en_entries
            .iter()
            .any(|(_, c)| c.aliases.iter().any(|a| a.contains(pinyin::han)));

        let mut engines = Vec::new();
        if !en_entries.is_empty() || !zh_entries.is_empty() {
            let need_en = !en_entries.is_empty();
            let need_zh = !zh_entries.is_empty() || en_routes_han;
            let mut en = if need_en {
                Some(Self::from_dict(Lang::En, Dictionary(en_entries), protect)?)
            } else {
                None
            };
            let mut zh = if need_zh {
                let mut z = Self::from_dict(Lang::Zh, Dictionary(zh_entries), protect)?;
                z.native_terms = Some(z.dict.0.len());
                for item in &mut z.items {
                    if item.explicit && item.alias.is_ascii() {
                        item.sound = Sound::AsciiLiteral;
                    }
                }
                Some(z)
            } else {
                None
            };
            if let Some(en_eng) = en.as_mut() {
                if en_eng.fold_map.is_some() {
                    for term in &all_terms {
                        if !en_eng.protected.contains(term) {
                            en_eng.protected.push(term.clone());
                        }
                    }
                }
                let mut ids = HashMap::new();
                let mut keep = Vec::new();
                for mut item in std::mem::take(&mut en_eng.items) {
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
                    if let Some(zh_eng) = zh.as_mut() {
                        item.id = *ids.entry(item.id).or_insert_with(|| {
                            let id = zh_eng.dict.0.len();
                            let entry = en_eng.dict.0[item.id].clone();
                            if !entry.1.convert.is_empty() {
                                zh_eng.fold_map = en_eng.fold_map;
                            }
                            zh_eng.dict.0.push(entry);
                            id
                        });
                        item.sound = Sound::Zh(zh::Sound::new(&item.alias)?);
                        zh_eng.items.push(item);
                    }
                }
                en_eng.items = keep;
            }
            if let Some(zh_eng) = zh.as_mut() {
                if zh_eng.fold_map.is_some() {
                    for term in &all_terms {
                        if !zh_eng.protected.contains(term) {
                            zh_eng.protected.push(term.clone());
                        }
                    }
                }
                zh_eng.items.sort_by_key(|i| Reverse(i.len));
            }
            if let Some(en_eng) = en {
                engines.push(en_eng);
            }
            if let Some(zh_eng) = zh {
                engines.push(zh_eng);
            }
        }
        if !ja_entries.is_empty() {
            engines.push(Self::from_dict(Lang::Ja, Dictionary(ja_entries), protect)?);
        }
        if !ko_entries.is_empty() {
            engines.push(Self::from_dict(Lang::Ko, Dictionary(ko_entries), protect)?);
        }
        Ok(engines)
    }
    /// Resolve overlapping candidates from any set of engines on the original input.
    pub fn correct_all(engines: &[Self], text: &str, exact: bool) -> Result<Correction> {
        let Some((first, rest)) = engines.split_first() else {
            return Ok(Correction {
                text: text.to_owned(),
                changes: vec![],
            });
        };
        let mut combined = first.scan(text, text, exact)?;
        for engine in rest {
            let next = engine.scan(text, text, exact)?;
            for (x, y) in combined.busy.iter_mut().zip(next.busy) {
                *x |= y;
            }
            combined.conversions.extend(next.conversions);
            combined.changes.extend(next.changes);
        }
        Ok(combined.finish())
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
        if matches!(self.lang, Lang::Zh | Lang::En)
            && ((!exact
                && ((self.lang == Lang::Zh && self.options.word_guard)
                    || (self.lang == Lang::En
                        && self.options.cross_script
                        && text.contains(pinyin::han))))
                || self
                    .native()
                    .iter()
                    .any(|(_, c)| c.convert.iter().any(|s| s.contains(pinyin::han))))
        {
            scan.tokens = words::segment(text)?;
        }
        let words = if self.lang == Lang::En {
            en::words(text)
        } else {
            vec![]
        };
        let edges = en::edges(&words);
        let ko_words = if self.lang == Lang::Ko {
            ko::eojeols(text)
        } else {
            vec![]
        };
        let ja_tokens = if self.lang == Lang::Ja {
            ja::tokenize(text, &scan.b)?
        } else {
            vec![]
        };
        match self.lang {
            Lang::Zh | Lang::En => words::convert(&mut scan)?,
            Lang::Ja => convert_ja(&mut scan),
            Lang::Ko => convert_ko(&mut scan, &ko_words),
        }
        let mut hits = vec![];
        for item in &self.items {
            if item.alias == self.dict.0[item.id].0 || !scan.allowed[item.id] {
                continue;
            }
            let ignore_case = matches!(item.sound, Sound::AsciiLiteral)
                || (matches!(self.lang, Lang::En | Lang::Ja | Lang::Ko)
                    && item.explicit
                    && item.alias.is_ascii());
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
                Sound::Ja(_) => {
                    let ascii_ok = (!item.alias.starts_with(|c: char| c.is_ascii_alphanumeric())
                        || !left.ends_with(|c: char| c.is_ascii_alphanumeric()))
                        && (!item.alias.ends_with(|c: char| c.is_ascii_alphanumeric())
                            || !right.starts_with(|c: char| c.is_ascii_alphanumeric()));
                    let kana_ok = (!item.alias.starts_with(cross::katakana)
                        || !left.ends_with(cross::katakana))
                        && (!item.alias.ends_with(cross::katakana)
                            || !right.starts_with(cross::katakana));
                    ascii_ok
                        && kana_ok
                        && (item.explicit || ja::valid_literal_span(&ja_tokens, end - len, end))
                }
                Sound::Ko(_) => ko::valid_span(text, &scan.b, &ko_words, end - len, end),
            } {
                scan.add(item, end - len, end, 0.0)
            }
        }
        if !exact {
            match self.lang {
                Lang::Zh => zh::fuzzy(&mut scan, &self.items)?,
                Lang::En => en::fuzzy(&mut scan, &self.items, &words)?,
                Lang::Ja => ja::fuzzy(&mut scan, &self.items, &ja_tokens)?,
                Lang::Ko => ko::fuzzy(&mut scan, &self.items, &ko_words)?,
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
        let w = match self.engine.lang {
            Lang::En => 50,
            Lang::Zh => 10,
            Lang::Ja => 20,
            Lang::Ko => 30,
        };
        let left = start.saturating_sub(w).min(self.ctx.len() - 1);
        let right = (end + w).min(self.ctx.len() - 1);
        let window = &self.context[self.ctx[left]..self.ctx[right]];
        let lower;
        let window = if !c.convert.is_empty()
            && let Some(map) = self.engine.fold_map
        {
            lower = words::fold(&window.to_lowercase(), map);
            &lower
        } else if matches!(self.engine.lang, Lang::En | Lang::Ja | Lang::Ko) {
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
    pub fn detect_lang(term: &str, cfg: &Config) -> Lang {
        if let Some(lang) = cfg.lang {
            return lang;
        }
        if term.chars().any(ja::is_kana) || cfg.reading.iter().any(|r| r.chars().any(ja::is_kana)) {
            return Lang::Ja;
        }
        if term.chars().any(ko::is_hangul)
            || cfg.reading.iter().any(|r| r.chars().any(ko::is_hangul))
        {
            return Lang::Ko;
        }
        if term.contains(pinyin::han) {
            return Lang::Zh;
        }
        Lang::En
    }
    pub fn split_languages(self) -> (Self, Self) {
        let (en, zh) = self
            .0
            .into_iter()
            .partition(|(s, _)| !s.contains(pinyin::han));
        (Self(en), Self(zh))
    }
}

fn lower_same_len(s: &str) -> String {
    let lower = s.to_lowercase();
    if lower.chars().count() == s.chars().count() {
        lower
    } else {
        s.to_ascii_lowercase()
    }
}

fn convert_ja(scan: &mut Scan) {
    let engine = scan.engine;
    if !engine.native().iter().any(|(_, c)| !c.convert.is_empty()) {
        return;
    }
    let lowered = lower_same_len(scan.text);
    let b = boundaries(&lowered);
    let chars: Vec<char> = lowered.chars().collect();
    for (id, (term, cfg)) in engine.native().iter().enumerate() {
        if !scan.allowed[id] {
            continue;
        }
        for source in cfg.convert.iter().filter(|s| !s.is_empty()) {
            let key = lower_same_len(source);
            let len = key.chars().count();
            for (i, &offset) in b.iter().enumerate() {
                if !lowered[offset..].starts_with(&key) {
                    continue;
                }
                let j = i + len;
                if scan.busy[i..j].contains(&true) {
                    continue;
                }
                let ascii_ok = (!chars[i].is_ascii_alphanumeric()
                    || i == 0
                    || !chars[i - 1].is_ascii_alphanumeric())
                    && (!chars[j - 1].is_ascii_alphanumeric()
                        || !chars.get(j).is_some_and(char::is_ascii_alphanumeric));
                let kana_ok =
                    (!cross::katakana(chars[i]) || i == 0 || !cross::katakana(chars[i - 1]))
                        && (!cross::katakana(chars[j - 1])
                            || !chars.get(j).is_some_and(|&c| cross::katakana(c)));
                if !ascii_ok || !kana_ok {
                    continue;
                }
                scan.conversions.push(Change {
                    start: i,
                    end: j,
                    original: scan.text[scan.b[i]..scan.b[j]].into(),
                    replacement: term.clone(),
                    alias: source.clone(),
                    score: -cfg.weight - scan.bonus(cfg, i, j),
                });
            }
        }
    }
}

fn convert_ko(scan: &mut Scan, ko_words: &[ko::Eojeol]) {
    let engine = scan.engine;
    if !engine.native().iter().any(|(_, c)| !c.convert.is_empty()) {
        return;
    }
    let lowered = lower_same_len(scan.text);
    let b = boundaries(&lowered);
    for (id, (term, cfg)) in engine.native().iter().enumerate() {
        if !scan.allowed[id] {
            continue;
        }
        for source in cfg.convert.iter().filter(|s| !s.is_empty()) {
            let key = lower_same_len(source);
            let len = key.chars().count();
            for (i, &offset) in b.iter().enumerate() {
                if !lowered[offset..].starts_with(&key) {
                    continue;
                }
                let j = i + len;
                if scan.busy[i..j].contains(&true) {
                    continue;
                }
                if !ko::valid_span(scan.text, &scan.b, ko_words, i, j) {
                    continue;
                }
                scan.conversions.push(Change {
                    start: i,
                    end: j,
                    original: scan.text[scan.b[i]..scan.b[j]].into(),
                    replacement: term.clone(),
                    alias: source.clone(),
                    score: -cfg.weight - scan.bonus(cfg, i, j),
                });
            }
        }
    }
}
