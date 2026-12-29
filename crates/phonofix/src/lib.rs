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
mod tree;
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
struct ExactTable<V> {
    by_len: Vec<(usize, HashMap<String, Vec<V>>)>,
}

impl<V> Default for ExactTable<V> {
    fn default() -> Self {
        Self { by_len: Vec::new() }
    }
}

impl<V> ExactTable<V> {
    fn insert(&mut self, key: String, val: V) {
        let len = key.chars().count();
        if len == 0 {
            return;
        }
        if let Some((_, map)) = self.by_len.iter_mut().find(|(l, _)| *l == len) {
            map.entry(key).or_default().push(val);
        } else {
            let mut map = HashMap::new();
            map.insert(key, vec![val]);
            self.by_len.push((len, map));
        }
    }

    fn is_empty(&self) -> bool {
        self.by_len.is_empty()
    }
}

pub struct Corrector {
    pub options: Options,
    // In auto mode, entries after this boundary carry only routed aliases.
    native_terms: Option<usize>,
    lang: Lang,
    dict: Dictionary,
    items: Vec<Item>,
    protected: Vec<String>,
    protected_by_len: Vec<(usize, std::collections::HashSet<String>)>,
    fold_map: Option<&'static words::Map>,
    ja_index: Option<ja::Index>,
    ko_index: Option<ko::Index>,
    exact_aliases_cs: ExactTable<usize>,
    exact_aliases_ci: ExactTable<usize>,
    exact_converts: ExactTable<(usize, String)>,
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
        let norm_lang = |s: &str| match lang {
            Lang::Ja => ja::normalize(s),
            Lang::Ko => ko::normalize(s),
            Lang::Zh | Lang::En => s.to_owned(),
        };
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
                *s = norm_lang(s).to_lowercase();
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
        let ja_index = (lang == Lang::Ja).then(|| ja::Index::build(&items));
        let ko_index = (lang == Lang::Ko).then(|| ko::Index::build(&items));
        let mut exact_aliases_cs = ExactTable::default();
        let mut exact_aliases_ci = ExactTable::default();
        let mut exact_converts = ExactTable::default();
        if matches!(lang, Lang::Ja | Lang::Ko) {
            for (idx, item) in items.iter().enumerate() {
                if item.alias == dict.0[item.id].0 {
                    continue;
                }
                let key = norm_lang(&item.alias);
                if item.explicit && key.is_ascii() {
                    exact_aliases_ci.insert(key.to_ascii_lowercase(), idx);
                } else {
                    exact_aliases_cs.insert(key, idx);
                }
            }
            for (id, (_, cfg)) in dict.0.iter().enumerate() {
                for source in cfg.convert.iter().filter(|s| !s.is_empty()) {
                    let key = lower_same_len(&norm_lang(source));
                    exact_converts.insert(key, (id, source.clone()));
                }
            }
        }
        let protected_by_len = build_protected_by_len(&protected, lang);
        Ok(Self {
            options: Options::default(),
            native_terms: None,
            lang,
            dict,
            items,
            protected,
            protected_by_len,
            fold_map,
            ja_index,
            ko_index,
            exact_aliases_cs,
            exact_aliases_ci,
            exact_converts,
        })
    }
    /// Build engines for all languages present in the dictionary. Only languages
    /// with at least one assigned entry are instantiated.
    pub fn auto_all(dict: Dictionary, protect: &[String]) -> Result<Vec<Self>> {
        Self::auto_all_with_jobs(dict, protect, 1)
    }
    /// Prepare independent language dictionaries with at most `jobs` workers.
    pub fn auto_all_with_jobs(
        dict: Dictionary,
        protect: &[String],
        jobs: usize,
    ) -> Result<Vec<Self>> {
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

        let groups = [
            (Lang::En, en_entries),
            (Lang::Zh, zh_entries),
            (Lang::Ja, ja_entries),
            (Lang::Ko, ko_entries),
        ]
        .into_iter()
        .filter(|(lang, entries)| !entries.is_empty() || (*lang == Lang::Zh && en_routes_han))
        .map(|(lang, entries)| (lang, Dictionary(entries)))
        .collect();
        let mut engines = tree::prepare(groups, protect, jobs)?;
        let mut engines_by_lang = engines.iter_mut().peekable();
        let en = engines_by_lang.next_if(|e| e.lang == Lang::En);
        let mut zh = engines_by_lang.next_if(|e| e.lang == Lang::Zh);
        if let Some(z) = zh.as_mut() {
            z.native_terms = Some(z.dict.0.len());
            for item in &mut z.items {
                if item.explicit && item.alias.is_ascii() {
                    item.sound = Sound::AsciiLiteral;
                }
            }
        }
        if let Some(en_eng) = en {
            if en_eng.fold_map.is_some() {
                for term in &all_terms {
                    if !en_eng.protected.contains(term) {
                        en_eng.protected.push(term.clone());
                    }
                }
                en_eng.protected_by_len = build_protected_by_len(&en_eng.protected, Lang::En);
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
                zh_eng.protected_by_len = build_protected_by_len(&zh_eng.protected, Lang::Zh);
            }
            zh_eng.items.sort_by_key(|i| Reverse(i.len));
        }
        Ok(engines)
    }
    /// Resolve overlapping candidates from any set of engines on the original input.
    pub fn correct_all(engines: &[Self], text: &str, exact: bool) -> Result<Correction> {
        Self::correct_all_with_jobs(engines, text, exact, 1)
    }
    /// Correct one document with at most `jobs` workers. Zero selects one worker.
    pub fn correct_all_with_jobs(
        engines: &[Self],
        text: &str,
        exact: bool,
        jobs: usize,
    ) -> Result<Correction> {
        tree::sequence(engines, text, exact, jobs)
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
            en.protected_by_len = build_protected_by_len(&en.protected, Lang::En);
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
        let ctx = boundaries(context);
        let context = Context::new(self, context, &ctx);
        Ok(self.scan(text, &context, 0, exact)?.finish())
    }
    /// Resolve overlapping candidates from both languages on the original input.
    pub fn correct_joint(&self, other: &Self, text: &str, exact: bool) -> Result<Correction> {
        let ctx = boundaries(text);
        let left = Context::new(self, text, &ctx);
        let right = Context::new(other, text, &ctx);
        let mut a = self.scan(text, &left, 0, exact)?;
        let b = other.scan(text, &right, 0, exact)?;
        for (x, y) in a.busy.iter_mut().zip(b.busy) {
            *x |= y
        }
        a.conversions.extend(b.conversions);
        a.changes.extend(b.changes);
        Ok(a.finish())
    }
    fn scan<'a>(
        &'a self,
        text: &'a str,
        context: &'a Context<'a>,
        offset: usize,
        exact: bool,
    ) -> Result<Scan<'a>> {
        if matches!(self.lang, Lang::Ja | Lang::Ko) {
            return self.scan_ja_ko(text, context, offset, exact);
        }
        let mut scan = Scan::new_raw(self, text, context, offset);
        mark_protected(text, &scan.b, &self.protected_by_len, &mut scan.busy);
        if self.needs_tokens(text, exact) {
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
        // Auto routing can move aliases and reorder both dictionaries after construction.
        let mut aliases = ExactTable::default();
        for item in &self.items {
            if item.alias == self.dict.0[item.id].0 || !scan.allowed[item.id] {
                continue;
            }
            let ignore_case = matches!(item.sound, Sound::AsciiLiteral)
                || (self.lang == Lang::En && item.explicit && item.alias.is_ascii());
            aliases.insert(item.alias.to_ascii_lowercase(), (item, ignore_case));
        }
        if !aliases.is_empty() {
            // ASCII folding preserves byte offsets and keeps ties in the same dictionary-order list.
            let lower = text.to_ascii_lowercase();
            for (len, map) in aliases.by_len {
                for (start, bounds) in scan.b.windows(len + 1).enumerate() {
                    let span = bounds[0]..bounds[len];
                    if let Some(entries) = map.get(&lower[span.clone()]) {
                        for &(item, ignore_case) in entries {
                            if ignore_case || text[span.clone()] == item.alias {
                                hits.push((start + len, Reverse(len), item));
                            }
                        }
                    }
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
                Sound::Ja(_) | Sound::Ko(_) => false,
            } {
                scan.add(item, end - len, end, 0.0)
            }
        }
        if !exact {
            match self.lang {
                Lang::Zh => zh::fuzzy(&mut scan, &self.items)?,
                Lang::En => en::fuzzy(&mut scan, &self.items, &words)?,
                Lang::Ja | Lang::Ko => {}
            }
        }
        if !exact && self.lang == Lang::En && self.options.cross_script {
            cross::find(&mut scan)?
        }
        Ok(scan)
    }

    fn scan_ja_ko<'a>(
        &'a self,
        text: &'a str,
        context: &'a Context<'a>,
        offset: usize,
        exact: bool,
    ) -> Result<Scan<'a>> {
        let mut scan = Scan::new_raw(self, text, context, offset);
        let (norm_text, orig_byte_map) = match self.lang {
            Lang::Ja => ja::normalize_with_map(text),
            Lang::Ko => ko::normalize_with_map(text),
            _ => unreachable!(),
        };
        let norm_b = boundaries(&norm_text);
        let orig_pos = map_bytes_to_scalars(&scan.b, &orig_byte_map);

        // Mark protected terms on normalized text and mirror back to scan.busy for joint auto mode.
        let mut norm_busy = vec![false; norm_b.len().saturating_sub(1)];
        mark_protected(&norm_text, &norm_b, &self.protected_by_len, &mut norm_busy);
        for (i, &is_busy) in norm_busy.iter().enumerate() {
            if is_busy {
                let os = orig_pos[i];
                let oe = orig_pos[i + 1];
                if os < oe && oe <= scan.busy.len() {
                    scan.busy[os..oe].fill(true);
                }
            }
        }

        let ja_tokens = if self.lang == Lang::Ja {
            ja::tokenize(&norm_text, &norm_b)?
        } else {
            vec![]
        };
        let ko_words = if self.lang == Lang::Ko {
            ko::eojeols(&norm_text)
        } else {
            vec![]
        };

        // 1. Indexed conversions on normalized text.
        if !self.exact_converts.is_empty() {
            let lowered = lower_same_len(&norm_text);
            let lb = boundaries(&lowered);
            let nchars = lb.len().saturating_sub(1);
            for &(len, ref map) in &self.exact_converts.by_len {
                if len > nchars {
                    continue;
                }
                for i in 0..=nchars - len {
                    let j = i + len;
                    let slice = &lowered[lb[i]..lb[j]];
                    let Some(entries) = map.get(slice) else {
                        continue;
                    };
                    if norm_busy[i..j].contains(&true) {
                        continue;
                    }
                    let valid = match self.lang {
                        Lang::Ja => {
                            let os = orig_pos[i];
                            let oe = orig_pos[j];
                            ja::grapheme_safe(text, scan.b[os], scan.b[oe])
                                && ja::valid_exact_span(&norm_text, &norm_b, &ja_tokens, i, j)?
                        }
                        Lang::Ko => ko::valid_literal_span(&norm_text, &norm_b, i, j),
                        _ => false,
                    };
                    if !valid {
                        continue;
                    }
                    let os = orig_pos[i];
                    let oe = orig_pos[j];
                    for &(id, ref source) in entries {
                        if !scan.allowed[id] {
                            continue;
                        }
                        let (term, cfg) = &self.dict.0[id];
                        scan.conversions.push(Change {
                            start: os,
                            end: oe,
                            original: text[scan.b[os]..scan.b[oe]].into(),
                            replacement: term.clone(),
                            alias: source.clone(),
                            score: -cfg.weight - scan.bonus(cfg, os, oe),
                        });
                    }
                }
            }
        }

        // 2. Indexed literal aliases on normalized text (O(text_len * distinct_lengths)).
        let mut hits: Vec<(usize, Reverse<usize>, &Item)> = Vec::new();
        let nchars = norm_b.len().saturating_sub(1);
        for &(len, ref map) in &self.exact_aliases_cs.by_len {
            if len > nchars {
                continue;
            }
            for i in 0..=nchars - len {
                let j = i + len;
                let slice = &norm_text[norm_b[i]..norm_b[j]];
                if let Some(idxs) = map.get(slice) {
                    for &idx in idxs {
                        let item = &self.items[idx];
                        if scan.allowed[item.id] {
                            hits.push((j, Reverse(len), item));
                        }
                    }
                }
            }
        }
        if !self.exact_aliases_ci.is_empty() {
            let lowered = lower_same_len(&norm_text);
            let lb = boundaries(&lowered);
            for &(len, ref map) in &self.exact_aliases_ci.by_len {
                if len > nchars {
                    continue;
                }
                for i in 0..=nchars - len {
                    let j = i + len;
                    let slice = &lowered[lb[i]..lb[j]];
                    if let Some(idxs) = map.get(slice) {
                        for &idx in idxs {
                            let item = &self.items[idx];
                            if scan.allowed[item.id] {
                                hits.push((j, Reverse(len), item));
                            }
                        }
                    }
                }
            }
        }
        hits.sort_by_key(|&(end, len, _)| (end, len));
        for (end, Reverse(len), item) in hits {
            let start = end - len;
            if norm_busy[start..end].contains(&true) {
                continue;
            }
            let valid = match self.lang {
                Lang::Ja => {
                    let os = orig_pos[start];
                    let oe = orig_pos[end];
                    ja::grapheme_safe(text, scan.b[os], scan.b[oe])
                        && ja::valid_exact_span(&norm_text, &norm_b, &ja_tokens, start, end)?
                }
                Lang::Ko => ko::valid_literal_span(&norm_text, &norm_b, start, end),
                _ => false,
            };
            if valid {
                scan.add(item, orig_pos[start], orig_pos[end], 0.0);
            }
        }

        // 3. Indexed phonetic fuzzy matching on normalized text.
        if !exact {
            match self.lang {
                Lang::Ja => {
                    if let Some(index) = &self.ja_index {
                        ja::fuzzy(
                            &mut scan,
                            &norm_text,
                            &norm_b,
                            &self.items,
                            index,
                            &ja_tokens,
                            &norm_busy,
                            &orig_pos,
                        )?;
                    }
                }
                Lang::Ko => {
                    if let Some(index) = &self.ko_index {
                        ko::fuzzy(
                            &mut scan,
                            &norm_text,
                            &norm_b,
                            &norm_busy,
                            &orig_pos,
                            &self.items,
                            index,
                            &ko_words,
                        )?;
                    }
                }
                _ => {}
            }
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
    ctx: &'a [usize],
    offset: usize,
    tokens: Vec<words::Token>,
    conversions: Vec<Change>,
    busy: Vec<bool>,
    folded_busy: Vec<bool>,
    allowed: std::sync::Arc<[bool]>,
    best: HashMap<(usize, usize, usize), usize>,
    changes: Vec<Change>,
}
struct Context<'a> {
    text: &'a str,
    b: &'a [usize],
    allowed: std::sync::Arc<[bool]>,
}
impl<'a> Context<'a> {
    fn new(engine: &Corrector, context: &'a str, b: &'a [usize]) -> Self {
        let norm_ctx;
        let ctx_for_allowed = match engine.lang {
            Lang::Ja => {
                norm_ctx = ja::normalize(context).to_lowercase();
                norm_ctx.as_str()
            }
            Lang::Ko => {
                norm_ctx = ko::normalize(context).to_lowercase();
                norm_ctx.as_str()
            }
            Lang::Zh | Lang::En => {
                norm_ctx = context.to_lowercase();
                norm_ctx.as_str()
            }
        };
        let folded = engine.fold_map.map(|m| words::fold(ctx_for_allowed, m));
        let allowed = engine
            .dict
            .0
            .iter()
            .map(|(_, c)| {
                c.allowed(if c.convert.is_empty() {
                    ctx_for_allowed
                } else {
                    folded.as_deref().unwrap_or(ctx_for_allowed)
                })
            })
            .collect();
        Self {
            text: context,
            b,
            allowed,
        }
    }
}
impl<'a> Scan<'a> {
    fn new_raw(
        engine: &'a Corrector,
        text: &'a str,
        context: &'a Context<'a>,
        offset: usize,
    ) -> Self {
        let b = boundaries(text);
        let busy = vec![false; b.len().saturating_sub(1)];
        Self {
            engine,
            text,
            context: context.text,
            b,
            ctx: context.b,
            offset,
            tokens: vec![],
            conversions: vec![],
            busy,
            folded_busy: vec![],
            allowed: context.allowed.clone(),
            best: HashMap::new(),
            changes: vec![],
        }
    }
    fn bonus(&self, c: &Config, start: usize, end: usize) -> f64 {
        if c.keywords.is_empty() {
            return 0.0;
        }
        let (start, end) = (start + self.offset, end + self.offset);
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
        } else if self.engine.lang == Lang::Ja {
            lower = ja::normalize(window).to_lowercase();
            &lower
        } else if self.engine.lang == Lang::Ko {
            lower = ko::normalize(window).to_lowercase();
            &lower
        } else if self.engine.lang == Lang::En {
            lower = window.to_lowercase();
            &lower
        } else {
            window
        };
        // Item 12: Use nearest keyword occurrence for `convert` entries and all
        // Japanese/Korean entries; keep first-occurrence behavior for non-convert
        // Chinese/English entries to match Python.
        let use_nearest = !c.convert.is_empty() || matches!(self.engine.lang, Lang::Ja | Lang::Ko);
        let dist = if use_nearest {
            c.keywords
                .iter()
                .flat_map(|k| {
                    let k_len = k.chars().count();
                    window.match_indices(k).map(move |(byte_pos, _)| {
                        let pos = left + window[..byte_pos].chars().count();
                        if pos + k_len <= start {
                            (start - (pos + k_len)) as isize
                        } else if pos >= end {
                            (pos - end) as isize
                        } else {
                            0isize
                        }
                    })
                })
                .min()
        } else {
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
        };
        dist.map_or(0.0, |d| 0.8 * (1.0 - d as f64 / w as f64 * 0.6))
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
/// Entries of a sorted list that share a beginning.
#[cfg(feature = "ja")]
struct Branch {
    /// Index of the first later entry that does not share it.
    end: usize,
    /// Length of the longest entry that does.
    longest: usize,
}
/// One branch per element of every entry, in order. Takes each entry's length and how many
/// leading elements it shares with the entry before it.
#[cfg(feature = "ja")]
fn branches(entries: impl Iterator<Item = (usize, usize)>) -> Vec<Branch> {
    let entries: Vec<_> = entries.collect();
    let mut out: Vec<Branch> = Vec::new();
    // Where the branch currently open at each depth is stored.
    let mut open: Vec<Vec<usize>> = Vec::new();
    let close = |open: &mut Vec<Vec<usize>>, out: &mut Vec<Branch>, keep: usize, end: usize| {
        for ids in open.drain(keep.min(open.len())..) {
            let longest = ids.iter().map(|&i| out[i].longest).max().unwrap_or(0);
            for i in ids {
                out[i] = Branch { end, longest };
            }
        }
    };
    for (index, &(shared, len)) in entries.iter().enumerate() {
        close(&mut open, &mut out, shared, index);
        for depth in 0..len {
            if depth >= open.len() {
                open.push(Vec::new());
            }
            open[depth].push(out.len());
            out.push(Branch {
                end: 0,
                longest: len,
            });
        }
    }
    close(&mut open, &mut out, 0, entries.len());
    out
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

fn build_protected_by_len(
    protected: &[String],
    lang: Lang,
) -> Vec<(usize, std::collections::HashSet<String>)> {
    let mut by_len: Vec<(usize, std::collections::HashSet<String>)> = Vec::new();
    for term in protected.iter().filter(|s| !s.is_empty()) {
        let key = match lang {
            Lang::Ja => ja::normalize(term),
            Lang::Ko => ko::normalize(term),
            Lang::Zh | Lang::En => term.clone(),
        };
        let len = key.chars().count();
        if len == 0 {
            continue;
        }
        if let Some((_, set)) = by_len.iter_mut().find(|(l, _)| *l == len) {
            set.insert(key);
        } else {
            let mut set = std::collections::HashSet::new();
            set.insert(key);
            by_len.push((len, set));
        }
    }
    by_len
}

fn mark_protected(
    text: &str,
    b: &[usize],
    by_len: &[(usize, std::collections::HashSet<String>)],
    busy: &mut [bool],
) {
    let n = b.len().saturating_sub(1);
    for &(len, ref set) in by_len {
        if len > n {
            continue;
        }
        for i in 0..=n - len {
            if set.contains(&text[b[i]..b[i + len]]) {
                busy[i..i + len].fill(true);
            }
        }
    }
}

fn map_bytes_to_scalars(orig_b: &[usize], orig_byte_map: &[usize]) -> Vec<usize> {
    let mut out = Vec::with_capacity(orig_byte_map.len());
    let mut cursor = 0usize;
    for &byte in orig_byte_map {
        while cursor + 1 < orig_b.len() && orig_b[cursor] < byte {
            cursor += 1;
        }
        out.push(cursor);
    }
    out
}

fn lower_same_len(s: &str) -> String {
    let lower = s.to_lowercase();
    if lower.chars().count() == s.chars().count() {
        lower
    } else {
        s.to_ascii_lowercase()
    }
}
