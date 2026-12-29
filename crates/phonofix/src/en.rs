use super::{Config, Item, Result, Scan, g2p::camel, to_ipa};
use std::collections::{HashMap, HashSet};

pub fn expand(term: &str, cfg: &mut Config) -> Result<()> {
    let mut variants = vec![(1, term.to_lowercase())];
    let mut pair = |s: String| {
        variants.push((2, s.to_lowercase()));
        variants.push((1, s))
    };
    let separator = ['\\', '.', '_', '-'];
    if term.contains(separator) {
        let parts: Vec<_> = term.split(separator).filter(|s| !s.is_empty()).collect();
        pair(parts.join(" ").trim().into());
        pair(parts.concat());
    }
    let parts = camel(term, true);
    if parts.len() >= 2 {
        pair(parts.join(" "))
    }
    if term.chars().count() <= 6
        && term.chars().all(char::is_alphabetic)
        && term.chars().any(char::is_uppercase)
        && !term.chars().any(char::is_lowercase)
    {
        let letters: Vec<_> = term.chars().map(|c| c.to_string()).collect();
        pair(letters.join(" "));
        variants.push((2, letters.join(".") + "."));
    }
    variants.sort();
    variants.dedup();
    let mut seen = HashSet::new();
    let mut ranked = vec![];
    for (cost, s) in variants {
        if s.is_empty() || s == term {
            continue;
        }
        let ipa = to_ipa(&s)?;
        if !ipa.is_empty() && seen.insert(ipa) {
            ranked.push((cost, s.chars().count(), s))
        }
    }
    ranked.sort();
    for (_, _, s) in ranked.into_iter().take(cfg.max_variants.unwrap_or(30)) {
        if !cfg.aliases.contains(&s) {
            cfg.aliases.push(s)
        }
    }
    Ok(())
}

pub struct Word<'a> {
    raw: &'a str,
    start: usize,
    end: usize,
}
impl Word<'_> {
    fn split(&self) -> bool {
        self.raw.len() <= 5 && self.raw.bytes().all(|c| c.is_ascii_uppercase())
    }
    fn spelled(&self) -> bool {
        let s = self.raw.trim_end_matches(['+', '#', '.', '!']);
        (1..=5).contains(&s.len())
            && s.bytes().all(|b| b.is_ascii_alphabetic())
            && (s.len() == 1
                || s.bytes().all(|b| b.is_ascii_uppercase())
                || !s
                    .to_ascii_lowercase()
                    .contains(['a', 'e', 'i', 'o', 'u', 'y']))
    }
    fn dotted(&self) -> bool {
        self.raw.len() == 2
            && self.raw.ends_with('.')
            && self.raw.starts_with(|c: char| c.is_ascii_alphabetic())
    }
    fn join(&self, next: &Self, scan: &Scan) -> bool {
        let gap = &scan.text[scan.b[self.end]..scan.b[next.start]];
        if gap.is_empty() {
            return true;
        }
        if gap != ","
            && gap != "."
            && (gap.len() > 2 || !gap.chars().all(|c| " \t_'/-".contains(c)))
        {
            return false;
        }
        !self.raw.ends_with(['.', '!']) || (self.dotted() && next.dotted())
    }
    fn phones(&self) -> Result<(usize, String)> {
        if self.split() {
            let mut ipa = String::new();
            for i in 0..self.raw.len() {
                ipa.push_str(&to_ipa(&self.raw[i..i + 1])?)
            }
            Ok((self.raw.len(), ipa))
        } else {
            Ok((1, to_ipa(self.raw)?))
        }
    }
}
pub fn words(text: &str) -> Vec<Word<'_>> {
    let mut out = vec![];
    let mut start = None;
    for (i, (byte, c)) in text.char_indices().chain([(text.len(), ' ')]).enumerate() {
        if c.is_ascii_alphanumeric() {
            start.get_or_insert((i, byte));
        } else if !"+#.!".contains(c)
            && let Some((left, offset)) = start.take()
        {
            out.push(Word {
                raw: &text[offset..byte],
                start: left,
                end: i,
            })
        }
    }
    out
}
pub fn edges(words: &[Word]) -> HashSet<usize> {
    words
        .iter()
        .flat_map(|w| {
            [
                w.start,
                w.end,
                w.start + w.raw.trim_end_matches(['.', '!']).len(),
            ]
        })
        .collect()
}

const GROUPS: [&str; 14] = [
    "pb",
    "td",
    "kgɡ",
    "fv",
    "sz",
    "θð",
    "ʃʒ",
    "ʧʤtd",
    "mnŋ",
    "lrɹ",
    "wʍ",
    "iɪeɛ",
    "uʊoɔ",
    "aɑæʌɐ",
];
const VOWELS: &str = "aeiouɪɛæɑɔʌəɐʊɚɝɜᵻ";
fn bucket(c: char) -> Option<usize> {
    let key = if "pbfvwʍ".contains(c) {
        'p'
    } else if "tdkgɡɾθðszlɹr".contains(c) {
        't'
    } else {
        c
    };
    GROUPS.iter().position(|g| g.contains(key))
}
pub(super) fn cost(a: char, b: char) -> f64 {
    if a == b {
        0.0
    } else if GROUPS.iter().any(|g| g.contains(a) && g.contains(b)) {
        0.3
    } else if (VOWELS.contains(a) && VOWELS.contains(b))
        || [
            "pt", "tk", "pk", "fp", "θs", "ðl", "vw", "vb", "lo", "lʊ", "ɾt", "ɾd",
        ]
        .iter()
        .any(|p| p.contains(a) && p.contains(b))
    {
        0.5
    } else {
        1.0
    }
}
fn gap(c: char) -> f64 {
    if VOWELS.contains(c) || "jwh".contains(c) {
        0.6
    } else {
        1.0
    }
}
pub(super) fn weighted(a: &[char], b: &[char]) -> f64 {
    bounded(a, b, f64::INFINITY, &mut Vec::new())
}

// Cache the common IPA range below U+0400. Other characters use the
// original cost functions, including in cross-script comparisons.
struct Costs {
    index: [usize; 1024],
    gaps: Vec<f64>,
    substitutions: Vec<Vec<f64>>,
}
static COSTS: std::sync::LazyLock<Costs> = std::sync::LazyLock::new(|| {
    let alphabet = "abcdefghijklmnopqrstuvwxyzɪɛæɑɔʌəɐʊɚɝɜᵻɡɹɾθðʃʒʧʤŋʍ";
    let mut index = [usize::MAX; 1024];
    for (i, c) in alphabet.chars().enumerate() {
        if let Some(slot) = index.get_mut(c as usize) {
            *slot = i;
        }
    }
    Costs {
        index,
        gaps: alphabet.chars().map(gap).collect(),
        substitutions: alphabet
            .chars()
            .map(|x| alphabet.chars().map(|y| cost(x, y)).collect())
            .collect(),
    }
});
impl Costs {
    fn id(&self, c: char) -> usize {
        self.index.get(c as usize).copied().unwrap_or(usize::MAX)
    }
    fn gap(&self, c: char) -> f64 {
        self.gaps.get(self.id(c)).copied().unwrap_or_else(|| gap(c))
    }
    fn delta(&self, x: char, y: char) -> f64 {
        self.substitutions
            .get(self.id(x))
            .and_then(|r| r.get(self.id(y)))
            .copied()
            .unwrap_or_else(|| cost(x, y))
    }
}
fn bounded(a: &[char], b: &[char], limit: f64, row: &mut Vec<f64>) -> f64 {
    row.resize(b.len() + 1, 0.);
    row[0] = 0.;
    let costs = &*COSTS;
    for (j, &y) in b.iter().enumerate() {
        row[j + 1] = row[j] + costs.gap(y)
    }
    for &x in a {
        let mut prev = row[0];
        let gx = costs.gap(x);
        row[0] += gx;
        let mut least = row[0];
        for (j, &y) in b.iter().enumerate() {
            let delta = costs.delta(x, y);
            let d = (prev + delta)
                .min(row[j + 1] + gx)
                .min(row[j] + costs.gap(y));
            prev = row[j + 1];
            row[j + 1] = d;
            least = least.min(d);
        }
        if least > limit {
            return f64::INFINITY;
        }
    }
    row[b.len()]
}
#[derive(Default)]
pub struct Sound {
    pub count: usize,
    pub(super) ipa: Vec<char>,
    digits: String,
    spelling: String,
    pub(super) spelled: bool,
    group: Option<usize>,
}
impl Sound {
    pub fn new(s: &str) -> Result<Self> {
        let mut ipa = String::new();
        let mut count = 0;
        let mut spelled = true;
        for w in words(s) {
            let (n, p) = w.phones()?;
            if p.is_empty() {
                return Ok(Self::default());
            }
            ipa.push_str(&p);
            count += n;
            spelled &= w.spelled();
        }
        let mut sound = Self::default();
        sound.fill(s, &ipa, count, spelled);
        Ok(sound)
    }
    fn fill(&mut self, s: &str, ipa: &str, count: usize, spelled: bool) {
        self.group = ipa.chars().next().and_then(bucket);
        self.ipa.clear();
        self.ipa.extend(ipa.chars().map(|c| match c {
            'ɚ' | 'ɝ' => 'ə',
            'ɡ' => 'g',
            _ => c,
        }));
        self.count = count;
        self.spelled = spelled;
        self.digits.clear();
        self.spelling.clear();
        for c in s.chars() {
            if c.is_ascii_digit() {
                self.digits.push(c);
            }
            if c.is_ascii_alphanumeric() || matches!(c, '+' | '#') {
                self.spelling.push(c.to_ascii_lowercase());
            }
        }
    }
    fn error(&self, t: &Self, row: &mut Vec<f64>) -> Option<f64> {
        let diff = self.ipa.len().abs_diff(t.ipa.len());
        if diff as f64 > t.ipa.len().max(5) as f64 * 0.6 || self.digits != t.digits {
            return None;
        }
        if self.spelled {
            return (self.spelling == t.spelling).then_some(0.0);
        }
        let min = self.ipa.len().min(t.ipa.len());
        if min > 0 && diff as f64 / min as f64 > 0.8 {
            return None;
        }
        let max = min + diff;
        let tolerance =
            if t.spelled || max <= 3 || (min > 0 && COSTS.delta(self.ipa[0], t.ipa[0]) > 0.5) {
                0.15
            } else if max <= 5 {
                0.17
            } else {
                0.25
            };
        let limit = tolerance * max as f64 + 1e-10;
        if diff as f64 * 0.6 > limit {
            return None;
        }
        let e = bounded(&self.ipa, &t.ipa, limit, row) / max as f64;
        (e <= tolerance).then_some(e)
    }
}
pub fn fuzzy(scan: &mut Scan, items: &[Item], words: &[Word]) -> Result<()> {
    #[derive(Default)]
    struct Bucket<'a> {
        all: Vec<(&'a Item, &'a Sound)>,
        onset: HashMap<Option<usize>, Vec<(&'a Item, &'a Sound)>>,
    }
    let mut groups: HashMap<usize, Bucket> = HashMap::new();
    let mut row = Vec::new();
    let mut max = 0;
    for item in items {
        let super::Sound::En(t) = &item.sound else {
            continue;
        };
        if !scan.allowed[item.id] || t.ipa.is_empty() {
            continue;
        }
        let min = if t.spelled {
            1
        } else {
            t.count.saturating_sub(2).max(1)
        };
        max = max.max(t.count + 3);
        for n in min..=t.count + 3 {
            let bucket = groups.entry(n).or_default();
            bucket.all.push((item, t));
            bucket.onset.entry(t.group).or_default().push((item, t));
        }
    }
    if max == 0 {
        return Ok(());
    }
    let mut phones = HashMap::new();
    for w in words {
        if !phones.contains_key(w.raw) {
            phones.insert(w.raw, w.phones()?);
        }
    }
    // Only complete words can start or end a candidate, even for split acronyms.
    let mut matches = vec![];
    let mut ipa = String::new();
    let mut sample = Sound::default();
    for (i, first) in words.iter().enumerate() {
        let mut count = 0;
        ipa.clear();
        let mut spelled = true;
        for (j, w) in words.iter().enumerate().skip(i) {
            if j > i && !words[j - 1].join(w, scan) {
                break;
            }
            let Some((n, p)) = phones.get(w.raw) else {
                return Err("missing token IPA".into());
            };
            count += n;
            if p.is_empty() || count > max || scan.busy[first.start..w.end].contains(&true) {
                break;
            }
            spelled &= w.spelled();
            ipa.push_str(p);
            let raw = &scan.text[scan.b[first.start]..scan.b[w.end]];
            if ipa.is_empty() || !raw.bytes().any(|b| b.is_ascii_alphabetic()) {
                continue;
            }
            let Some(items) = groups.get(&count) else {
                continue;
            };
            sample.fill(raw, &ipa, count, spelled);
            for group in [sample.group, None]
                .into_iter()
                .take(if sample.group.is_some() { 2 } else { 1 })
            {
                let candidates = if sample.group.is_none() {
                    &items.all
                } else if let Some(v) = items.onset.get(&group) {
                    v
                } else {
                    continue;
                };
                for &(item, t) in candidates {
                    if let Some(e) = sample.error(t, &mut row) {
                        matches.push((count, first.start, w.end, item, e))
                    }
                }
            }
        }
    }
    // Python scans by token count first. Retain only matching windows.
    matches.sort_by_key(|m| m.0);
    for (_, start, end, item, error) in matches {
        scan.add(item, start, end, error)
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bounded_matches_full_matrix() {
        let mut row = Vec::new();
        let samples = [
            "",
            "ɹʌst",
            "lɪst",
            "ɔʊ",
            "pɑstgɹeɪz",
            "ɑŋ",
            "tʃi",
            "ɡʒ",
            "ə",
            "ᵻ",
            "θs",
            "aɪ",
            "h",
            "hɛloʊ",
        ];
        for a in samples {
            for b in samples {
                let a: Vec<_> = a.chars().collect();
                let b: Vec<_> = b.chars().collect();
                let mut dp = vec![vec![0.; b.len() + 1]; a.len() + 1];
                for (j, &y) in b.iter().enumerate() {
                    dp[0][j + 1] = dp[0][j] + gap(y);
                }
                for (i, &x) in a.iter().enumerate() {
                    dp[i + 1][0] = dp[i][0] + gap(x);
                    for (j, &y) in b.iter().enumerate() {
                        dp[i + 1][j + 1] = (dp[i][j] + cost(x, y))
                            .min(dp[i][j + 1] + gap(x))
                            .min(dp[i + 1][j] + gap(y));
                    }
                }
                let expected = dp[a.len()][b.len()];
                for limit in [0., 0.6, 1.5, expected, f64::INFINITY] {
                    let got = bounded(&a, &b, limit, &mut row);
                    assert!(got == expected || (expected > limit && got > limit));
                }
            }
        }
    }
}
