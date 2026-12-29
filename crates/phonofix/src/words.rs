use super::*;
use std::sync::OnceLock;

pub(super) type Map = HashMap<char, char>;
pub(super) fn table() -> Result<&'static Map> {
    static DATA: OnceLock<Result<Map>> = OnceLock::new();
    DATA.get_or_init(|| {
        let mut map = Map::new();
        let text =
            std::str::from_utf8(embedded!(has_ts, "ts_chars.txt")?).map_err(|e| e.to_string())?;
        for line in text
            .lines()
            .filter(|l| !l.is_empty() && !l.starts_with('#'))
        {
            let mut fields = line.split_whitespace();
            let mut next = || {
                fields
                    .next()
                    .and_then(|s| s.parse::<char>().ok())
                    .ok_or("invalid ts_chars.txt")
            };
            map.insert(next()?, next()?);
        }
        if map.is_empty() {
            return Err("empty ts_chars.txt".into());
        }
        Ok(map)
    })
    .as_ref()
    .map_err(Clone::clone)
}
pub(super) fn fold(s: &str, map: &Map) -> String {
    s.chars()
        .map(|c| map.get(&c).copied().unwrap_or(c))
        .collect()
}

struct Lexicon {
    freq: HashMap<&'static str, u32>,
    longest: usize,
    log_total: f64,
}
#[cfg(not(feature = "wordlist"))]
fn lexicon() -> Result<&'static Lexicon> {
    Err("Chinese segmentation requires the wordlist feature".into())
}
#[cfg(feature = "wordlist")]
fn lexicon() -> Result<&'static Lexicon> {
    static DATA: OnceLock<Result<Lexicon>> = OnceLock::new();
    DATA.get_or_init(|| {
        let text = std::str::from_utf8(embedded!(has_words, "jieba_dict.txt")?)
            .map_err(|e| e.to_string())?;
        let mut freq = HashMap::new();
        let mut total = 0u64;
        let mut longest = 0;
        for line in text.lines() {
            let mut it = line.split_whitespace();
            let word = it.next().ok_or("missing jieba word")?;
            let f = it
                .next()
                .and_then(|s| s.parse::<u32>().ok())
                .filter(|&n| n > 0)
                .ok_or("invalid jieba frequency")?;
            total += u64::from(f);
            longest = longest.max(word.chars().count());
            freq.insert(word, f);
        }
        if total == 0 {
            return Err("empty jieba_dict.txt".into());
        }
        Ok(Lexicon {
            freq,
            longest,
            log_total: (total as f64).ln(),
        })
    })
    .as_ref()
    .map_err(Clone::clone)
}

#[derive(Clone, Copy, Default)]
pub struct Token {
    start: usize,
    end: usize,
    freq: u32,
}
impl Token {
    pub fn multi(self) -> bool {
        self.end - self.start >= 2 && self.freq > 0
    }
    pub fn guarded(self, start: usize, end: usize) -> bool {
        self.multi() && self.freq >= 3 && self.start == start && self.end == end
    }
}

pub fn segment(text: &str) -> Result<Vec<Token>> {
    let lex = lexicon()?;
    let s = fold(text, table()?);
    let b = boundaries(&s);
    let chars: Vec<_> = s.chars().collect();
    let n = chars.len();
    let mut dp = vec![0.; n + 1];
    let mut route = vec![Token::default(); n];
    for i in (0..n).rev() {
        let mut best = f64::NEG_INFINITY;
        if chars[i].is_ascii_alphanumeric() {
            let end = if i + 1 < n && chars[i + 1].is_ascii_alphanumeric() {
                route[i + 1].end
            } else {
                i + 1
            };
            route[i] = Token {
                start: i,
                end,
                freq: 0,
            };
            dp[i] = dp[end] - lex.log_total;
            continue;
        }
        for j in i + 1..=n.min(i + lex.longest) {
            if j > i + 1 && !pinyin::han(chars[j - 1]) {
                break;
            }
            let freq = lex.freq.get(&s[b[i]..b[j]]).copied().unwrap_or(0);
            if freq == 0 {
                continue;
            }
            let score = (freq as f64).ln() - lex.log_total + dp[j];
            if score >= best {
                best = score;
                route[i] = Token {
                    start: i,
                    end: j,
                    freq,
                };
            }
        }
        // Jieba falls back to a single unknown character only for an empty DAG row.
        if best == f64::NEG_INFINITY {
            route[i] = Token {
                start: i,
                end: i + 1,
                freq: 0,
            };
            best = dp[i + 1] - lex.log_total;
        }
        dp[i] = best;
    }
    let mut i = 0;
    while i < n {
        let token = route[i];
        route[i..token.end].fill(token);
        i = token.end;
    }
    Ok(route)
}

// Conversion spans index the original text by Unicode scalar position.
fn conversion_key(s: &str, map: &Map) -> String {
    let folded = fold(s, map);
    let lower = folded.to_lowercase();
    if lower.chars().count() == folded.chars().count() {
        lower
    } else {
        folded.to_ascii_lowercase()
    }
}

pub fn convert(scan: &mut Scan) -> Result<()> {
    let engine = scan.engine;
    let Some(map) = engine.fold_map else {
        return Ok(());
    };
    let folded = conversion_key(scan.text, map);
    let b = boundaries(&folded);
    let chars: Vec<_> = folded.chars().collect();
    let mut protected = scan.busy.clone();
    // This Jieba snapshot predates the compound 小程序.
    let mut tokens = std::borrow::Cow::Borrowed(scan.tokens.as_slice());
    if !tokens.is_empty() {
        for (offset, _) in folded.match_indices("小程序") {
            let start = b.partition_point(|&x| x < offset);
            let end = start + 3;
            if tokens[start].start == start && tokens[end - 1].end == end {
                tokens.to_mut()[start..end].fill(Token {
                    start,
                    end,
                    freq: 1,
                });
            }
        }
    }
    // When a mixed-script headword encloses a conversion, keep its spelling
    // intact even if the phonetic pass also recognizes the entire headword.
    let sources: Vec<_> = engine
        .native()
        .iter()
        .flat_map(|(_, c)| &c.convert)
        .filter(|s| s.contains(pinyin::han))
        .map(|s| conversion_key(s, map))
        .collect();
    for term in &engine.protected {
        if !term.contains(pinyin::han) {
            continue;
        }
        let key = conversion_key(term, map);
        let len = term.chars().count();
        let mixed = term.bytes().any(|b| b.is_ascii_alphabetic())
            && sources.iter().any(|s| key.contains(s))
            && engine.native().iter().any(|(s, _)| s == term);
        for (i, &offset) in b.iter().enumerate() {
            if folded[offset..].starts_with(&key) {
                protected[i..i + len].fill(true);
                if mixed {
                    scan.busy[i..i + len].fill(true);
                }
            }
        }
    }
    scan.folded_busy = protected;
    for (id, (term, cfg)) in engine.native().iter().enumerate() {
        if !scan.allowed[id] {
            continue;
        }
        for source in cfg.convert.iter().filter(|s| !s.is_empty()) {
            let key = conversion_key(source, map);
            let len = key.chars().count();
            for (i, &offset) in b.iter().enumerate() {
                if !folded[offset..].starts_with(&key) {
                    continue;
                }
                let j = i + len;
                if scan.folded_busy[i..j].contains(&true)
                    || (chars[i].is_ascii_alphanumeric()
                        && i > 0
                        && chars[i - 1].is_ascii_alphanumeric())
                    || (chars[j - 1].is_ascii_alphanumeric()
                        && chars.get(j).is_some_and(char::is_ascii_alphanumeric))
                {
                    continue;
                }
                if source.contains(pinyin::han) {
                    let first = tokens[i];
                    let last = tokens[j - 1];
                    if i != first.start || j != last.end {
                        if len < 2 || first.start != last.start {
                            continue;
                        }
                        let (left, right) = if i == first.start {
                            (j, last.end)
                        } else if j == last.end {
                            (first.start, i)
                        } else {
                            continue;
                        };
                        let suffix = left == j
                            && right - left == 1
                            && "员师包端版库组群名档".contains(chars[left]);
                        if !suffix
                            && (right - left < 2
                                || !lexicon()?.freq.contains_key(&folded[b[left]..b[right]]))
                        {
                            continue;
                        }
                    }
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
    Ok(())
}

#[cfg(all(test, feature = "wordlist"))]
mod tests {
    use super::*;
    #[test]
    fn dag() {
        let t = segment("研究生命起源A1b2").unwrap();
        assert_eq!(
            t.iter().map(|x| x.end).collect::<Vec<_>>(),
            [2, 2, 4, 4, 6, 6, 10, 10, 10, 10]
        );
        for (freq, expected) in [(2, false), (3, true)] {
            let token = Token {
                start: 2,
                end: 5,
                freq,
            };
            assert_eq!(token.guarded(2, 5), expected);
            assert!(!token.guarded(2, 4));
            assert!(!token.guarded(3, 5));
        }
    }
}
