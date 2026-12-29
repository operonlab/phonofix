use super::*;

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

// Common Korean nominal particles (조사) and copula endings with batchim constraints.
#[derive(Clone, Copy)]
enum Batchim {
    Any,
    Coda,      // requires preceding syllable to have a coda (받침)
    NoCoda,    // requires preceding syllable to have no coda
    NoCodaOrR, // 로-series: no coda or ㄹ coda
    CodaNotR,  // 으로-series: coda other than ㄹ
}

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
    // Returns (remaining_jong, moved_cho) for liaison before ㅇ.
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

/// Apply standard Korean phonological rules in order:
/// 1. Liaison (연음), palatalization (구개음화), aspiration (거센소리되기), ㅎ weakening (ㅎ 약화)
/// 2. Coda neutralization (음절의 끝소리 규칙)
/// 3. Nasalization (비음화)
/// 4. Liquidization (유음화)
/// 5. Tensification (경음화)
fn apply_phonology(units: &mut [Unit]) {
    let n = units.len();
    if n == 0 {
        return;
    }

    // Pass 1: liaison, palatalization, ㅎ aspiration & weakening.
    for i in 0..n.saturating_sub(1) {
        let (Unit::Syll(mut cur), Unit::Syll(mut next)) = (units[i], units[i + 1]) else {
            continue;
        };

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
                // Colloquial ㅎ weakening after sonorants or vowels (e.g. 손흥민 → 소능민).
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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
        // Lenis / aspirated / fortis within the same place of articulation.
        return 0.25;
    }
    // ㄹ ↔ ㄴ confusion
    if matches!((a, b), (CHO_R, CHO_N) | (CHO_N, CHO_R)) {
        return 0.30;
    }
    // Alveolar stop/affricate/fricative proximity (ㄷ↔ㅈ, ㅅ↔ㅈ/ㅊ)
    if matches!((ga, gb), (2, 4) | (4, 2) | (5, 4) | (4, 5)) {
        return 0.45;
    }
    // Nasals ㄴ↔ㅁ
    if matches!((a, b), (CHO_N, CHO_M) | (CHO_M, CHO_N)) {
        return 0.45;
    }
    // ㅎ with velar/glottal or alveolar (e.g. 해↔대, 흥↔금)
    if a == CHO_H || b == CHO_H {
        return 0.60;
    }
    0.85
}

fn vowel_cost(a: u8, b: u8) -> f64 {
    if a == b {
        return 0.0;
    }
    // ㅐ ↔ ㅔ, ㅒ ↔ ㅖ, ㅙ ↔ ㅞ ↔ ㅚ (merged in modern Korean)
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
    // Back/central vowel cluster: ㅗ / ㅓ / ㅜ / ㅡ
    let back = |v: u8| matches!(v, JUNG_O | JUNG_EO | JUNG_U | JUNG_EU);
    if back(a) && back(b) {
        return 0.30;
    }
    // Related glide/diphthong pairs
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
    // ㄴ ↔ ㅇ coda
    if matches!((a, b), (JONG_N, JONG_NG) | (JONG_NG, JONG_N)) {
        return 0.25;
    }
    // ㄹ ↔ ㄴ coda
    if matches!((a, b), (JONG_R, JONG_N) | (JONG_N, JONG_R)) {
        return 0.30;
    }
    // Nasals ㅁ ↔ ㄴ / ㅇ
    if matches!(
        (a, b),
        (JONG_M, JONG_N) | (JONG_N, JONG_M) | (JONG_M, JONG_NG) | (JONG_NG, JONG_M)
    ) {
        return 0.35;
    }
    // Unreleased stops ㄱ / ㄷ / ㅂ
    let stop = |j: u8| matches!(j, JONG_G | JONG_D | JONG_B);
    if stop(a) && stop(b) {
        return 0.40;
    }
    0.65
}

fn sub_cost(a: Phone, b: Phone) -> f64 {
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

fn bounded_distance(a: &[Phone], b: &[Phone], limit: f64, row: &mut Vec<f64>) -> f64 {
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

#[derive(Clone, Debug)]
struct Target {
    phones: Vec<Phone>,
    syllables: usize,
}

impl Target {
    fn from_str(s: &str) -> Self {
        let mut units = text_to_units(s);
        apply_phonology(&mut units);
        let (phones, syllables) = units_to_phones(&units);
        Self { phones, syllables }
    }
}

pub struct Sound {
    targets: Vec<Target>,
    pub max_syllables: usize,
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
            .filter(|t| !t.phones.is_empty())
            .collect();
        let max_syllables = targets.iter().map(|t| t.syllables).max().unwrap_or(0);
        Self {
            targets,
            max_syllables,
        }
    }

    fn error(&self, sample: &Target, multi_word: bool, row: &mut Vec<f64>) -> Option<f64> {
        let mut best: Option<f64> = None;
        for target in &self.targets {
            if let Some(e) = compare_target(sample, target, multi_word, row) {
                best = Some(best.map_or(e, |b| b.min(e)));
            }
        }
        best
    }
}

fn compare_target(
    sample: &Target,
    target: &Target,
    multi_word: bool,
    row: &mut Vec<f64>,
) -> Option<f64> {
    if sample.phones.is_empty() || target.phones.is_empty() {
        return None;
    }
    if sample.syllables != target.syllables {
        return None;
    }
    let denom = sample.phones.len().max(target.phones.len()) as f64;
    let base_tol: f64 = match target.syllables {
        0..=1 => return None,
        2 => 0.08,
        3 => 0.14,
        4 => 0.16,
        _ => 0.18,
    };
    let tolerance = if multi_word {
        if target.syllables < 4 {
            return None;
        }
        (base_tol * 0.5).min(0.08)
    } else {
        base_tol
    };
    let limit = tolerance * denom + 1e-9;
    let min_gap = sample.phones.len().abs_diff(target.phones.len()) as f64 * 0.35;
    if min_gap > limit {
        return None;
    }
    let dist = bounded_distance(&sample.phones, &target.phones, limit, row);
    if dist > limit {
        return None;
    }
    Some(dist / denom)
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

fn batchim_matches(prev: char, rule: Batchim) -> bool {
    let Some(sy) = decompose(prev) else {
        // Non-Hangul (e.g. digits/ASCII before particle): allow any particle.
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

/// Candidate end scalar positions within `eojeol`: the full eojeol end, plus
/// positions right before any recognized trailing particle (keeping at least 1 char).
pub(super) fn candidate_ends(text: &str, b: &[usize], start: usize, eojeol: &Eojeol) -> Vec<usize> {
    let mut ends = vec![eojeol.end];
    let slice = &text[b[eojeol.start]..b[eojeol.end]];
    for &(p, rule) in PARTICLES {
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
    ends
}

/// Check if `(start, end)` is a valid Korean literal/convert boundary:
/// starts at an eojeol start and ends at an eojeol end or right before a particle.
pub(super) fn valid_span(
    text: &str,
    b: &[usize],
    eojeols: &[Eojeol],
    start: usize,
    end: usize,
) -> bool {
    let Ok(first) = eojeols.binary_search_by_key(&start, |e| e.start) else {
        return false;
    };
    for (idx, e) in eojeols.iter().enumerate().skip(first) {
        if idx > first && !e.join_prev {
            return false;
        }
        if end <= e.end {
            return candidate_ends(text, b, start, e).contains(&end);
        }
    }
    false
}

pub fn fuzzy(scan: &mut Scan, items: &[Item], words: &[Eojeol]) -> Result<()> {
    let targets: Vec<(&Item, &Sound)> = items
        .iter()
        .filter_map(|item| {
            let super::Sound::Ko(sound) = &item.sound else {
                return None;
            };
            (scan.allowed[item.id] && !sound.targets.is_empty()).then_some((item, sound))
        })
        .collect();
    if targets.is_empty() || words.is_empty() {
        return Ok(());
    }
    let max_syll = targets
        .iter()
        .map(|(_, s)| s.max_syllables)
        .max()
        .unwrap_or(0)
        + 1;
    let mut row = Vec::new();
    for (i, first) in words.iter().enumerate() {
        let start = first.start;
        for (j, word) in words.iter().enumerate().skip(i) {
            if j > i && !word.join_prev {
                break;
            }
            if word.end - start > max_syll + 6 {
                break;
            }
            for end in candidate_ends(scan.text, &scan.b, start, word) {
                if scan.busy[start..end].contains(&true) {
                    continue;
                }
                let raw = &scan.text[scan.b[start]..scan.b[end]];
                // Require at least one Hangul syllable in the candidate window unless
                // it has letters/digits (e.g. "NC소프트" has Hangul, "2정제" has Hangul).
                if !raw.chars().any(is_hangul_syllable) {
                    continue;
                }
                let sample = Target::from_str(raw);
                if sample.syllables < 2 || sample.syllables > max_syll {
                    continue;
                }
                let multi_word = j > i;
                for &(item, sound) in &targets {
                    if let Some(err) = sound.error(&sample, multi_word, &mut row) {
                        scan.add(item, start, end, err);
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

    fn phones_of(s: &str) -> Vec<Phone> {
        Target::from_str(s).phones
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
    }

    #[test]
    fn eojeol_and_particle_boundaries() {
        let text = "어제 오징어게임은, 배달의 민족에서!";
        let b = boundaries(text);
        let ws = eojeols(text);
        assert_eq!(ws.len(), 4);
        assert!(ws[1].join_prev); // 어제 -> 오징어게임은
        assert!(!ws[2].join_prev); // comma breaks before 배달의
        assert!(ws[3].join_prev); // 배달의 -> 민족에서
        // "오징어게임" before "은"
        assert!(valid_span(text, &b, &ws, ws[1].start, ws[1].end - 1));
        // "배달의 민족" before "에서"
        assert!(valid_span(text, &b, &ws, ws[2].start, ws[3].end - 2));
        // Crossing comma must fail
        assert!(!valid_span(text, &b, &ws, ws[1].start, ws[2].end));
    }
}
