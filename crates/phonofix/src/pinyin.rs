use crate::{Result, boundaries};
use std::{collections::HashMap, sync::OnceLock};

struct Dict {
    chars: HashMap<char, &'static str>,
    phrases: HashMap<&'static str, Vec<&'static str>>,
    longest: usize,
}
fn load() -> Result<Dict> {
    let chars: HashMap<char, &str> =
        serde_json::from_slice(embedded!(has_chars, "pinyin_chars.json")?)
            .map_err(|e| format!("pinyin_chars.json: {e}"))?;
    let phrases: HashMap<&str, Vec<&str>> =
        serde_json::from_slice(embedded!(has_phrases, "pinyin_phrases.json")?)
            .map_err(|e| format!("pinyin_phrases.json: {e}"))?;
    if chars.is_empty()
        || phrases.is_empty()
        || phrases
            .iter()
            .any(|(k, v)| k.chars().count() != v.len() || v.is_empty())
        || chars
            .values()
            .chain(phrases.values().flatten())
            .any(|s| s.is_empty() || !s.chars().all(char::is_alphabetic))
    {
        return Err("invalid pinyin dictionary".into());
    }
    let longest = phrases.values().map(Vec::len).max().unwrap_or_default();
    Ok(Dict {
        chars,
        phrases,
        longest,
    })
}
fn decode(s: &str) -> (String, u8) {
    let mut tone = 5;
    let mut out = String::new();
    for c in s.chars() {
        if c.is_ascii_alphabetic() {
            out.push(c);
            continue;
        }
        let mut plain = c;
        for (base, marks) in [
            ('a', "āáǎà"),
            ('e', "ēéěè"),
            ('o', "ōóǒò"),
            ('i', "īíǐì"),
            ('u', "ūúǔù"),
            ('v', "ǖǘǚǜü"),
            ('n', " ńňǹ"),
            ('m', " ḿ"),
        ] {
            if let Some(i) = marks.chars().position(|m| m == c) {
                tone = i as u8 + 1;
                plain = base;
                break;
            }
        }
        out.push(plain);
    }
    (out, tone)
}

pub(crate) fn han(c: char) -> bool {
    // pypinyin RE_HANS also recognizes a small private-use range.
    matches!(c as u32, 0x3007 | 0xe815..=0xe864 | 0x3400..=0x4dbf | 0x4e00..=0x9fff
        | 0xf900..=0xfaff | 0x20000..=0x2a6df | 0x2a703..=0x2b81d
        | 0x2b825..=0x2bf6e | 0x2c029..=0x2ce93 | 0x2d016 | 0x2d11b..=0x2ebd9
        | 0x2f80a..=0x2fa1f | 0x30000..=0x3134a | 0x31350..=0x32389)
}

pub fn pinyin(text: &str) -> Result<(Vec<String>, Vec<u8>)> {
    let dict = data()?;
    let b = boundaries(text);
    let chars: Vec<_> = text.chars().collect();
    let mut i = 0;
    let mut syllables = Vec::new();
    while i < chars.len() {
        if !han(chars[i]) {
            let start = i;
            while i < chars.len() && !han(chars[i]) {
                i += 1
            }
            syllables.push((text[b[start]..b[i]].to_owned(), 5));
            continue;
        }
        // Strict MMSEG emits the longest complete phrase, skipping incomplete prefixes.
        let end = (i + dict.longest).min(chars.len());
        if let Some(seq) = (i + 2..=end)
            .rev()
            .find_map(|j| dict.phrases.get(&text[b[i]..b[j]]))
        {
            syllables.extend(seq.iter().map(|s| decode(s)));
            i += seq.len();
        } else {
            syllables.push(
                dict.chars
                    .get(&chars[i])
                    .map_or_else(|| (chars[i].to_string(), 5), |s| decode(s)),
            );
            i += 1;
        }
    }
    Ok(syllables.into_iter().unzip())
}

pub(super) struct Syllable {
    pub start: usize,
    pub end: usize,
    pub value: Option<(String, u8)>,
}
pub(super) fn parse(input: &str) -> Result<Vec<Syllable>> {
    use std::collections::HashSet;
    static VALID: OnceLock<HashSet<String>> = OnceLock::new();
    let dict = data()?;
    let valid = VALID.get_or_init(|| {
        dict.chars
            .values()
            .chain(dict.phrases.values().flatten())
            .map(|s| decode(s).0)
            .collect()
    });
    let mut start = None;
    let mut syllables = Vec::new();
    for (end, c) in input.char_indices().chain([(input.len(), ' ')]) {
        if c.is_ascii_alphanumeric() || matches!(c, 'ü' | 'Ü') {
            start.get_or_insert(end);
        } else if let Some(start) = start.take() {
            let s = &input[start..end];
            let (base, tone) = match s.as_bytes().last() {
                Some(b @ b'1'..=b'5') => (&s[..s.len() - 1], b - b'0'),
                _ => (s, 5),
            };
            let base = base.to_ascii_lowercase().replace(['ü', 'Ü'], "v");
            syllables.push(Syllable {
                start,
                end,
                value: valid.contains(&base).then_some((base, tone)),
            });
        }
    }
    Ok(syllables)
}

fn data() -> Result<&'static Dict> {
    static DATA: OnceLock<Result<Dict>> = OnceLock::new();
    DATA.get_or_init(load).as_ref().map_err(Clone::clone)
}
