use super::*;
use std::collections::HashMap;

const HANGUL_BASE: u32 = 0xAC00;
const HANGUL_END: u32 = 0xD7A3;

// Cho indices:
// 0:ㄱ 1:ㄲ 2:ㄴ 3:ㄷ 4:ㄸ 5:ㄹ 6:ㅁ 7:ㅂ 8:ㅃ 9:ㅅ 10:ㅆ 11:ㅇ 12:ㅈ 13:ㅉ 14:ㅊ 15:ㅋ 16:ㅌ 17:ㅍ 18:ㅎ
const CHO_G: u8 = 0;
const CHO_GG: u8 = 1;
const CHO_N: u8 = 2;
const CHO_D: u8 = 3;
const CHO_DD: u8 = 4;
const CHO_R: u8 = 5;
const CHO_M: u8 = 6;
const CHO_B: u8 = 7;
const CHO_BB: u8 = 8;
const CHO_S: u8 = 9;
const CHO_SS: u8 = 10;
const CHO_IEUNG: u8 = 11;
const CHO_J: u8 = 12;
const CHO_JJ: u8 = 13;
const CHO_CH: u8 = 14;
const CHO_K: u8 = 15;
const CHO_T: u8 = 16;
const CHO_P: u8 = 17;
const CHO_H: u8 = 18;

// Jung indices:
// 0:ㅏ 1:ㅐ 2:ㅑ 3:ㅒ 4:ㅓ 5:ㅔ 6:ㅕ 7:ㅖ 8:ㅗ 9:ㅘ 10:ㅙ 11:ㅚ 12:ㅛ 13:ㅜ 14:ㅝ 15:ㅞ 16:ㅟ 17:ㅠ 18:ㅡ 19:ㅢ 20:ㅣ
const JUNG_A: u8 = 0;
const JUNG_AE: u8 = 1;
const JUNG_YA: u8 = 2;
const JUNG_YAE: u8 = 3;
const JUNG_EO: u8 = 4;
const JUNG_E: u8 = 5;
const JUNG_YEO: u8 = 6;
const JUNG_YE: u8 = 7;
const JUNG_O: u8 = 8;
const JUNG_WA: u8 = 9;
const JUNG_WAE: u8 = 10;
const JUNG_OE: u8 = 11;
const JUNG_YO: u8 = 12;
const JUNG_U: u8 = 13;
const JUNG_WO: u8 = 14;
const JUNG_WE: u8 = 15;
const JUNG_WI: u8 = 16;
const JUNG_YU: u8 = 17;
const JUNG_EU: u8 = 18;
const JUNG_UI: u8 = 19;
const JUNG_I: u8 = 20;

// Jong indices:
// 0:none 1:ㄱ 2:ㄲ 3:ㄳ 4:ㄴ 5:ㄵ 6:ㄶ 7:ㄷ 8:ㄹ 9:ㄺ 10:ㄻ 11:ㄼ 12:ㄽ 13:ㄾ 14:ㄿ 15:ㅀ
// 16:ㅁ 17:ㅂ 18:ㅄ 19:ㅅ 20:ㅆ 21:ㅇ 22:ㅈ 23:ㅊ 24:ㅋ 25:ㅌ 26:ㅍ 27:ㅎ
const JONG_NONE: u8 = 0;
const JONG_G: u8 = 1;
const JONG_GG: u8 = 2;
const JONG_GS: u8 = 3;
const JONG_N: u8 = 4;
const JONG_NJ: u8 = 5;
const JONG_NH: u8 = 6;
const JONG_D: u8 = 7;
const JONG_R: u8 = 8;
const JONG_LG: u8 = 9;
const JONG_LM: u8 = 10;
const JONG_LB: u8 = 11;
const JONG_LS: u8 = 12;
const JONG_LT: u8 = 13;
const JONG_LP: u8 = 14;
const JONG_LH: u8 = 15;
const JONG_M: u8 = 16;
const JONG_B: u8 = 17;
const JONG_BS: u8 = 18;
const JONG_S: u8 = 19;
const JONG_SS: u8 = 20;
const JONG_NG: u8 = 21;
const JONG_J: u8 = 22;
const JONG_CH: u8 = 23;
const JONG_K: u8 = 24;
const JONG_T: u8 = 25;
const JONG_P: u8 = 26;
const JONG_H: u8 = 27;

#[derive(Clone, Copy)]
enum Batchim {
    Any,
    Coda,
    NoCoda,
    NoCodaOrR,
    CodaNotR,
}

/// Forms of address written directly after a name, before any particle (이정재 + 씨 + 가).
const HONORIFICS: &[&str] = &[
    "선생님",
    "교수님",
    "감독님",
    "대표님",
    "사장님",
    "감독",
    "선수",
    "배우",
    "대표",
    "씨",
    "님",
];

const PARTICLES: &[(&str, Batchim)] = &[
    // 3+ syllables
    ("에서부터", Batchim::Any),
    ("에서는", Batchim::Any),
    ("에서도", Batchim::Any),
    ("에서만", Batchim::Any),
    ("까지는", Batchim::Any),
    ("까지도", Batchim::Any),
    ("부터는", Batchim::Any),
    ("부터도", Batchim::Any),
    ("으로는", Batchim::CodaNotR),
    ("으로도", Batchim::CodaNotR),
    ("으로만", Batchim::CodaNotR),
    ("에게는", Batchim::Any),
    ("에게도", Batchim::Any),
    ("에게서", Batchim::Any),
    ("한테는", Batchim::Any),
    ("한테도", Batchim::Any),
    ("한테서", Batchim::Any),
    ("보다는", Batchim::Any),
    ("보다도", Batchim::Any),
    ("처럼은", Batchim::Any),
    ("만큼은", Batchim::Any),
    ("이라고", Batchim::Coda),
    ("이라는", Batchim::Coda),
    ("이라면", Batchim::Coda),
    ("이라도", Batchim::Coda),
    ("이든지", Batchim::Coda),
    ("이나마", Batchim::Coda),
    ("마저도", Batchim::Any),
    ("조차도", Batchim::Any),
    ("뿐이다", Batchim::Any),
    ("입니다", Batchim::Any),
    ("이에요", Batchim::Coda),
    ("하고는", Batchim::Any),
    ("하고도", Batchim::Any),
    ("이랑은", Batchim::Coda),
    ("랑은", Batchim::NoCoda),
    // 2 syllables
    ("에서", Batchim::Any),
    ("까지", Batchim::Any),
    ("부터", Batchim::Any),
    ("으로", Batchim::CodaNotR),
    ("에게", Batchim::Any),
    ("한테", Batchim::Any),
    ("보다", Batchim::Any),
    ("처럼", Batchim::Any),
    ("같이", Batchim::Any),
    ("만큼", Batchim::Any),
    ("마다", Batchim::Any),
    ("조차", Batchim::Any),
    ("마저", Batchim::Any),
    ("밖에", Batchim::Any),
    ("하고", Batchim::Any),
    ("이랑", Batchim::Coda),
    ("이나", Batchim::Coda),
    ("라도", Batchim::NoCoda),
    ("든지", Batchim::Any),
    ("이며", Batchim::Coda),
    ("이고", Batchim::Coda),
    ("이다", Batchim::Coda),
    ("이야", Batchim::Coda),
    ("예요", Batchim::NoCoda),
    ("에요", Batchim::NoCoda),
    ("에는", Batchim::Any),
    ("에도", Batchim::Any),
    ("에만", Batchim::Any),
    ("과는", Batchim::Coda),
    ("와는", Batchim::NoCoda),
    ("과도", Batchim::Coda),
    ("와도", Batchim::NoCoda),
    ("로의", Batchim::NoCodaOrR),
    ("로만", Batchim::NoCodaOrR),
    ("로도", Batchim::NoCodaOrR),
    ("로는", Batchim::NoCodaOrR),
    ("라고", Batchim::NoCoda),
    ("라는", Batchim::NoCoda),
    ("라면", Batchim::NoCoda),
    // 1 syllable
    ("은", Batchim::Coda),
    ("는", Batchim::NoCoda),
    ("이", Batchim::Coda),
    ("가", Batchim::NoCoda),
    ("을", Batchim::Coda),
    ("를", Batchim::NoCoda),
    ("의", Batchim::Any),
    ("에", Batchim::Any),
    ("도", Batchim::Any),
    ("로", Batchim::NoCodaOrR),
    ("와", Batchim::NoCoda),
    ("과", Batchim::Coda),
    ("랑", Batchim::NoCoda),
    ("만", Batchim::Any),
    ("뿐", Batchim::Any),
    ("께", Batchim::Any),
    ("야", Batchim::NoCoda),
];

pub(crate) fn is_hangul(c: char) -> bool {
    matches!(c as u32, 0xAC00..=0xD7A3 | 0x1100..=0x11FF | 0x3130..=0x318F)
}

fn is_hangul_syllable(c: char) -> bool {
    let code = c as u32;
    (HANGUL_BASE..=HANGUL_END).contains(&code)
}

fn compose_syllable(cho: u8, jung: u8, jong: u8) -> Option<char> {
    if cho < 19 && jung < 21 && jong < 28 {
        char::from_u32(HANGUL_BASE + ((cho as u32) * 21 + (jung as u32)) * 28 + (jong as u32))
    } else {
        None
    }
}

fn nfd_cho(c: char) -> Option<u8> {
    let u = c as u32;
    (0x1100..=0x1112).contains(&u).then_some((u - 0x1100) as u8)
}

fn nfd_jung(c: char) -> Option<u8> {
    let u = c as u32;
    (0x1161..=0x1175).contains(&u).then_some((u - 0x1161) as u8)
}

fn nfd_jong(c: char) -> Option<u8> {
    let u = c as u32;
    (0x11A8..=0x11C2)
        .contains(&u)
        .then_some((u - 0x11A8 + 1) as u8)
}

fn compat_cho(c: char) -> Option<u8> {
    Some(match c {
        'ㄱ' => CHO_G,
        'ㄲ' => CHO_GG,
        'ㄴ' => CHO_N,
        'ㄷ' => CHO_D,
        'ㄸ' => CHO_DD,
        'ㄹ' => CHO_R,
        'ㅁ' => CHO_M,
        'ㅂ' => CHO_B,
        'ㅃ' => CHO_BB,
        'ㅅ' => CHO_S,
        'ㅆ' => CHO_SS,
        'ㅇ' => CHO_IEUNG,
        'ㅈ' => CHO_J,
        'ㅉ' => CHO_JJ,
        'ㅊ' => CHO_CH,
        'ㅋ' => CHO_K,
        'ㅌ' => CHO_T,
        'ㅍ' => CHO_P,
        'ㅎ' => CHO_H,
        _ => return None,
    })
}

fn compat_jung(c: char) -> Option<u8> {
    let u = c as u32;
    (0x314F..=0x3163).contains(&u).then_some((u - 0x314F) as u8)
}

fn compat_jong(c: char) -> Option<u8> {
    Some(match c {
        'ㄱ' => JONG_G,
        'ㄲ' => JONG_GG,
        'ㄳ' => JONG_GS,
        'ㄴ' => JONG_N,
        'ㄵ' => JONG_NJ,
        'ㄶ' => JONG_NH,
        'ㄷ' => JONG_D,
        'ㄹ' => JONG_R,
        'ㄺ' => JONG_LG,
        'ㄻ' => JONG_LM,
        'ㄼ' => JONG_LB,
        'ㄽ' => JONG_LS,
        'ㄾ' => JONG_LT,
        'ㄿ' => JONG_LP,
        'ㅀ' => JONG_LH,
        'ㅁ' => JONG_M,
        'ㅂ' => JONG_B,
        'ㅄ' => JONG_BS,
        'ㅅ' => JONG_S,
        'ㅆ' => JONG_SS,
        'ㅇ' => JONG_NG,
        'ㅈ' => JONG_J,
        'ㅊ' => JONG_CH,
        'ㅋ' => JONG_K,
        'ㅌ' => JONG_T,
        'ㅍ' => JONG_P,
        'ㅎ' => JONG_H,
        _ => return None,
    })
}

fn combine_compat_jong_pair(a: u8, b: u8) -> Option<u8> {
    Some(match (a, b) {
        (JONG_G, JONG_S) => JONG_GS,
        (JONG_N, JONG_J) => JONG_NJ,
        (JONG_N, JONG_H) => JONG_NH,
        (JONG_R, JONG_G) => JONG_LG,
        (JONG_R, JONG_M) => JONG_LM,
        (JONG_R, JONG_B) => JONG_LB,
        (JONG_R, JONG_S) => JONG_LS,
        (JONG_R, JONG_T) => JONG_LT,
        (JONG_R, JONG_P) => JONG_LP,
        (JONG_R, JONG_H) => JONG_LH,
        (JONG_B, JONG_S) => JONG_BS,
        _ => return None,
    })
}

/// Item 10: Normalize Korean NFD Jamo (U+1100..U+11FF) and Hangul Compatibility
/// Jamo sequences (U+3131..U+3163) into precomposed NFC syllables while
/// maintaining a byte-offset map back into `raw`.
pub(super) fn normalize_with_map(raw: &str) -> (String, Vec<usize>) {
    let chars: Vec<(usize, char)> = raw.char_indices().collect();
    let mut norm = String::with_capacity(raw.len());
    let mut map = Vec::with_capacity(chars.len() + 1);
    let mut i = 0;
    while i < chars.len() {
        let (byte_start, c) = chars[i];

        // 1. Precomposed syllable without jong + trailing NFD jong
        if let Some(sy) = decompose(c)
            && sy.jong == JONG_NONE
            && i + 1 < chars.len()
            && let Some(t) = nfd_jong(chars[i + 1].1)
            && let Some(comp) = compose_syllable(sy.cho, sy.jung, t)
        {
            map.push(byte_start);
            norm.push(comp);
            i += 2;
            continue;
        }

        // 2. NFD L + V (+ optional T)
        if let Some(l) = nfd_cho(c)
            && i + 1 < chars.len()
            && let Some(v) = nfd_jung(chars[i + 1].1)
        {
            let (t, step) = if i + 2 < chars.len()
                && let Some(t) = nfd_jong(chars[i + 2].1)
            {
                (t, 3)
            } else {
                (JONG_NONE, 2)
            };
            if let Some(comp) = compose_syllable(l, v, t) {
                map.push(byte_start);
                norm.push(comp);
                i += step;
                continue;
            }
        }

        // 3. Compatibility Jamo sequence: C + V (+ optional C1 (+ optional C2))
        if let Some(l) = compat_cho(c)
            && i + 1 < chars.len()
            && let Some(v) = compat_jung(chars[i + 1].1)
        {
            let mut step = 2;
            let mut t = JONG_NONE;
            if i + 2 < chars.len()
                && let Some(j1) = compat_jong(chars[i + 2].1)
            {
                let next_is_vowel = i + 3 < chars.len() && compat_jung(chars[i + 3].1).is_some();
                if !next_is_vowel {
                    // Check for 2-char complex coda if followed by non-vowel.
                    if i + 3 < chars.len()
                        && let Some(j2) = compat_jong(chars[i + 3].1)
                        && let Some(complex) = combine_compat_jong_pair(j1, j2)
                    {
                        let after_is_vowel =
                            i + 4 < chars.len() && compat_jung(chars[i + 4].1).is_some();
                        if !after_is_vowel {
                            t = complex;
                            step = 4;
                        } else {
                            t = j1;
                            step = 3;
                        }
                    } else {
                        t = j1;
                        step = 3;
                    }
                }
            }
            if let Some(comp) = compose_syllable(l, v, t) {
                map.push(byte_start);
                norm.push(comp);
                i += step;
                continue;
            }
        }

        map.push(byte_start);
        norm.push(c);
        i += 1;
    }
    map.push(raw.len());
    (norm, map)
}

pub(super) fn normalize(raw: &str) -> String {
    normalize_with_map(raw).0
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Syll {
    cho: u8,
    jung: u8,
    jong: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Unit {
    Syll(Syll),
    Other(char),
}

fn decompose(c: char) -> Option<Syll> {
    let code = c as u32;
    if !(HANGUL_BASE..=HANGUL_END).contains(&code) {
        return None;
    }
    let offset = code - HANGUL_BASE;
    let jong = (offset % 28) as u8;
    let jung = ((offset / 28) % 21) as u8;
    let cho = (offset / (21 * 28)) as u8;
    Some(Syll { cho, jung, jong })
}

fn push_hangul_str(out: &mut Vec<Unit>, s: &str) {
    for c in s.chars() {
        if let Some(sy) = decompose(c) {
            out.push(Unit::Syll(sy));
        } else {
            out.push(Unit::Other(c));
        }
    }
}

fn ascii_letter_ko(b: u8) -> &'static str {
    match b.to_ascii_uppercase() {
        b'A' => "에이",
        b'B' => "비",
        b'C' => "씨",
        b'D' => "디",
        b'E' => "이",
        b'F' => "에프",
        b'G' => "지",
        b'H' => "에이치",
        b'I' => "아이",
        b'J' => "제이",
        b'K' => "케이",
        b'L' => "엘",
        b'M' => "엠",
        b'N' => "엔",
        b'O' => "오",
        b'P' => "피",
        b'Q' => "큐",
        b'R' => "알",
        b'S' => "에스",
        b'T' => "티",
        b'U' => "유",
        b'V' => "브이",
        b'W' => "더블유",
        b'X' => "엑스",
        b'Y' => "와이",
        b'Z' => "제트",
        _ => "",
    }
}

fn digit_ko(b: u8) -> &'static str {
    match b {
        b'0' => "영",
        b'1' => "일",
        b'2' => "이",
        b'3' => "삼",
        b'4' => "사",
        b'5' => "오",
        b'6' => "육",
        b'7' => "칠",
        b'8' => "팔",
        b'9' => "구",
        _ => "",
    }
}

fn push_number_ko(out: &mut Vec<Unit>, digits: &str) {
    if digits == "0" {
        push_hangul_str(out, "영");
        return;
    }
    if digits.len() > 5 || digits.starts_with('0') {
        for b in digits.bytes() {
            push_hangul_str(out, digit_ko(b));
        }
        return;
    }
    let Ok(mut n) = digits.parse::<u32>() else {
        for b in digits.bytes() {
            push_hangul_str(out, digit_ko(b));
        }
        return;
    };
    for (unit_val, unit_str) in [(10000, "만"), (1000, "천"), (100, "백"), (10, "십")] {
        let q = n / unit_val;
        n %= unit_val;
        if q > 0 {
            if q > 1 {
                push_hangul_str(out, digit_ko(b'0' + q as u8));
            }
            push_hangul_str(out, unit_str);
        }
    }
    if n > 0 {
        push_hangul_str(out, digit_ko(b'0' + n as u8));
    }
}

fn text_to_units(s: &str) -> Vec<Unit> {
    let mut out = Vec::with_capacity(s.chars().count());
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if let Some(sy) = decompose(c) {
            out.push(Unit::Syll(sy));
            i += 1;
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_digit() {
                i += 1;
            }
            let num: String = chars[start..i].iter().collect();
            push_number_ko(&mut out, &num);
            continue;
        }
        if c.is_ascii_alphabetic() {
            push_hangul_str(&mut out, ascii_letter_ko(c as u8));
            i += 1;
            continue;
        }
        out.push(Unit::Other(c.to_ascii_lowercase()));
        i += 1;
    }
    out
}

fn jong_to_cho(jong: u8) -> Option<u8> {
    Some(match jong {
        JONG_G => CHO_G,
        JONG_GG => CHO_GG,
        JONG_N => CHO_N,
        JONG_D => CHO_D,
        JONG_R => CHO_R,
        JONG_M => CHO_M,
        JONG_B => CHO_B,
        JONG_S => CHO_S,
        JONG_SS => CHO_SS,
        JONG_J => CHO_J,
        JONG_CH => CHO_CH,
        JONG_K => CHO_K,
        JONG_T => CHO_T,
        JONG_P => CHO_P,
        JONG_H => CHO_H,
        _ => return None,
    })
}

fn split_complex_jong(jong: u8) -> Option<(u8, u8)> {
    Some(match jong {
        JONG_GS => (JONG_G, CHO_SS),
        JONG_NJ => (JONG_N, CHO_J),
        JONG_NH => (JONG_N, CHO_H),
        JONG_LG => (JONG_R, CHO_G),
        JONG_LM => (JONG_R, CHO_M),
        JONG_LB => (JONG_R, CHO_B),
        JONG_LS => (JONG_R, CHO_SS),
        JONG_LT => (JONG_R, CHO_T),
        JONG_LP => (JONG_R, CHO_P),
        JONG_LH => (JONG_R, CHO_H),
        JONG_BS => (JONG_B, CHO_SS),
        _ => return None,
    })
}

fn neutralize_jong(jong: u8) -> u8 {
    match jong {
        JONG_NONE => JONG_NONE,
        JONG_G | JONG_GG | JONG_GS | JONG_LG | JONG_K => JONG_G,
        JONG_N | JONG_NJ | JONG_NH => JONG_N,
        JONG_D | JONG_S | JONG_SS | JONG_J | JONG_CH | JONG_T | JONG_H => JONG_D,
        JONG_R | JONG_LB | JONG_LS | JONG_LT | JONG_LH => JONG_R,
        JONG_LM | JONG_M => JONG_M,
        JONG_LP | JONG_B | JONG_BS | JONG_P => JONG_B,
        JONG_NG => JONG_NG,
        _ => JONG_NONE,
    }
}

fn aspirate(cho: u8) -> Option<u8> {
    Some(match cho {
        CHO_G => CHO_K,
        CHO_D => CHO_T,
        CHO_B => CHO_P,
        CHO_J => CHO_CH,
        _ => return None,
    })
}

fn tensify(cho: u8) -> u8 {
    match cho {
        CHO_G => CHO_GG,
        CHO_D => CHO_DD,
        CHO_B => CHO_BB,
        CHO_S => CHO_SS,
        CHO_J => CHO_JJ,
        _ => cho,
    }
}

/// Apply standard Korean phonological rules on a single unit sequence.
/// `lg_as_r_mask` controls per-position handling of ㄺ + ㄱ: bit set => ㄹㄲ
/// (verbal stem reading, e.g. 읽고→일꼬); bit clear => ㄱㄲ (noun reading, e.g. 닭고기→닥꼬기).
fn apply_phonology_once(units: &mut [Unit], lg_as_r_mask: u8) {
    let n = units.len();
    if n == 0 {
        return;
    }

    // Track ㄺ + ㄱ positions for dual reading (Item 8), and 밟- before consonant (Std Pron. §10).
    let mut lg_idx = 0u8;
    for i in 0..n.saturating_sub(1) {
        let (Unit::Syll(mut cur), Unit::Syll(mut next)) = (units[i], units[i + 1]) else {
            continue;
        };

        if cur.jong == JONG_LG && next.cho == CHO_G {
            if lg_idx < 8 && (lg_as_r_mask & (1 << lg_idx)) != 0 {
                cur.jong = JONG_R;
                next.cho = CHO_GG;
                units[i] = Unit::Syll(cur);
                units[i + 1] = Unit::Syll(next);
            }
            lg_idx = lg_idx.saturating_add(1);
            continue;
        }

        // Standard Pronunciation §10 exception: 밟- before consonant is pronounced with ㅂ coda.
        if cur.cho == CHO_B
            && cur.jung == JUNG_A
            && cur.jong == JONG_LB
            && next.cho != CHO_IEUNG
            && next.cho != CHO_H
        {
            cur.jong = JONG_B;
            units[i] = Unit::Syll(cur);
            continue;
        }

        if next.cho == CHO_IEUNG {
            match cur.jong {
                JONG_NONE | JONG_NG => {}
                JONG_H => {
                    cur.jong = JONG_NONE;
                }
                JONG_NH => {
                    cur.jong = JONG_NONE;
                    next.cho = CHO_N;
                }
                JONG_LH => {
                    cur.jong = JONG_NONE;
                    next.cho = CHO_R;
                }
                JONG_D if next.jung == JUNG_I => {
                    cur.jong = JONG_NONE;
                    next.cho = CHO_J;
                }
                JONG_T if next.jung == JUNG_I => {
                    cur.jong = JONG_NONE;
                    next.cho = CHO_CH;
                }
                // ㄾ + 이 palatalization (e.g. 훑이다 → 훌치다).
                JONG_LT if next.jung == JUNG_I => {
                    cur.jong = JONG_R;
                    next.cho = CHO_CH;
                }
                j => {
                    if let Some((rem, moved)) = split_complex_jong(j) {
                        cur.jong = rem;
                        next.cho = moved;
                    } else if let Some(moved) = jong_to_cho(j) {
                        cur.jong = JONG_NONE;
                        next.cho = moved;
                    }
                }
            }
        } else if next.cho == CHO_H {
            match cur.jong {
                JONG_G | JONG_GG | JONG_K => {
                    cur.jong = JONG_NONE;
                    next.cho = CHO_K;
                }
                JONG_LG => {
                    cur.jong = JONG_R;
                    next.cho = CHO_K;
                }
                JONG_D | JONG_T | JONG_S | JONG_SS => {
                    cur.jong = JONG_NONE;
                    next.cho = CHO_T;
                }
                JONG_LT => {
                    cur.jong = JONG_R;
                    next.cho = CHO_T;
                }
                JONG_J | JONG_CH => {
                    cur.jong = JONG_NONE;
                    next.cho = CHO_CH;
                }
                JONG_NJ => {
                    cur.jong = JONG_N;
                    next.cho = CHO_CH;
                }
                JONG_B | JONG_P => {
                    cur.jong = JONG_NONE;
                    next.cho = CHO_P;
                }
                JONG_LB => {
                    cur.jong = JONG_R;
                    next.cho = CHO_P;
                }
                JONG_N | JONG_R | JONG_M => {
                    if let Some(moved) = jong_to_cho(cur.jong) {
                        cur.jong = JONG_NONE;
                        next.cho = moved;
                    }
                }
                JONG_NONE | JONG_NG => {
                    next.cho = CHO_IEUNG;
                }
                _ => {}
            }
        } else if matches!(cur.jong, JONG_H | JONG_NH | JONG_LH) {
            let rem = match cur.jong {
                JONG_NH => JONG_N,
                JONG_LH => JONG_R,
                _ => JONG_NONE,
            };
            if let Some(asp) = aspirate(next.cho) {
                cur.jong = rem;
                next.cho = asp;
            } else if next.cho == CHO_S {
                cur.jong = rem;
                next.cho = CHO_SS;
            } else if next.cho == CHO_N && cur.jong == JONG_H {
                cur.jong = JONG_N;
            }
        }

        units[i] = Unit::Syll(cur);
        units[i + 1] = Unit::Syll(next);
    }

    // Pass 2: coda neutralization.
    for unit in units.iter_mut() {
        if let Unit::Syll(sy) = unit {
            sy.jong = neutralize_jong(sy.jong);
        }
    }

    // Pass 3: nasalization (비음화).
    for i in 0..n.saturating_sub(1) {
        let (Unit::Syll(mut cur), Unit::Syll(mut next)) = (units[i], units[i + 1]) else {
            continue;
        };
        if matches!(next.cho, CHO_N | CHO_M) {
            cur.jong = match cur.jong {
                JONG_G => JONG_NG,
                JONG_D => JONG_N,
                JONG_B => JONG_M,
                other => other,
            };
        } else if next.cho == CHO_R {
            match cur.jong {
                JONG_M | JONG_NG => {
                    next.cho = CHO_N;
                }
                JONG_G => {
                    cur.jong = JONG_NG;
                    next.cho = CHO_N;
                }
                JONG_B => {
                    cur.jong = JONG_M;
                    next.cho = CHO_N;
                }
                JONG_D => {
                    cur.jong = JONG_N;
                    next.cho = CHO_N;
                }
                _ => {}
            }
        }
        units[i] = Unit::Syll(cur);
        units[i + 1] = Unit::Syll(next);
    }

    // Pass 4: liquidization (유음화).
    for i in 0..n.saturating_sub(1) {
        let (Unit::Syll(mut cur), Unit::Syll(mut next)) = (units[i], units[i + 1]) else {
            continue;
        };
        if cur.jong == JONG_N && next.cho == CHO_R {
            cur.jong = JONG_R;
        } else if cur.jong == JONG_R && next.cho == CHO_N {
            next.cho = CHO_R;
        }
        units[i] = Unit::Syll(cur);
        units[i + 1] = Unit::Syll(next);
    }

    // Pass 5: post-obstruent tensification (경음화).
    for i in 0..n.saturating_sub(1) {
        let (Unit::Syll(cur), Unit::Syll(mut next)) = (units[i], units[i + 1]) else {
            continue;
        };
        if matches!(cur.jong, JONG_G | JONG_D | JONG_B) {
            next.cho = tensify(next.cho);
        }
        units[i + 1] = Unit::Syll(next);
    }
}

/// Produce phonological unit variants (multiple when ㄺ + ㄱ appears).
fn phonemize_unit_variants(s: &str) -> (Vec<Vec<Unit>>, usize) {
    let base = text_to_units(s);
    let lg_count = base
        .windows(2)
        .filter(|w| {
            matches!(
                w,
                [Unit::Syll(a), Unit::Syll(b)] if a.jong == JONG_LG && b.cho == CHO_G
            )
        })
        .count()
        .min(2);
    let num_masks = 1u8 << lg_count;
    let mut unit_variants: Vec<Vec<Unit>> = Vec::with_capacity(num_masks as usize);
    let mut syllables = 0usize;
    for mask in 0..num_masks {
        let mut copy = base.clone();
        apply_phonology_once(&mut copy, mask);
        syllables = copy.len();
        if !copy.is_empty() && !unit_variants.contains(&copy) {
            unit_variants.push(copy);
        }
    }
    (unit_variants, syllables)
}

fn bounded_distance_phones(a: &[Phone], b: &[Phone], limit: f64, row: &mut Vec<f64>) -> f64 {
    row.resize(b.len() + 1, 0.0);
    row[0] = 0.0;
    for (j, &y) in b.iter().enumerate() {
        row[j + 1] = row[j] + gap_cost(y);
    }
    for &x in a {
        let mut prev = row[0];
        let gx = gap_cost(x);
        row[0] += gx;
        let mut least = row[0];
        for (j, &y) in b.iter().enumerate() {
            let d = (prev + sub_cost(x, y))
                .min(row[j + 1] + gx)
                .min(row[j] + gap_cost(y));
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Phone {
    Onset(u8),
    Vowel(u8),
    Coda(u8),
    Other(char),
}

fn units_to_phones(units: &[Unit]) -> (Vec<Phone>, usize) {
    let mut phones = Vec::with_capacity(units.len() * 3);
    let mut syllables = 0;
    for &u in units {
        match u {
            Unit::Syll(sy) => {
                syllables += 1;
                if sy.cho != CHO_IEUNG {
                    phones.push(Phone::Onset(sy.cho));
                }
                phones.push(Phone::Vowel(sy.jung));
                if sy.jong != JONG_NONE {
                    phones.push(Phone::Coda(sy.jong));
                }
            }
            Unit::Other(c) => {
                syllables += 1;
                phones.push(Phone::Other(c));
            }
        }
    }
    (phones, syllables)
}

fn onset_group(c: u8) -> u8 {
    match c {
        CHO_G | CHO_GG | CHO_K => 1,
        CHO_D | CHO_DD | CHO_T => 2,
        CHO_B | CHO_BB | CHO_P => 3,
        CHO_J | CHO_JJ | CHO_CH => 4,
        CHO_S | CHO_SS => 5,
        CHO_N => 6,
        CHO_R => 7,
        CHO_M => 8,
        CHO_H => 9,
        _ => 0,
    }
}

fn onset_cost(a: u8, b: u8) -> f64 {
    if a == b {
        return 0.0;
    }
    let ga = onset_group(a);
    let gb = onset_group(b);
    if ga == gb {
        return 0.25;
    }
    if matches!((a, b), (CHO_R, CHO_N) | (CHO_N, CHO_R)) {
        return 0.30;
    }
    if matches!((ga, gb), (2, 4) | (4, 2) | (5, 4) | (4, 5)) {
        return 0.45;
    }
    if matches!((a, b), (CHO_N, CHO_M) | (CHO_M, CHO_N)) {
        return 0.45;
    }
    if a == CHO_H || b == CHO_H {
        return 0.60;
    }
    0.85
}

fn vowel_cost(a: u8, b: u8) -> f64 {
    if a == b {
        return 0.0;
    }
    if matches!(
        (a, b),
        (JUNG_AE, JUNG_E)
            | (JUNG_E, JUNG_AE)
            | (JUNG_YAE, JUNG_YE)
            | (JUNG_YE, JUNG_YAE)
            | (JUNG_WAE, JUNG_WE)
            | (JUNG_WE, JUNG_WAE)
            | (JUNG_WAE, JUNG_OE)
            | (JUNG_OE, JUNG_WAE)
            | (JUNG_WE, JUNG_OE)
            | (JUNG_OE, JUNG_WE)
    ) {
        return 0.10;
    }
    let back = |v: u8| matches!(v, JUNG_O | JUNG_EO | JUNG_U | JUNG_EU);
    if back(a) && back(b) {
        return 0.30;
    }
    let close = matches!(
        (a, b),
        (JUNG_A, JUNG_YA)
            | (JUNG_YA, JUNG_A)
            | (JUNG_EO, JUNG_YEO)
            | (JUNG_YEO, JUNG_EO)
            | (JUNG_O, JUNG_YO)
            | (JUNG_YO, JUNG_O)
            | (JUNG_U, JUNG_YU)
            | (JUNG_YU, JUNG_U)
            | (JUNG_AE, JUNG_YAE)
            | (JUNG_YAE, JUNG_AE)
            | (JUNG_E, JUNG_YE)
            | (JUNG_YE, JUNG_E)
            | (JUNG_UI, JUNG_I)
            | (JUNG_I, JUNG_UI)
            | (JUNG_UI, JUNG_EU)
            | (JUNG_EU, JUNG_UI)
            | (JUNG_WI, JUNG_UI)
            | (JUNG_UI, JUNG_WI)
            | (JUNG_WI, JUNG_I)
            | (JUNG_I, JUNG_WI)
            | (JUNG_WI, JUNG_U)
            | (JUNG_U, JUNG_WI)
            | (JUNG_WA, JUNG_A)
            | (JUNG_A, JUNG_WA)
            | (JUNG_WA, JUNG_O)
            | (JUNG_O, JUNG_WA)
            | (JUNG_WO, JUNG_EO)
            | (JUNG_EO, JUNG_WO)
            | (JUNG_WO, JUNG_U)
            | (JUNG_U, JUNG_WO)
            | (JUNG_A, JUNG_EO)
            | (JUNG_EO, JUNG_A)
            | (JUNG_AE, JUNG_A)
            | (JUNG_A, JUNG_AE)
            | (JUNG_E, JUNG_EO)
            | (JUNG_EO, JUNG_E)
            | (JUNG_E, JUNG_I)
            | (JUNG_I, JUNG_E)
            | (JUNG_YU, JUNG_UI)
            | (JUNG_UI, JUNG_YU)
            | (JUNG_I, JUNG_EU)
            | (JUNG_EU, JUNG_I)
    );
    if close {
        return 0.35;
    }
    0.55
}

fn coda_cost(a: u8, b: u8) -> f64 {
    if a == b {
        return 0.0;
    }
    if matches!((a, b), (JONG_N, JONG_NG) | (JONG_NG, JONG_N)) {
        return 0.25;
    }
    if matches!((a, b), (JONG_R, JONG_N) | (JONG_N, JONG_R)) {
        return 0.30;
    }
    if matches!(
        (a, b),
        (JONG_M, JONG_N) | (JONG_N, JONG_M) | (JONG_M, JONG_NG) | (JONG_NG, JONG_M)
    ) {
        return 0.35;
    }
    let stop = |j: u8| matches!(j, JONG_G | JONG_D | JONG_B);
    if stop(a) && stop(b) {
        return 0.40;
    }
    0.65
}

const PHONES: usize = 19 + 21 + 28;
impl Phone {
    fn id(self) -> usize {
        match self {
            Self::Onset(i) => i as usize,
            Self::Vowel(i) => 19 + i as usize,
            Self::Coda(i) => 40 + i as usize,
            Self::Other(_) => PHONES,
        }
    }
}
static SUBSTITUTIONS: std::sync::LazyLock<[[f64; PHONES]; PHONES]> =
    std::sync::LazyLock::new(|| {
        let phones = (0..19)
            .map(Phone::Onset)
            .chain((0..21).map(Phone::Vowel))
            .chain((0..28).map(Phone::Coda));
        let mut table = [[0.; PHONES]; PHONES];
        for y in phones.clone() {
            for x in phones.clone() {
                table[y.id()][x.id()] = substitution(x, y);
            }
        }
        table
    });

fn sub_cost(a: Phone, b: Phone) -> f64 {
    SUBSTITUTIONS
        .get(b.id())
        .and_then(|r| r.get(a.id()))
        .copied()
        .unwrap_or_else(|| substitution(a, b))
}

fn substitution(a: Phone, b: Phone) -> f64 {
    match (a, b) {
        (Phone::Onset(x), Phone::Onset(y)) => onset_cost(x, y),
        (Phone::Vowel(x), Phone::Vowel(y)) => vowel_cost(x, y),
        (Phone::Coda(x), Phone::Coda(y)) => coda_cost(x, y),
        (Phone::Onset(x), Phone::Coda(y)) | (Phone::Coda(y), Phone::Onset(x)) => {
            if jong_to_cho(y) == Some(x) {
                0.20
            } else if let Some(yc) = jong_to_cho(y) {
                (onset_cost(x, yc) + 0.15).min(0.9)
            } else {
                0.85
            }
        }
        (Phone::Other(x), Phone::Other(y)) => {
            if x == y {
                0.0
            } else {
                1.0
            }
        }
        (Phone::Vowel(_), _) | (_, Phone::Vowel(_)) => 1.2,
        _ => 1.0,
    }
}

fn gap_cost(p: Phone) -> f64 {
    match p {
        Phone::Coda(_) => 0.35,
        Phone::Onset(CHO_H) => 0.45,
        Phone::Vowel(_) => 0.70,
        Phone::Onset(_) => 0.90,
        Phone::Other(_) => 1.0,
    }
}

fn tolerance_for(syllables: usize, multi_word: bool) -> Option<f64> {
    let base: f64 = match syllables {
        0..=1 => return None,
        2 => 0.08,
        3 => 0.14,
        4 => 0.16,
        _ => 0.18,
    };
    if multi_word {
        if syllables < 4 {
            None
        } else {
            Some((base * 0.5).min(0.08))
        }
    } else {
        Some(base)
    }
}

#[derive(Clone, Debug)]
struct Target {
    unit_variants: Vec<Vec<Unit>>,
    variants: Vec<Vec<Phone>>,
    syllables: usize,
    no_space: String,
    chars: Vec<char>,
}

impl Target {
    fn from_str(s: &str) -> Self {
        let norm = normalize(s);
        let no_space: String = norm.chars().filter(|c| !c.is_whitespace()).collect();
        let chars: Vec<char> = no_space.chars().collect();
        let (unit_variants, syllables) = phonemize_unit_variants(&norm);
        let mut variants = Vec::with_capacity(unit_variants.len());
        for uv in &unit_variants {
            let (phones, _) = units_to_phones(uv);
            if !phones.is_empty() && !variants.contains(&phones) {
                variants.push(phones);
            }
        }
        Self {
            unit_variants,
            variants,
            syllables,
            no_space,
            chars,
        }
    }
}

/// Rules 1, 3, 5 for Korean:
/// - Rule 3: If the window ends in a valid particle and stripping it yields a
///   literal prefix of the target term (e.g. 일본에 -> 일본어, 한국은 -> 한국인,
///   아이의 -> 아이유), reject.
/// - Rule 1 & 5: If the window and target share a literal prefix or suffix
///   (at least 1 Hangul syllable), evaluate the differing residual segment on
///   its own length-appropriate tolerance using context-applied phonological units.
fn residual_ok(sample: &Target, target: &Target, row: &mut Vec<f64>) -> bool {
    if sample.no_space == target.no_space {
        return true;
    }

    // Rule 3: Trailing particle whose stem is a literal prefix of the target.
    for &(p, rule) in particles(&sample.no_space) {
        if let Some(stem) = sample.no_space.strip_suffix(p)
            && !stem.is_empty()
            && let Some(prev_char) = stem.chars().next_back()
            && batchim_matches(prev_char, rule)
            && target.no_space.starts_with(stem)
        {
            return false;
        }
    }

    // Rule 1: Shared literal prefix / suffix (at least 1 Hangul syllable).
    // Only applies when character count equals unit count (pure Hangul/1-to-1 units).
    if sample.chars.len() != sample.syllables || target.chars.len() != target.syllables {
        return true;
    }
    let sn = sample.chars.len();
    let tn = target.chars.len();
    let min_n = sn.min(tn);
    let mut pre = 0;
    while pre < min_n && sample.chars[pre] == target.chars[pre] {
        pre += 1;
    }
    let mut suf = 0;
    while pre + suf < min_n && sample.chars[sn - 1 - suf] == target.chars[tn - 1 - suf] {
        suf += 1;
    }
    let shared_has_hangul = sample.chars[..pre]
        .iter()
        .chain(&sample.chars[sn - suf..])
        .any(|&c| is_hangul_syllable(c));
    if !shared_has_hangul || (pre == 0 && suf == 0) {
        return true;
    }
    let s_rem_end = sn - suf;
    let t_rem_end = tn - suf;
    let rem_syll = (s_rem_end - pre).max(t_rem_end - pre);
    if rem_syll == 0 {
        return true;
    }

    for su in &sample.unit_variants {
        if su.len() != sn {
            continue;
        }
        let (sp, _) = units_to_phones(&su[pre..s_rem_end]);
        for tu in &target.unit_variants {
            if tu.len() != tn {
                continue;
            }
            let (tp, _) = units_to_phones(&tu[pre..t_rem_end]);
            let denom = sp.len().max(tp.len());
            if denom == 0 {
                continue;
            }
            let tol = match rem_syll {
                1 => match denom {
                    0..=1 => 0.10,
                    2 => 0.18,
                    _ => 0.27,
                },
                2 => 0.08,
                3 => 0.14,
                4 => 0.16,
                _ => 0.18,
            };
            let limit = tol * denom as f64 + 1e-9;
            if bounded_distance_phones(&sp, &tp, limit, row) <= limit {
                return true;
            }
        }
    }
    false
}

pub struct Sound {
    targets: Vec<Target>,
}

impl Sound {
    pub fn new(alias: &str, readings: &[String]) -> Self {
        let sources: Vec<&str> = if readings.is_empty() {
            vec![alias]
        } else {
            readings
                .iter()
                .map(String::as_str)
                .filter(|s| !s.is_empty())
                .collect()
        };
        let targets: Vec<Target> = sources
            .into_iter()
            .map(Target::from_str)
            .filter(|t| !t.variants.is_empty())
            .collect();
        Self { targets }
    }
}

struct TrieNode {
    phone: Option<Phone>,
    children: Vec<usize>,
    min_len: usize,
    max_len: usize,
    entries: Vec<(usize, usize)>, // (item_idx, phone_len)
}

impl TrieNode {
    fn new(phone: Option<Phone>) -> Self {
        Self {
            phone,
            children: Vec::new(),
            min_len: usize::MAX,
            max_len: 0,
            entries: Vec::new(),
        }
    }
}

struct SyllBucket {
    nodes: Vec<TrieNode>,
}

impl SyllBucket {
    fn new() -> Self {
        Self {
            nodes: vec![TrieNode::new(None)],
        }
    }

    fn insert(&mut self, phones: &[Phone], item_idx: usize) {
        let plen = phones.len();
        let mut cur = 0usize;
        let mut path = Vec::with_capacity(plen + 1);
        path.push(cur);
        for &p in phones {
            let next = self.nodes[cur]
                .children
                .iter()
                .copied()
                .find(|&c| self.nodes[c].phone == Some(p));
            cur = match next {
                Some(id) => id,
                None => {
                    let id = self.nodes.len();
                    self.nodes.push(TrieNode::new(Some(p)));
                    self.nodes[cur].children.push(id);
                    id
                }
            };
            path.push(cur);
        }
        self.nodes[cur].entries.push((item_idx, plen));
        for nid in path {
            let n = &mut self.nodes[nid];
            n.min_len = n.min_len.min(plen);
            n.max_len = n.max_len.max(plen);
        }
    }

    fn search(
        &self,
        sample: &[Phone],
        tolerance: f64,
        allowed: &[bool],
        items: &[Item],
        dp_stack: &mut Vec<Vec<f64>>,
        out: &mut Vec<(usize, f64)>,
    ) {
        let slen = sample.len();
        if slen == 0 {
            return;
        }
        if dp_stack.is_empty() {
            dp_stack.push(Vec::new());
        }
        let row0 = &mut dp_stack[0];
        row0.resize(slen + 1, 0.0);
        row0[0] = 0.0;
        for (j, &s) in sample.iter().enumerate() {
            row0[j + 1] = row0[j] + gap_cost(s);
        }
        for &child in &self.nodes[0].children {
            self.dfs(
                child, 1, sample, slen, tolerance, allowed, items, dp_stack, out,
            );
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn dfs(
        &self,
        node_id: usize,
        depth: usize,
        sample: &[Phone],
        slen: usize,
        tolerance: f64,
        allowed: &[bool],
        items: &[Item],
        dp_stack: &mut Vec<Vec<f64>>,
        out: &mut Vec<(usize, f64)>,
    ) {
        let node = &self.nodes[node_id];
        let sub_limit = tolerance * slen.max(node.max_len) as f64 + 1e-9;
        let min_diff = if slen < node.min_len {
            node.min_len - slen
        } else {
            slen.saturating_sub(node.max_len)
        };
        if min_diff as f64 * 0.35 > sub_limit {
            return;
        }

        let Some(tp) = node.phone else {
            return;
        };
        if dp_stack.len() <= depth {
            dp_stack.push(vec![0.0; slen + 1]);
        }
        let (left_slice, right_slice) = dp_stack.split_at_mut(depth);
        let prev_row = &left_slice[depth - 1];
        let cur_row = &mut right_slice[0];
        cur_row.resize(slen + 1, 0.0);

        let gt = gap_cost(tp);
        cur_row[0] = prev_row[0] + gt;
        let mut least = cur_row[0];
        for (j, &s) in sample.iter().enumerate() {
            let d = (prev_row[j] + sub_cost(s, tp))
                .min(prev_row[j + 1] + gt)
                .min(cur_row[j] + gap_cost(s));
            cur_row[j + 1] = d;
            least = least.min(d);
        }
        if least > sub_limit {
            return;
        }

        if !node.entries.is_empty() {
            let dist = cur_row[slen];
            for &(item_idx, plen) in &node.entries {
                let item = &items[item_idx];
                if !allowed[item.id] {
                    continue;
                }
                let denom = slen.max(plen) as f64;
                let limit = tolerance * denom + 1e-9;
                if dist <= limit {
                    out.push((item_idx, dist / denom));
                }
            }
        }

        for &child in &node.children {
            self.dfs(
                child,
                depth + 1,
                sample,
                slen,
                tolerance,
                allowed,
                items,
                dp_stack,
                out,
            );
        }
    }
}

/// Indexed Korean matcher: syllable-bucketed Prefix-Sharing Phone Trie, plus
/// O(1) exact lookups for 2–3 syllable spaced matches and pure-ASCII acronyms.
pub struct Index {
    buckets: HashMap<usize, SyllBucket>,
    exact_no_space: HashMap<String, Vec<usize>>,
    exact_phones: HashMap<(usize, Vec<Phone>), Vec<usize>>,
    pub max_syllables: usize,
}

impl Index {
    pub fn build(items: &[Item]) -> Self {
        let mut buckets: HashMap<usize, SyllBucket> = HashMap::new();
        let mut exact_no_space: HashMap<String, Vec<usize>> = HashMap::new();
        let mut exact_phones: HashMap<(usize, Vec<Phone>), Vec<usize>> = HashMap::new();
        let mut max_syllables = 0usize;

        for (item_idx, item) in items.iter().enumerate() {
            let crate::Sound::Ko(sound) = &item.sound else {
                continue;
            };
            for target in &sound.targets {
                if target.syllables < 2 {
                    continue;
                }
                max_syllables = max_syllables.max(target.syllables);
                let bucket = buckets
                    .entry(target.syllables)
                    .or_insert_with(SyllBucket::new);
                for phones in &target.variants {
                    bucket.insert(phones, item_idx);
                    exact_phones
                        .entry((target.syllables, phones.clone()))
                        .or_default()
                        .push(item_idx);
                }
                if !target.no_space.is_empty() {
                    exact_no_space
                        .entry(target.no_space.clone())
                        .or_default()
                        .push(item_idx);
                }
            }
        }

        Self {
            buckets,
            exact_no_space,
            exact_phones,
            max_syllables,
        }
    }
}

pub fn expand(_term: &str, _cfg: &mut Config) -> Result<()> {
    Ok(())
}

pub(super) struct Eojeol {
    pub start: usize,
    pub end: usize,
    pub join_prev: bool,
}

fn is_ko_punct(c: char) -> bool {
    if matches!(c, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}') {
        return true;
    }
    if c.is_ascii_punctuation() {
        return true;
    }
    matches!(
        c,
        '。' | '、'
            | '，'
            | '．'
            | '！'
            | '？'
            | '「'
            | '」'
            | '『'
            | '』'
            | '（'
            | '）'
            | '【'
            | '】'
            | '《'
            | '》'
            | '〈'
            | '〉'
            | '・'
            | '…'
            | '—'
            | '–'
            | '～'
            | '：'
            | '；'
            | '“'
            | '”'
            | '‘'
            | '’'
    )
}

fn is_ko_space(c: char) -> bool {
    c.is_whitespace() && !matches!(c, '\n' | '\r' | '\u{85}' | '\u{2028}' | '\u{2029}')
}

fn is_ko_boundary(c: char) -> bool {
    is_ko_space(c) || is_ko_punct(c)
}

pub(super) fn eojeols(text: &str) -> Vec<Eojeol> {
    let mut out = Vec::new();
    let mut start: Option<usize> = None;
    let mut saw_punct = true;
    for (i, c) in text.chars().chain(['\n']).enumerate() {
        if is_ko_punct(c) {
            if let Some(s) = start.take() {
                out.push(Eojeol {
                    start: s,
                    end: i,
                    join_prev: !saw_punct,
                });
            }
            saw_punct = true;
        } else if is_ko_space(c) {
            if let Some(s) = start.take() {
                out.push(Eojeol {
                    start: s,
                    end: i,
                    join_prev: !saw_punct,
                });
                saw_punct = false;
            }
        } else if start.is_none() {
            start = Some(i);
        }
    }
    out
}

fn particles(s: &str) -> &'static [(&'static str, Batchim)] {
    type Endings = HashMap<char, Vec<(&'static str, Batchim)>>;
    static ENDINGS: std::sync::LazyLock<Endings> = std::sync::LazyLock::new(|| {
        let mut endings = Endings::new();
        // Keep the original suffix order when several cuts are possible.
        for &(suffix, rule) in PARTICLES {
            endings
                .entry(suffix.chars().next_back().unwrap())
                .or_default()
                .push((suffix, rule));
        }
        endings
    });
    s.chars()
        .next_back()
        .and_then(|c| ENDINGS.get(&c))
        .map_or(&[], Vec::as_slice)
}

fn batchim_matches(prev: char, rule: Batchim) -> bool {
    let Some(sy) = decompose(prev) else {
        return true;
    };
    match rule {
        Batchim::Any => true,
        Batchim::Coda => sy.jong != JONG_NONE,
        Batchim::NoCoda => sy.jong == JONG_NONE,
        Batchim::NoCodaOrR => (sy.jong == JONG_NONE || sy.jong == JONG_R) && prev != '으',
        Batchim::CodaNotR => sy.jong != JONG_NONE && sy.jong != JONG_R,
    }
}

pub(super) fn candidate_ends(text: &str, b: &[usize], start: usize, eojeol: &Eojeol) -> Vec<usize> {
    let mut ends = vec![eojeol.end];
    let slice = &text[b[eojeol.start]..b[eojeol.end]];
    for &(p, rule) in particles(slice) {
        if let Some(stem) = slice.strip_suffix(p) {
            let Some(prev_char) = stem.chars().next_back() else {
                continue;
            };
            if !batchim_matches(prev_char, rule) {
                continue;
            }
            let p_chars = p.chars().count();
            let cut = eojeol.end - p_chars;
            if cut > start && cut > eojeol.start && !ends.contains(&cut) {
                ends.push(cut);
            }
        }
    }
    for i in 0..ends.len() {
        let stem = &text[b[eojeol.start]..b[ends[i]]];
        for title in HONORIFICS {
            if stem.ends_with(title) {
                let cut = ends[i] - title.chars().count();
                if cut > start && cut > eojeol.start && !ends.contains(&cut) {
                    ends.push(cut);
                }
            }
        }
    }
    ends
}

/// Item 9: Korean literal aliases and `convert` may contain punctuation (e.g.
/// `K-Bank`, `K.Bank`). Both sides must sit at eojeol boundaries (whitespace,
/// punctuation, or text edges), OR the right side may be followed immediately
/// by a valid Korean nominal particle ending at an eojeol boundary.
pub(super) fn valid_literal_span(text: &str, b: &[usize], start: usize, end: usize) -> bool {
    if start >= end || end >= b.len() {
        return false;
    }
    let left = &text[..b[start]];
    if let Some(prev) = left.chars().next_back()
        && !is_ko_boundary(prev)
    {
        return false;
    }
    let right = &text[b[end]..];
    let Some(next) = right.chars().next() else {
        return true;
    };
    if is_ko_boundary(next) {
        return true;
    }
    // Check if the remaining suffix up to the next space/punctuation is a valid particle.
    let tail_len = right
        .char_indices()
        .find_map(|(idx, c)| is_ko_boundary(c).then_some(idx))
        .unwrap_or(right.len());
    let tail = &right[..tail_len];
    let Some(prev_char) = text[b[start]..b[end]].chars().next_back() else {
        return false;
    };
    let particle = |prev: char, tail: &str| {
        PARTICLES
            .iter()
            .any(|&(p, rule)| p == tail && batchim_matches(prev, rule))
    };
    particle(prev_char, tail)
        || HONORIFICS.iter().any(|title| {
            tail.strip_prefix(title).is_some_and(|rest| {
                rest.is_empty()
                    || title
                        .chars()
                        .next_back()
                        .is_some_and(|last| particle(last, rest))
            })
        })
}

#[allow(clippy::too_many_arguments)]
pub(super) fn fuzzy(
    scan: &mut Scan,
    norm_text: &str,
    norm_b: &[usize],
    norm_busy: &[bool],
    orig_pos: &[usize],
    items: &[Item],
    index: &Index,
    words: &[Eojeol],
) -> Result<()> {
    if index.max_syllables == 0 || words.is_empty() {
        return Ok(());
    }
    let max_syll = index.max_syllables;
    let mut dp_stack: Vec<Vec<f64>> = Vec::with_capacity(max_syll * 3 + 4);
    let mut hits: Vec<(usize, f64)> = Vec::new();
    let mut res_row: Vec<f64> = Vec::new();
    let mut no_space_buf = String::new();

    for (i, first) in words.iter().enumerate() {
        let start = first.start;
        for (j, word) in words.iter().enumerate().skip(i) {
            if j > i && !word.join_prev {
                break;
            }
            if word.end - start > max_syll + 6 {
                break;
            }
            let multi_word = j > i;
            for end in candidate_ends(norm_text, norm_b, start, word) {
                if norm_busy[start..end].contains(&true) {
                    continue;
                }
                let raw = &norm_text[norm_b[start]..norm_b[end]];
                let has_hangul = raw.chars().any(is_hangul_syllable);

                // Item 11: Classify non-Hangul windows.
                let pure_acronym = if !has_hangul {
                    if multi_word {
                        continue;
                    }
                    let mut all_upper = true;
                    let mut any_char = false;
                    for c in raw.chars() {
                        any_char = true;
                        if !c.is_ascii_uppercase() {
                            all_upper = false;
                            break;
                        }
                    }
                    // Pure digits or non-acronym Latin words are never replaced.
                    if !any_char || !all_upper {
                        continue;
                    }
                    true
                } else {
                    false
                };

                let sample = Target::from_str(raw);
                if sample.syllables < 2 || sample.syllables > max_syll {
                    continue;
                }

                let orig_start = orig_pos[start];
                let orig_end = orig_pos[end];

                // Item 11: Pure ASCII acronyms only match when spoken Korean phones are identical.
                if pure_acronym {
                    for phones in &sample.variants {
                        if let Some(cands) =
                            index.exact_phones.get(&(sample.syllables, phones.clone()))
                        {
                            for &item_idx in cands {
                                let item = &items[item_idx];
                                if scan.allowed[item.id] {
                                    scan.add(item, orig_start, orig_end, 0.0);
                                }
                            }
                        }
                    }
                    continue;
                }

                // Item 11: Spaced 2-3 syllable terms only match when characters ignoring spaces are identical.
                if multi_word && sample.syllables <= 3 {
                    no_space_buf.clear();
                    no_space_buf.extend(raw.chars().filter(|c| !c.is_whitespace()));
                    if let Some(cands) = index.exact_no_space.get(&no_space_buf) {
                        for &item_idx in cands {
                            let item = &items[item_idx];
                            if scan.allowed[item.id] {
                                scan.add(item, orig_start, orig_end, 0.0);
                            }
                        }
                    }
                    continue;
                }

                let Some(tolerance) = tolerance_for(sample.syllables, multi_word) else {
                    continue;
                };
                let Some(bucket) = index.buckets.get(&sample.syllables) else {
                    continue;
                };
                for phones in &sample.variants {
                    hits.clear();
                    bucket.search(
                        phones,
                        tolerance,
                        &scan.allowed,
                        items,
                        &mut dp_stack,
                        &mut hits,
                    );
                    for &(item_idx, err) in &hits {
                        let item = &items[item_idx];
                        if let crate::Sound::Ko(sound) = &item.sound
                            && !sound
                                .targets
                                .iter()
                                .any(|t| residual_ok(&sample, t, &mut res_row))
                        {
                            continue;
                        }
                        scan.add(item, orig_start, orig_end, err);
                    }
                }
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cached_costs_cover_all_jamo_and_literal_fallback() {
        let phones = (0..19)
            .map(Phone::Onset)
            .chain((0..21).map(Phone::Vowel))
            .chain((0..28).map(Phone::Coda))
            .chain([Phone::Other('a'), Phone::Other('中')]);
        for x in phones.clone() {
            for y in phones.clone() {
                assert_eq!(sub_cost(x, y), substitution(x, y));
            }
        }
    }

    fn variants_of(s: &str) -> Vec<Vec<Phone>> {
        Target::from_str(s).variants
    }

    fn phones_of(s: &str) -> Vec<Phone> {
        Target::from_str(s).variants.into_iter().next().unwrap()
    }

    #[test]
    fn phonological_rules() {
        // Liaison: 한국어 → 한구거
        assert_eq!(phones_of("한국어"), phones_of("한구거"));
        // Nasalization: 국물 → 궁물, 강남력 → 강남녁
        assert_eq!(phones_of("국물"), phones_of("궁물"));
        assert_eq!(phones_of("강남력"), phones_of("강남녁"));
        // Liquidization: 신라 → 실라, 설날 → 설랄
        assert_eq!(phones_of("신라"), phones_of("실라"));
        assert_eq!(phones_of("설날"), phones_of("설랄"));
        // ㅎ weakening & aspiration: 좋아 → 조아, 국화 → 구콰, 손흥민 → 소능민
        assert_eq!(phones_of("좋아"), phones_of("조아"));
        assert_eq!(phones_of("국화"), phones_of("구콰"));
        assert_eq!(phones_of("손흥민"), phones_of("소능민"));
        // Tensification: 국밥 → 국빱
        assert_eq!(phones_of("국밥"), phones_of("국빱"));
        // Coda neutralization: 빛 → 빋, 부엌 → 부억
        assert_eq!(phones_of("빛"), phones_of("빋"));
        assert_eq!(phones_of("부엌"), phones_of("부억"));
        // English letters and digits
        assert_eq!(phones_of("NC소프트"), phones_of("엔씨소프트"));
        assert_eq!(phones_of("2정제"), phones_of("이정제"));
        // Spaces ignored inside term
        assert_eq!(phones_of("오징어 게임"), phones_of("오징어게임"));
        assert_eq!(phones_of("배달의 민족"), phones_of("배달의민족"));
        // Item 8: ㄺ + ㄱ produces both ㄹㄲ (읽고→일꼬) and ㄱㄲ (닭고기→닥꼬기)
        let ilg_go = variants_of("읽고");
        assert!(ilg_go.contains(&phones_of("일꼬")));
        assert!(ilg_go.contains(&phones_of("익꼬")));
        let dak = variants_of("닭고기");
        assert!(dak.contains(&phones_of("닥꼬기")));
        assert!(dak.contains(&phones_of("달꼬기")));
        // Item 8: ㄼ, ㄾ, ㅀ, ㄶ, ㅄ
        assert_eq!(phones_of("밟다"), phones_of("밥따"));
        assert_eq!(phones_of("넓다"), phones_of("널다"));
        assert_eq!(phones_of("훑이다"), phones_of("훌치다"));
        assert_eq!(phones_of("싫다"), phones_of("실타"));
        assert_eq!(phones_of("많아"), phones_of("마나"));
        assert_eq!(phones_of("값이"), phones_of("갑씨"));
        assert_eq!(phones_of("없는"), phones_of("엄는"));
    }

    #[test]
    fn nfd_and_compat_jamo_normalization() {
        let nfd = "\u{110B}\u{1175}\u{110C}\u{1165}\u{11BC}\u{110C}\u{1166}";
        let (norm, map) = normalize_with_map(nfd);
        assert_eq!(norm, "이정제");
        assert_eq!(map.len(), 4);
        assert_eq!(map[0], 0);
        assert_eq!(map[3], nfd.len());

        let compat = "ㅇㅣㅈㅓㅇㅈㅔ";
        let (norm2, map2) = normalize_with_map(compat);
        assert_eq!(norm2, "이정제");
        assert_eq!(map2.len(), 4);
        assert_eq!(map2[0], 0);
        assert_eq!(map2[3], compat.len());
    }

    #[test]
    fn literal_span_with_punctuation_and_particles() {
        let text = "K-Bank, K.Bank. K-Bank는 K.Bank는 xK-Bank K-Banks";
        let b = boundaries(text);
        assert!(valid_literal_span(text, &b, 0, 6)); // K-Bank,
        assert!(valid_literal_span(text, &b, 8, 14)); // K.Bank.
        assert!(valid_literal_span(text, &b, 16, 22)); // K-Bank는
        assert!(valid_literal_span(text, &b, 24, 30)); // K.Bank는
        assert!(!valid_literal_span(text, &b, 33, 39)); // xK-Bank
        assert!(!valid_literal_span(text, &b, 40, 46)); // K-Banks
    }
}
