use super::*;
fn sticky(term: &str) -> &'static [&'static str] {
    match term {
        "歡迎光臨" => &["歡光您", "緩光您"],
        "謝謝光臨" => &["寫光您"],
        "不好意思" => &["不意思", "報思", "報意思", "鮑意思"],
        "對不起" => &["對七", "對不擠", "瑞不七"],
        "不知道" => &["不造", "不道", "幫道", "苞道"],
        "為什麼" => &["位什", "為什", "為某", "餵墨"],
        "什麼" => &["什", "甚", "神馬"],
        "就是" => &["救世", "糾是", "舊是"],
        "真的" => &["珍的", "蒸的", "貞的"],
        "這樣" => &["窄樣", "醬"],
        "那樣" => &["釀"],
        "可以" => &["凱", "可一", "科以"],
        "便宜" => &["皮宜", "頻宜"],
        "而且" => &["二且", "額且", "鵝且"],
        "然後" => &["挪", "腦後", "那後"],
        "大家好" => &["大好", "家好", "搭好"],
        "先生" => &["仙", "先嗯", "軒", "鮮生"],
        "小姐" => &["小節", "小解"],
        "根本" => &["公本", "跟本"],
        "這邊" => &["這嗯"],
        "今天的" => &["尖的"],
        "需要" => &["蕭"],
        "收您" => &["SONY"],
        _ => &[],
    }
}
const SPECIAL: &[(&str, &str)] = &[
    ("hua", "fa"),
    ("hui", "fei"),
    ("hui", "wei"),
    ("huan", "fan"),
    ("huan", "wan"),
    ("hong", "feng"),
    ("fu", "hu"),
    ("xie", "xue"),
    ("jie", "jue"),
    ("qie", "que"),
    ("nie", "nue"),
    ("lie", "lue"),
    ("lan", "ran"),
    ("yan", "ran"),
    ("lou", "rou"),
    ("e", "er"),
    ("wen", "weng"),
    ("iong", "yong"),
    ("lun", "ren"),
    ("leng", "ren"),
];
const FINALS: &[(&str, &str)] = &[
    ("in", "ing"),
    ("en", "eng"),
    ("an", "ang"),
    ("ian", "iang"),
    ("uan", "uang"),
    ("uan", "an"),
    ("ong", "eng"),
    ("ong", "on"),
    ("uo", "o"),
    ("uo", "ou"),
    ("ue", "ie"),
];
const INITIAL: &[(&str, &str, &str)] = &[
    ("zh", "z", "平翹舌"),
    ("ch", "c", "平翹舌"),
    ("sh", "s", "平翹舌"),
    ("l", "n", "n/l"),
    ("r", "l", "r/l"),
];
const FINAL: &[(&str, &str, &str)] = &[
    ("ing", "in", "前後鼻音"),
    ("en", "eng", "前後鼻音"),
    ("ang", "an", "前後鼻音"),
    ("iang", "ian", "前後鼻音"),
    ("uang", "uan", "前後鼻音"),
    ("ong", "eng", "ong/eng"),
    ("uo", "o", "uo/ou"),
    ("ou", "uo", "uo/ou"),
    ("ue", "ie", "ue/ie"),
    ("ie", "ve", "ue/ie"),
];
const SYLLABLE: &[(&str, &str, &str)] = &[
    ("hua", "fa", "f/h"),
    ("fei", "hui", "f/h"),
    ("fan", "huan", "f/h"),
    ("huang", "fang", "f/h"),
    ("fen", "hun", "f/h"),
    ("feng", "hong", "f/h"),
    ("fu", "hu", "f/h"),
];
pub fn expand(term: &str, cfg: &mut Config) -> Result<()> {
    let mut seen = std::collections::HashSet::new();
    for &s in sticky(term).iter().take(cfg.max_variants.unwrap_or(30)) {
        if seen.insert(pinyin(s)?.0.concat().to_lowercase()) && !cfg.aliases.iter().any(|a| a == s)
        {
            cfg.aliases.push(s.into())
        }
    }
    Ok(())
}
pub fn valid(s: &str) -> bool {
    s.chars()
        .all(|c| c.is_ascii_alphanumeric() || ('一'..='鿿').contains(&c))
}
pub(super) fn split(s: &str) -> (&str, &str) {
    for i in [
        "zh", "ch", "sh", "b", "p", "m", "f", "d", "t", "n", "l", "g", "k", "h", "j", "q", "x",
        "z", "c", "s", "r", "y", "w",
    ] {
        if let Some(f) = s.strip_prefix(i) {
            return (i, f);
        }
    }
    ("", s)
}
fn group(i: &str) -> &str {
    match i {
        "zh" => "z",
        "ch" => "c",
        "sh" => "s",
        "n" => "l",
        "f" => "h",
        _ => i,
    }
}
fn habit(table: &[(&str, &str, &'static str)], x: &str, y: &str) -> Option<&'static str> {
    table
        .iter()
        .find(|&&(a, b, _)| (x, y) == (a, b) || (x, y) == (b, a))
        .map(|t| t.2)
}
#[derive(Clone, Copy)]
enum Pair {
    Unknown,
    Accent(u64),
    Near,
    Far,
}

fn pair(x: &str, y: &str) -> Pair {
    if x == y {
        return Pair::Accent(0);
    }
    if habit(SYLLABLE, x, y).is_some() {
        return Pair::Accent(1);
    }
    let (a, b) = split(x);
    let (c, d) = split(y);
    let mut mask = 0;
    for (t, u, v) in [(INITIAL, a, c), (FINAL, b, d)] {
        if u != v {
            if let Some(h) = habit(t, u, v) {
                // Several rules share a label and must be charged only once.
                let bit = INITIAL.iter().chain(FINAL).position(|r| r.2 == h).unwrap();
                mask |= 2 << bit;
            } else if let Some(i) = SPECIAL.iter().position(|&p| p == (x, y)) {
                return Pair::Accent(1 << (16 + i));
            } else {
                return if distance(x, y) == 1 {
                    Pair::Near
                } else {
                    Pair::Far
                };
            }
        }
    }
    Pair::Accent(mask)
}

#[derive(Default)]
struct Pairs<'a> {
    ids: HashMap<&'a str, usize>,
    samples: HashMap<String, usize>,
    rows: Vec<Vec<Pair>>,
}
impl<'a> Pairs<'a> {
    fn index(&mut self, target: &'a Sound) -> Vec<usize> {
        target
            .syllables
            .iter()
            .map(|s| {
                let next = self.ids.len();
                *self.ids.entry(s).or_insert(next)
            })
            .collect()
    }

    fn get(&mut self, source: usize, target: usize, x: &str, y: &str) -> Pair {
        let Some(row) = self.rows.get_mut(source) else {
            return pair(x, y);
        };
        let cell = &mut row[target];
        if matches!(cell, Pair::Unknown) {
            *cell = pair(x, y);
        }
        *cell
    }

    fn prepare(&mut self, sample: &Sound, ids: &mut Vec<usize>) {
        // Unknown Han and literal runs can make the input alphabet unbounded.
        let max_rows = (512 * 1024) / self.ids.len().max(1);
        ids.clear();
        for s in &sample.syllables {
            let id = if let Some(&id) = self.samples.get(s) {
                id
            } else {
                if self.rows.len() >= max_rows {
                    ids.push(usize::MAX);
                    continue;
                }
                let id = self.rows.len();
                self.samples.insert(s.clone(), id);
                self.rows.push(vec![Pair::Unknown; self.ids.len()]);
                id
            };
            ids.push(id);
        }
    }
}
pub struct Sound {
    syllables: Vec<String>,
    tones: Vec<u8>,
    key: String,
    bucket: String,
    other: Vec<(usize, char)>,
    mixed: bool,
}
impl Sound {
    pub fn new(s: &str) -> Result<Self> {
        let (syllables, tones) = pinyin(s)?;
        Ok(Self::from_parts(s, syllables, tones))
    }
    fn from_parts(s: &str, syllables: Vec<String>, tones: Vec<u8>) -> Self {
        let key = syllables.concat().to_lowercase();
        let first = syllables.first().map(String::as_str).unwrap_or_default();
        let init = if s.is_empty() || s.starts_with(pinyin::han) {
            match first {
                "n" | "m" | "ng" => "",
                _ => split(first).0,
            }
        } else {
            first
        };
        let bucket = if init == "r" { "l" } else { group(init) }.to_string();
        let other = s
            .chars()
            .enumerate()
            .filter(|(_, c)| !('一'..='鿿').contains(c))
            .collect();
        Self {
            syllables,
            tones,
            key,
            bucket,
            other,
            mixed: s.bytes().any(|b| b.is_ascii_alphabetic()),
        }
    }
    fn mixed_error(&self, t: &Self, len: usize) -> f64 {
        let (x, y) = (self.key.as_str(), t.key.as_str());
        if x == y
            || (self.syllables.len() <= 4
                && self.syllables.len() == t.syllables.len()
                && self
                    .syllables
                    .iter()
                    .zip(&t.syllables)
                    .all(|(a, b)| a == b || SPECIAL.contains(&(a, b))))
            || (len >= 2 && y.len() < 10 && SPECIAL.contains(&(x, y)))
        {
            return 0.0;
        }
        let (a, b) = split(x);
        let (c, d) = split(y);
        if group(a) == group(c)
            && (b == d
                || FINALS.iter().any(|&(u, v)| {
                    ((b.ends_with(u) && d.ends_with(v)) || (b.ends_with(v) && d.ends_with(u)))
                        && b.strip_suffix(u).or_else(|| b.strip_suffix(v))
                            == d.strip_suffix(v).or_else(|| d.strip_suffix(u))
                }))
        {
            return 0.1;
        }
        distance(x, y) as f64 / x.chars().count().max(y.chars().count()) as f64
    }
    fn budget(&self) -> f64 {
        match self
            .syllables
            .iter()
            .filter(|s| s.chars().all(char::is_alphabetic))
            .count()
        {
            0..=2 => 0.3,
            3 => 0.65,
            k => 0.22 * k as f64,
        }
    }
    fn error(
        &self,
        t: &Self,
        len: usize,
        budget: f64,
        mut lookup: impl FnMut(usize) -> Pair,
    ) -> Option<f64> {
        if self.bucket != t.bucket {
            return None;
        }
        if t.mixed {
            let e = self.mixed_error(t, len);
            return (e <= 0.45).then_some(e);
        }
        let n = t.syllables.len();
        if self.other != t.other || self.syllables.len() != n || n == 0 {
            return None;
        }
        let mut total = 0.0;
        let mut seen = 0u64;
        for i in 0..n {
            // Positions are fixed. Each non-accent substitution alone costs at least 0.6.
            let cost = lookup(i);
            if matches!(cost, Pair::Far) && total + 1.0 > budget + 1e-9 {
                return None;
            }
            match cost {
                Pair::Accent(mask) => {
                    let mut fresh = mask & !seen;
                    while fresh != 0 {
                        total += if seen == 0 { 0.25 } else { 0.05 };
                        seen |= 1 << fresh.trailing_zeros();
                        fresh &= fresh - 1;
                    }
                }
                Pair::Near => total += 0.6,
                Pair::Far => total += 1.0,
                Pair::Unknown => unreachable!(),
            }
            total += match (self.tones[i], t.tones[i]) {
                (5, _) | (_, 5) => 0.0,
                (2, 3) | (3, 2) => 0.1,
                (a, b) if a == b => 0.0,
                _ => 0.25,
            };
            if total > budget + 1e-9 {
                return None;
            }
        }
        Some(total / n as f64)
    }
}
pub fn fuzzy(scan: &mut Scan, items: &[Item]) -> Result<()> {
    for group in items.chunk_by(|a, b| a.len == b.len) {
        let len = group[0].len;
        let mut pairs = Pairs::default();
        // Mixed targets compare concatenated readings even across different syllable counts.
        let mixed = group
            .iter()
            .any(|item| matches!(&item.sound, super::Sound::Zh(t) if t.mixed));
        let key = |t: &Sound| if mixed { 0 } else { t.syllables.len() };
        let mut buckets = HashMap::<(&str, usize), Vec<_>>::new();
        for item in group {
            if let super::Sound::Zh(t) = &item.sound {
                buckets.entry((&t.bucket, key(t))).or_default().push((
                    item,
                    t,
                    pairs.index(t),
                    t.budget(),
                ));
            }
        }
        let mut ids = Vec::new();
        for end in len..scan.b.len() {
            let start = end - len;
            if scan.busy[start..end].contains(&true) {
                continue;
            }
            let s = &scan.text[scan.b[start]..scan.b[end]];
            if !valid(s)
                || (scan.engine.options.word_guard && scan.tokens[start].guarded(start, end))
            {
                continue;
            }
            let sample = Sound::new(s)?;
            let Some(targets) = buckets.get(&(sample.bucket.as_str(), key(&sample))) else {
                continue;
            };
            pairs.prepare(&sample, &mut ids);
            for (item, target, indices, budget) in targets {
                if let Some(error) = sample.error(target, len, *budget, |i| {
                    pairs.get(
                        ids[i],
                        indices[i],
                        &sample.syllables[i],
                        &target.syllables[i],
                    )
                }) {
                    scan.add(item, start, end, error)
                }
            }
        }
    }
    Ok(())
}

pub type PinyinChange = Change;
#[derive(Serialize, Debug)]
pub struct PinyinCorrection {
    pub text: String,
    pub changes: Vec<PinyinChange>,
}
impl Corrector {
    pub fn correct_pinyin(&self, input: &str) -> Result<PinyinCorrection> {
        if self.lang != Lang::Zh {
            return Err("pinyin requires a Chinese dictionary".into());
        }
        let syllables = pinyin::parse(input)?;
        let lower = input.to_lowercase();
        let mut changes = vec![];
        for group in self.items.chunk_by(|a, b| a.len == b.len) {
            let n = group[0].len;
            for (start, window) in syllables.windows(n).enumerate() {
                if window.windows(2).any(|pair| {
                    input[pair[0].end..pair[1].start].chars().any(|c| {
                        !c.is_whitespace()
                            || matches!(c, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
                    })
                }) {
                    continue;
                }
                let Some(parts) = window
                    .iter()
                    .map(|s| s.value.clone())
                    .collect::<Option<Vec<_>>>()
                else {
                    continue;
                };
                let (sounds, tones): (Vec<_>, Vec<_>) = parts.into_iter().unzip();
                let sample = Sound::from_parts("", sounds, tones);
                for item in group {
                    let super::Sound::Zh(target) = &item.sound else {
                        continue;
                    };
                    let (term, cfg) = &self.dict.0[item.id];
                    if !term.chars().all(pinyin::han)
                        || !item.alias.chars().all(pinyin::han)
                        || !cfg.allowed(&lower)
                    {
                        continue;
                    }
                    if let Some(error) = sample.error(target, n, target.budget(), |i| {
                        pair(&sample.syllables[i], &target.syllables[i])
                    }) {
                        changes.push(PinyinChange {
                            start,
                            end: start + n,
                            original: input[window[0].start..window[n - 1].end].into(),
                            alias: item.alias.clone(),
                            replacement: term.clone(),
                            score: error - cfg.weight,
                        });
                    }
                }
            }
        }
        changes.sort_by(|a, b| {
            (b.end - b.start)
                .cmp(&(a.end - a.start))
                .then(a.score.total_cmp(&b.score))
        });
        let mut busy = vec![false; syllables.len()];
        changes.retain(|c| {
            let span = &mut busy[c.start..c.end];
            if span.contains(&true) {
                return false;
            }
            span.fill(true);
            true
        });
        changes.sort_by_key(|c| c.start);
        let mut text = String::new();
        let mut last = 0;
        for c in &mut changes {
            c.start = syllables[c.start].start;
            c.end = syllables[c.end - 1].end;
            text.push_str(&input[last..c.start]);
            text.push_str(&c.replacement);
            last = c.end;
        }
        text.push_str(&input[last..]);
        Ok(PinyinCorrection { text, changes })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_scores_match_distinct_accent_labels() {
        let cases = [
            ("zhang", "zan", &["平翹舌", "前後鼻音"][..]),
            ("shan", "san", &["平翹舌"]),
            ("lin", "ning", &["n/l", "前後鼻音"]),
            ("hua", "fa", &["f/h"]),
            ("fei", "hui", &["f/h"]),
            ("hui", "wei", &["hui>wei"]),
            ("lun", "ren", &["lun>ren"]),
            ("ma", "ma", &[]),
            ("ma", "mi", &[]),
            ("na", "gu", &[]),
        ];
        let mut seed = 374u32;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as usize
        };
        let known = cases.map(|(_, y, _)| y.to_string()).to_vec();
        let known = Sound::from_parts("", known, vec![5; cases.len()]);
        let mut pairs = Pairs::default();
        pairs.index(&known);
        let mut ids = Vec::new();
        for _ in 0..2000 {
            let n = 1 + next() % 9;
            let mut seen = std::collections::HashSet::new();
            let mut total = 0.;
            let mut x = vec!["ma".to_string()];
            let mut y = x.clone();
            for _ in 1..n {
                let (a, b, labels) = cases[next() % cases.len()];
                x.push(a.into());
                y.push(b.into());
                if labels.is_empty() && a != b {
                    total += if distance(a, b) == 1 { 0.6 } else { 1. };
                }
                for &label in labels {
                    if seen.insert(label) {
                        total += if seen.len() == 1 { 0.25 } else { 0.05 };
                    }
                }
            }
            let sample = Sound::from_parts("", x, vec![5; n]);
            let target = Sound::from_parts("", y, vec![5; n]);
            let indices: Vec<_> = target
                .syllables
                .iter()
                .map(|s| pairs.ids[s.as_str()])
                .collect();
            pairs.prepare(&sample, &mut ids);
            let got = sample.error(&target, n, target.budget(), |i| {
                pairs.get(
                    ids[i],
                    indices[i],
                    &sample.syllables[i],
                    &target.syllables[i],
                )
            });
            assert_eq!(
                got,
                (total <= target.budget() + 1e-9).then_some(total / n as f64)
            );
        }
    }
}
