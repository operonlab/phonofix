use super::{Result, gru};
use std::{collections::HashMap, sync::OnceLock};
type Dict = HashMap<&'static str, String>;
fn phone(p: &str) -> Result<&'static str> {
    if p == "AH0" {
        return Ok("ə");
    }
    Ok(match p.trim_end_matches(['0', '1', '2']) {
        "AA" => "ɑ",
        "AE" => "æ",
        "AH" => "ʌ",
        "AO" => "ɔ",
        "AW" => "aʊ",
        "AY" => "aɪ",
        "B" => "b",
        "CH" => "tʃ",
        "D" => "d",
        "DH" => "ð",
        "EH" => "ɛ",
        "ER" => "ɚ",
        "EY" => "eɪ",
        "F" => "f",
        "G" => "ɡ",
        "HH" => "h",
        "IH" => "ɪ",
        "IY" => "i",
        "JH" => "dʒ",
        "K" => "k",
        "L" => "l",
        "M" => "m",
        "N" => "n",
        "NG" => "ŋ",
        "OW" => "oʊ",
        "OY" => "ɔɪ",
        "P" => "p",
        "R" => "ɹ",
        "S" => "s",
        "SH" => "ʃ",
        "T" => "t",
        "TH" => "θ",
        "UH" => "ʊ",
        "UW" => "u",
        "V" => "v",
        "W" => "w",
        "Y" => "j",
        "Z" => "z",
        "ZH" => "ʒ",
        _ => return Err(format!("invalid CMU phone {p}")),
    })
}
const ZEROES: &[u32] = &[
    0x30, 0x660, 0x6f0, 0x7c0, 0x966, 0x9e6, 0xa66, 0xae6, 0xb66, 0xbe6, 0xc66, 0xce6, 0xd66,
    0xde6, 0xe50, 0xed0, 0xf20, 0x1040, 0x1090, 0x17e0, 0x1810, 0x1946, 0x19d0, 0x1a80, 0x1a90,
    0x1b50, 0x1bb0, 0x1c40, 0x1c50, 0xa620, 0xa8d0, 0xa900, 0xa9d0, 0xa9f0, 0xaa50, 0xabf0, 0xff10,
    0x104a0, 0x10d30, 0x11066, 0x110f0, 0x11136, 0x111d0, 0x112f0, 0x11450, 0x114d0, 0x11650,
    0x116c0, 0x11730, 0x118e0, 0x11950, 0x11c50, 0x11d50, 0x11da0, 0x11f50, 0x16a60, 0x16ac0,
    0x16b50, 0x1d7ce, 0x1d7d8, 0x1d7e2, 0x1d7ec, 0x1d7f6, 0x1e140, 0x1e2f0, 0x1e4f0, 0x1e950,
    0x1fbf0,
];
fn load() -> Result<Dict> {
    let mut d = Dict::new();
    let cmu = std::str::from_utf8(embedded!(has_cmu, "cmudict.dict")?)
        .map_err(|e| format!("cmudict.dict: {e}"))?;
    for (i, line) in cmu.lines().enumerate() {
        let mut fields = line
            .split_once('#')
            .map_or(line, |p| p.0)
            .split_whitespace();
        let w = fields
            .next()
            .ok_or_else(|| format!("cmudict.dict: empty line {}", i + 1))?;
        if w.contains('(') {
            continue;
        }
        let mut ipa = String::new();
        for p in fields {
            ipa.push_str(phone(p)?)
        }
        if ipa.is_empty() {
            return Err(format!("cmudict.dict: missing phones for {w}"));
        }
        d.insert(w, ipa);
    }
    if d.is_empty() {
        return Err("empty cmudict.dict".into());
    }
    Ok(d)
}

pub(crate) fn camel(s: &str, surface: bool) -> Vec<&str> {
    let bytes = s.as_bytes();
    let mut parts = vec![];
    let mut i = 0;
    while i < bytes.len() {
        let start = i;
        if bytes[i].is_ascii_uppercase() {
            while i < bytes.len() && bytes[i].is_ascii_uppercase() {
                i += 1
            }
            if bytes.get(i).is_some_and(u8::is_ascii_lowercase) {
                if i > start + 1 {
                    i -= 1;
                    parts.push(&s[start..i]);
                    continue;
                }
            } else {
                // The surface pattern in fuzzy_generator uses a literal backslash followed by d.
                if !surface || i == bytes.len() || s[i..].starts_with("\\d") || &s[i..] == "\n" {
                    parts.push(&s[start..i])
                }
                continue;
            }
        } else if surface && bytes[i] == b'\\' && bytes.get(i + 1) == Some(&b'd') {
            i += 1;
            while bytes.get(i) == Some(&b'd') {
                i += 1
            }
            parts.push(&s[start..i]);
            continue;
        } else if !bytes[i].is_ascii_lowercase() {
            i += 1;
            continue;
        }
        while i < bytes.len() && bytes[i].is_ascii_lowercase() {
            i += 1
        }
        parts.push(&s[start..i]);
    }
    parts
}
fn word(d: &Dict, s: &str, out: &mut String) -> Result<()> {
    let lower = s.to_ascii_lowercase();
    let l = lower.as_str();
    if l.len() > 40 && !d.contains_key(l) {
        return Ok(());
    }
    if l.len() == 1
        || matches!(
            l,
            "js" | "ts"
                | "py"
                | "rb"
                | "go"
                | "rs"
                | "cs"
                | "db"
                | "ml"
                | "ai"
                | "ui"
                | "ux"
                | "api"
                | "sql"
                | "css"
                | "xml"
                | "sdk"
                | "aws"
                | "gcp"
        )
        || (s.len() <= 5 && s.bytes().all(|b| b.is_ascii_uppercase()))
        || !l.contains(['a', 'e', 'i', 'o', 'u', 'y'])
    {
        for c in l.chars() {
            if c == 'a' {
                out.push_str("eɪ")
            } else {
                let key = format!("{c}.");
                out.push_str(
                    d.get(key.as_str())
                        .or_else(|| d.get(&key[..1]))
                        .ok_or_else(|| format!("missing CMU letter {c}"))?,
                )
            }
        }
    } else if let Some(ipa) = d.get(l) {
        out.push_str(ipa)
    } else {
        let parts = camel(s, false);
        if parts.len() > 1 {
            for p in parts {
                word(d, p, out)?
            }
        } else {
            // Check the most balanced splits first, preferring the shorter left half on ties.
            for i in (3..=l.len() / 2).rev() {
                for k in [i, l.len() - i] {
                    if let (Some(a), Some(b)) = (d.get(&l[..k]), d.get(&l[k..])) {
                        out.push_str(a);
                        out.push_str(b);
                        return Ok(());
                    }
                }
            }
            out.push_str(&gru::predict(l)?);
        }
    }
    Ok(())
}
fn digit(c: char) -> Option<usize> {
    let n = c as u32;
    let i = ZEROES.partition_point(|&x| x <= n).checked_sub(1)?;
    let v = n - ZEROES[i];
    (v < 10).then_some(v as usize)
}
fn dict() -> Result<&'static Dict> {
    static DICT: OnceLock<Result<Dict>> = OnceLock::new();
    DICT.get_or_init(load).as_ref().map_err(Clone::clone)
}

/// Whether the pronunciation dictionary lists this lowercase word.
pub(crate) fn known(word: &str) -> Result<bool> {
    Ok(dict()?.get(word).is_some())
}

pub fn to_ipa(text: &str) -> Result<String> {
    let d = dict()?;
    let mut out = String::new();
    let mut letters = String::new();
    for ch in text.chars().chain([' ']) {
        if ch == '\'' {
            continue;
        }
        if ch.is_ascii_alphabetic() {
            letters.push(ch);
            continue;
        }
        if !letters.is_empty() {
            word(d, &letters, &mut out)?;
            letters.clear()
        }
        if let Some(i) = digit(ch) {
            let num = [
                "zero", "one", "two", "three", "four", "five", "six", "seven", "eight", "nine",
            ][i];
            out.push_str(
                d.get(num)
                    .ok_or_else(|| format!("missing CMU digit {num}"))?,
            )
        }
    }
    Ok(out)
}
