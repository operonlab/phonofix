use super::{
    Config, Item, Result, Scan,
    g2p::{camel, known},
    to_ipa,
};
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
    /// Everything that can be decided without comparing the phonemes.
    fn gate(&self, t: &Self) -> Gate {
        let diff = self.ipa.len().abs_diff(t.ipa.len());
        if diff as f64 > t.ipa.len().max(5) as f64 * 0.6 || self.digits != t.digits {
            return Gate::Reject;
        }
        if self.spelled {
            return if self.spelling == t.spelling {
                Gate::Same
            } else {
                Gate::Reject
            };
        }
        let min = self.ipa.len().min(t.ipa.len());
        if min > 0 && diff as f64 / min as f64 > 0.8 {
            return Gate::Reject;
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
            return Gate::Reject;
        }
        Gate::Compare {
            tolerance,
            max: max as f64,
        }
    }
}
enum Gate {
    Reject,
    Same,
    Compare { tolerance: f64, max: f64 },
}
/// Edit-distance rows of the previous target, one per phoneme. Targets come sorted,
/// so terms that begin alike (Kubernetes x, Kubernetes y) share the rows they have in common.
#[derive(Default)]
struct Rows {
    cells: Vec<f64>,
    least: Vec<f64>,
    done: usize,
}
impl Rows {
    fn start(&mut self, sample: &[char]) {
        self.cells.clear();
        self.cells.push(0.);
        self.least.clear();
        self.least.push(0.);
        let mut total = 0.;
        for &c in sample {
            total += COSTS.gap(c);
            self.cells.push(total);
        }
        self.done = 0;
    }
    /// `shared`: leading phonemes of `target` equal to those the current rows were built from.
    fn distance(&mut self, sample: &[char], target: &[char], shared: usize, limit: f64) -> f64 {
        self.done = self.done.min(shared);
        // Row minimums never decrease, so the last shared row decides for the whole prefix.
        if self.least[self.done] > limit {
            return f64::INFINITY;
        }
        let costs = &*COSTS;
        let width = sample.len() + 1;
        self.cells
            .resize(self.cells.len().max(width * (target.len() + 1)), 0.);
        self.least
            .resize(self.least.len().max(target.len() + 1), 0.);
        for (i, &y) in target.iter().enumerate().skip(self.done) {
            let (above, row) = self.cells[width * i..].split_at_mut(width);
            let gy = costs.gap(y);
            row[0] = above[0] + gy;
            let mut least = row[0];
            for (j, &x) in sample.iter().enumerate() {
                let d = (above[j] + costs.delta(x, y))
                    .min(row[j] + costs.gap(x))
                    .min(above[j + 1] + gy);
                row[j + 1] = d;
                least = least.min(d);
            }
            self.least[i + 1] = least;
            self.done = i + 1;
            if least > limit {
                return f64::INFINITY;
            }
        }
        self.cells[width * target.len() + sample.len()]
    }
}
#[derive(Default)]
struct LowerBound {
    minima: Vec<f64>,
    /// Running totals of the last target, one more than its phonemes.
    sums: Vec<f64>,
}
impl LowerBound {
    fn start(&mut self, sample: &[char]) {
        self.sums.clear();
        self.sums.push(0.);
        let costs = &*COSTS;
        self.minima.clone_from(&costs.gaps);
        for &x in sample {
            let Some(row) = costs.substitutions.get(costs.id(x)) else {
                // An uncached source could match any target more cheaply.
                self.minima.fill(0.);
                return;
            };
            for (best, &d) in self.minima.iter_mut().zip(row) {
                *best = best.min(d);
            }
        }
    }
    /// Whether the cheapest possible alignment stays within `limit`. The first `shared`
    /// codes are those of the previous call, so their running total is reused.
    fn passes(&mut self, codes: &[usize], shared: usize, source_len: usize, limit: f64) -> bool {
        self.sums.truncate(shared + 1);
        // Every target needs a substitution or insertion. Surplus source phones
        // also require deletions, even if the same source supplies several minima.
        let surplus = source_len.saturating_sub(codes.len()) as f64 * 0.6;
        let mut sum = self.sums[self.sums.len() - 1];
        for &c in &codes[self.sums.len() - 1..] {
            if sum + surplus > limit {
                return false;
            }
            sum += self.minima.get(c).copied().unwrap_or(0.);
            self.sums.push(sum);
        }
        sum + surplus <= limit
    }
}

/// A term in a bucket: its place in the dictionary and how much of its start it shares
/// with the entry before it.
struct Entry<'a> {
    item: &'a Item,
    sound: &'a Sound,
    codes: Vec<usize>,
    order: usize,
    shared: usize,
}
fn share_prefixes(entries: &mut [Entry]) {
    entries.sort_by(|a, b| {
        a.sound
            .ipa
            .len()
            .cmp(&b.sound.ipa.len())
            .then_with(|| a.sound.ipa.cmp(&b.sound.ipa))
    });
    for i in 1..entries.len() {
        entries[i].shared = entries[i - 1]
            .sound
            .ipa
            .iter()
            .zip(&entries[i].sound.ipa)
            .take_while(|(a, b)| a == b)
            .count();
    }
}
fn trim_trailing_punct<'a>(raw: &'a str, target: &str) -> (&'a str, usize) {
    const PUNCT: [char; 4] = ['+', '#', '.', '!'];
    let tail = &raw[raw.trim_end_matches(PUNCT).len()..];
    if tail.is_empty() {
        return (raw, 0);
    }
    let target_tail = &target[target.trim_end_matches(PUNCT).len()..];
    // Preserve trailing word-joining punctuation unless the target ends with it.
    let keep = if tail.starts_with(target_tail) {
        tail.len() - target_tail.len()
    } else {
        tail.len()
    };
    (&raw[..raw.len() - keep], keep)
}

pub fn fuzzy(scan: &mut Scan, items: &[Item], words: &[Word]) -> Result<()> {
    #[derive(Default)]
    struct Bucket<'a> {
        all: Vec<Entry<'a>>,
        onset: HashMap<Option<usize>, Vec<Entry<'a>>>,
    }
    let mut groups: HashMap<usize, Bucket> = HashMap::new();
    let mut rows = Rows::default();
    let mut bound = LowerBound::default();
    let mut max = 0;
    for (order, item) in items.iter().enumerate() {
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
            let entry = || Entry {
                item,
                sound: t,
                codes: t.ipa.iter().map(|&c| COSTS.id(c)).collect(),
                order,
                shared: 0,
            };
            bucket.all.push(entry());
            bucket.onset.entry(t.group).or_default().push(entry());
        }
    }
    for bucket in groups.values_mut() {
        share_prefixes(&mut bucket.all);
        bucket.onset.values_mut().for_each(|v| share_prefixes(v));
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
    let guard = scan.engine.options.word_guard;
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
            let mut pass = 0;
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
                rows.start(&sample.ipa);
                let mut shared = 0;
                let n = sample.ipa.len();
                // Spelled matches can bypass the edit-distance gate entirely.
                let candidates = if sample.spelled {
                    candidates.as_slice()
                } else {
                    let lo = candidates.partition_point(|t| {
                        n.saturating_sub(t.sound.ipa.len()) as f64 * 0.6 > 0.25 * n as f64 + 1e-10
                    });
                    let hi = candidates.partition_point(|t| {
                        let m = t.sound.ipa.len();
                        m.saturating_sub(n) as f64 * 0.6 <= 0.25 * m as f64 + 1e-10
                    });
                    &candidates[lo..hi]
                };
                bound.start(&sample.ipa);
                for t in candidates {
                    shared = t.shared.min(shared);
                    // Cheapest test first: most terms cannot be close, whatever the other rules say.
                    let widest = 0.25 * n.max(t.codes.len()) as f64 + 1e-9;
                    if !sample.spelled && !bound.passes(&t.codes, t.shared, n, widest) {
                        continue;
                    }
                    let error = match sample.gate(t.sound) {
                        Gate::Reject => continue,
                        Gate::Same => 0.,
                        Gate::Compare { tolerance, max } => {
                            let limit = tolerance * max + 1e-10;
                            let target = &t.sound.ipa;
                            let e = rows.distance(&sample.ipa, target, shared, limit) / max;
                            shared = usize::MAX;
                            if e > tolerance {
                                continue;
                            }
                            e
                        }
                    };
                    let target = &scan.engine.dict.0[t.item.id].0;
                    let dotted_acronym = i < j && words[i..=j].iter().all(Word::dotted);
                    let (trimmed, keep) = if dotted_acronym {
                        (raw, 0)
                    } else {
                        trim_trailing_punct(raw, target)
                    };
                    // Only single lowercase CMUdict words are blocked; case fixes still apply.
                    if guard
                        && i == j
                        && !trimmed.eq_ignore_ascii_case(target)
                        && trimmed.bytes().all(|b| !b.is_ascii_uppercase())
                        && known(trimmed)?
                    {
                        continue;
                    }
                    matches.push((
                        (count, i, j, pass, t.order),
                        first.start,
                        w.end - keep,
                        t.item,
                        error,
                    ))
                }
                pass += 1;
            }
        }
    }
    // Python scans by token count first. Retain only matching windows.
    // Ties go to the term listed first in the dictionary.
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
    #[test]
    fn shared_rows_match_a_fresh_comparison() {
        let mut targets: Vec<Vec<char>> = [
            "kubɚnɛtiz",
            "kubɚnɛtɪk",
            "kubɚ",
            "kub",
            "kʌp",
            "sɑnət",
            "sɑnɪk",
            "sɑnəts",
            "s",
            "zɑnət",
        ]
        .iter()
        .map(|s| s.chars().collect())
        .collect();
        targets.sort();
        let mut rows = Rows::default();
        for sample in ["kubɚnɛtiz", "sɑnɪk", "gubə", "", "tɛst"] {
            let sample: Vec<_> = sample.chars().collect();
            // Limits change between neighbours, and some targets are skipped.
            for (step, limits) in [(1, [0.6, 9., 0.]), (2, [2., 0.3, 1.2]), (3, [9., 9., 9.])] {
                rows.start(&sample);
                let mut last: Option<&Vec<char>> = None;
                for (i, target) in targets.iter().enumerate().step_by(step) {
                    let shared = last.map_or(0, |l| {
                        l.iter().zip(target).take_while(|(a, b)| a == b).count()
                    });
                    let limit = limits[i % 3];
                    let got = rows.distance(&sample, target, shared, limit);
                    let expected = bounded(&sample, target, f64::INFINITY, &mut Vec::new());
                    assert!(got == expected || (expected > limit && got > limit));
                    last = Some(target);
                }
            }
        }
    }

    #[test]
    fn filtered_windows_match_independent_distances() {
        let mut seed = 913u32;
        let mut next = || {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            (seed >> 8) as usize
        };
        let mut engine =
            crate::Corrector::new(crate::Lang::En, serde_json::json!(["test"])).unwrap();
        let alphabet = ['t', 'd', 'æ', 'ə', 's', 'p', 'ʒ', 'ᵻ', '中'];
        for raw in ["test", "developer", "international", "computer"] {
            let sample = Sound::new(raw).unwrap();
            let mut expected = Vec::new();
            engine.items.clear();
            engine.dict.0.clear();
            for id in 0..400 {
                let mut ipa = sample.ipa.clone();
                for _ in 0..next() % 9 {
                    let i = next() % ipa.len();
                    let c = alphabet[next() % alphabet.len()];
                    match next() % 3 {
                        0 => ipa.insert(i, c),
                        1 if ipa.len() > 1 => {
                            ipa.remove(i);
                        }
                        _ => ipa[i] = c,
                    }
                }
                let target = Sound {
                    ipa,
                    count: 1,
                    group: sample.group,
                    ..Sound::default()
                };
                if let Gate::Compare { tolerance, max } = sample.gate(&target) {
                    let score = weighted(&sample.ipa, &target.ipa) / max;
                    if score <= tolerance {
                        expected.push((id.to_string(), score));
                    }
                }
                engine.dict.0.push((id.to_string(), Config::default()));
                engine.items.push(Item {
                    id,
                    explicit: false,
                    alias: id.to_string(),
                    len: raw.len(),
                    sound: crate::Sound::En(target),
                });
            }
            let ctx = crate::boundaries(raw);
            let context = crate::Context::new(&engine, raw, &ctx);
            let mut scan = Scan::new_raw(&engine, raw, &context, 0);
            fuzzy(&mut scan, &engine.items, &words(raw)).unwrap();
            let got: Vec<_> = scan
                .changes
                .into_iter()
                .map(|c| (c.alias, c.score))
                .collect();
            assert_eq!(got, expected);
        }
    }
}
