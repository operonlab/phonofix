use super::*;

pub(crate) fn is_kana(c: char) -> bool {
    matches!(
        c as u32,
        0x3041..=0x3096
            | 0x309D..=0x309F
            | 0x30A1..=0x30FA
            | 0x30FD..=0x30FF
            | 0x31F0..=0x31FF
            | 0xFF66..=0xFF9F
    )
}

/// Detect Unicode combining marks / variation selectors that must never be split
/// away from their base character during replacement.
pub(crate) fn is_combining_mark(c: char) -> bool {
    matches!(
        c as u32,
        0x0300..=0x036F
            | 0x1AB0..=0x1AFF
            | 0x1DC0..=0x1DFF
            | 0x20D0..=0x20FF
            | 0x3099..=0x309A
            | 0xFE00..=0xFE0F
            | 0xFE20..=0xFE2F
            | 0xE0100..=0xE01EF
    )
}

fn halfwidth_kana(c: char) -> Option<char> {
    Some(match c {
        '｡' => '。',
        '｢' => '「',
        '｣' => '」',
        '､' => '、',
        '･' => '・',
        'ｦ' => 'ヲ',
        'ｧ' => 'ァ',
        'ｨ' => 'ィ',
        'ｩ' => 'ゥ',
        'ｪ' => 'ェ',
        'ｫ' => 'ォ',
        'ｬ' => 'ャ',
        'ｭ' => 'ュ',
        'ｮ' => 'ョ',
        'ｯ' => 'ッ',
        'ｰ' => 'ー',
        'ｱ' => 'ア',
        'ｲ' => 'イ',
        'ｳ' => 'ウ',
        'ｴ' => 'エ',
        'ｵ' => 'オ',
        'ｶ' => 'カ',
        'ｷ' => 'キ',
        'ｸ' => 'ク',
        'ｹ' => 'ケ',
        'ｺ' => 'コ',
        'ｻ' => 'サ',
        'ｼ' => 'シ',
        'ｽ' => 'ス',
        'ｾ' => 'セ',
        'ｿ' => 'ソ',
        'ﾀ' => 'タ',
        'ﾁ' => 'チ',
        'ﾂ' => 'ツ',
        'ﾃ' => 'テ',
        'ﾄ' => 'ト',
        'ﾅ' => 'ナ',
        'ﾆ' => 'ニ',
        'ﾇ' => 'ヌ',
        'ﾈ' => 'ネ',
        'ﾉ' => 'ノ',
        'ﾊ' => 'ハ',
        'ﾋ' => 'ヒ',
        'ﾌ' => 'フ',
        'ﾍ' => 'ヘ',
        'ﾎ' => 'ホ',
        'ﾏ' => 'マ',
        'ﾐ' => 'ミ',
        'ﾑ' => 'ム',
        'ﾒ' => 'メ',
        'ﾓ' => 'モ',
        'ﾔ' => 'ヤ',
        'ﾕ' => 'ユ',
        'ﾖ' => 'ヨ',
        'ﾗ' => 'ラ',
        'ﾘ' => 'リ',
        'ﾙ' => 'ル',
        'ﾚ' => 'レ',
        'ﾛ' => 'ロ',
        'ﾜ' => 'ワ',
        'ﾝ' => 'ン',
        _ => return None,
    })
}

fn combine_dakuten(base: char) -> Option<char> {
    Some(match base {
        // Hiragana
        'か' => 'が',
        'き' => 'ぎ',
        'く' => 'ぐ',
        'け' => 'げ',
        'こ' => 'ご',
        'さ' => 'ざ',
        'し' => 'じ',
        'す' => 'ず',
        'せ' => 'ぜ',
        'そ' => 'ぞ',
        'た' => 'だ',
        'ち' => 'ぢ',
        'つ' => 'づ',
        'て' => 'で',
        'と' => 'ど',
        'は' => 'ば',
        'ひ' => 'び',
        'ふ' => 'ぶ',
        'へ' => 'べ',
        'ほ' => 'ぼ',
        'う' => 'ゔ',
        'ゝ' => 'ゞ',
        // Katakana
        'カ' => 'ガ',
        'キ' => 'ギ',
        'ク' => 'グ',
        'ケ' => 'ゲ',
        'コ' => 'ゴ',
        'サ' => 'ザ',
        'シ' => 'ジ',
        'ス' => 'ズ',
        'セ' => 'ゼ',
        'ソ' => 'ゾ',
        'タ' => 'ダ',
        'チ' => 'ヂ',
        'ツ' => 'ヅ',
        'テ' => 'デ',
        'ト' => 'ド',
        'ハ' => 'バ',
        'ヒ' => 'ビ',
        'フ' => 'ブ',
        'ヘ' => 'ベ',
        'ホ' => 'ボ',
        'ウ' => 'ヴ',
        'ワ' => 'ヷ',
        'ヰ' => 'ヸ',
        'ヱ' => 'ヹ',
        'ヲ' => 'ヺ',
        'ヽ' => 'ヾ',
        _ => return None,
    })
}

fn combine_handakuten(base: char) -> Option<char> {
    Some(match base {
        'は' => 'ぱ',
        'ひ' => 'ぴ',
        'ふ' => 'ぷ',
        'へ' => 'ぺ',
        'ほ' => 'ぽ',
        'ハ' => 'パ',
        'ヒ' => 'ピ',
        'フ' => 'プ',
        'ヘ' => 'ペ',
        'ホ' => 'ポ',
        _ => return None,
    })
}

/// Normalize Japanese text (halfwidth katakana -> fullwidth, combining dakuten /
/// handakuten -> precomposed) while keeping a byte-offset map back into `raw`.
/// `map` has length `norm.chars().count() + 1` with `map[last] == raw.len()`.
pub(super) fn normalize_with_map(raw: &str) -> (String, Vec<usize>) {
    let chars: Vec<(usize, char)> = raw.char_indices().collect();
    let mut norm = String::with_capacity(raw.len());
    let mut map = Vec::with_capacity(chars.len() + 1);
    let mut i = 0;
    while i < chars.len() {
        let (byte_start, raw_c) = chars[i];
        let base = halfwidth_kana(raw_c).unwrap_or(raw_c);
        if i + 1 < chars.len() {
            let next_c = chars[i + 1].1;
            let combined = match next_c {
                '\u{3099}' | 'ﾞ' => combine_dakuten(base),
                '\u{309A}' | 'ﾟ' => combine_handakuten(base),
                _ => None,
            };
            if let Some(c) = combined {
                map.push(byte_start);
                norm.push(c);
                i += 2;
                continue;
            }
        }
        let out_c = match base {
            'ﾞ' => '゛',
            'ﾟ' => '゜',
            other => other,
        };
        map.push(byte_start);
        norm.push(out_c);
        i += 1;
    }
    map.push(raw.len());
    (norm, map)
}

pub(super) fn normalize(raw: &str) -> String {
    normalize_with_map(raw).0
}

/// Verify that `[orig_start_byte, orig_end_byte)` does not cut inside a
/// grapheme cluster (e.g. leaving a combining mark detached).
pub(super) fn grapheme_safe(raw: &str, start_byte: usize, end_byte: usize) -> bool {
    if start_byte > end_byte || end_byte > raw.len() {
        return false;
    }
    if raw[start_byte..]
        .chars()
        .next()
        .is_some_and(is_combining_mark)
    {
        return false;
    }
    if raw[end_byte..]
        .chars()
        .next()
        .is_some_and(is_combining_mark)
    {
        return false;
    }
    true
}

#[cfg(not(feature = "ja"))]
pub struct Sound;

#[cfg(not(feature = "ja"))]
impl Sound {
    pub fn new(_alias: &str, _readings: &[String]) -> Result<Self> {
        Err("Japanese support requires the ja feature".into())
    }
}

#[cfg(not(feature = "ja"))]
pub struct Index;

#[cfg(not(feature = "ja"))]
impl Index {
    pub fn build(_items: &[Item]) -> Self {
        Self
    }
}

#[cfg(not(feature = "ja"))]
pub fn expand(_term: &str, _cfg: &mut Config) -> Result<()> {
    Err("Japanese support requires the ja feature".into())
}

#[cfg(not(feature = "ja"))]
pub fn ensure_available() -> Result<()> {
    Err("Japanese support requires the ja feature".into())
}

#[cfg(not(feature = "ja"))]
pub(super) struct JaToken;

#[cfg(not(feature = "ja"))]
pub(super) fn tokenize(_text: &str, _b: &[usize]) -> Result<Vec<JaToken>> {
    Err("Japanese support requires the ja feature".into())
}

#[cfg(not(feature = "ja"))]
pub(super) fn valid_exact_span(
    _text: &str,
    _b: &[usize],
    _tokens: &[JaToken],
    _start: usize,
    _end: usize,
) -> Result<bool> {
    Err("Japanese support requires the ja feature".into())
}

#[cfg(not(feature = "ja"))]
#[allow(clippy::too_many_arguments)]
pub(super) fn fuzzy(
    _scan: &mut Scan,
    _norm_text: &str,
    _norm_b: &[usize],
    _items: &[Item],
    _index: &Index,
    _tokens: &[JaToken],
    _norm_busy: &[bool],
    _orig_pos: &[usize],
) -> Result<()> {
    Err("Japanese support requires the ja feature".into())
}

#[cfg(feature = "ja")]
mod imp {
    use super::*;
    use lindera::dictionary::load_dictionary;
    use lindera::mode::Mode;
    use lindera::segmenter::Segmenter;
    use std::borrow::Cow;
    use std::collections::HashMap;
    use std::rc::Rc;
    use std::sync::OnceLock;

    pub fn ensure_available() -> Result<()> {
        Ok(())
    }

    fn segmenter() -> Result<&'static Segmenter> {
        static SEG: OnceLock<Result<Segmenter>> = OnceLock::new();
        SEG.get_or_init(|| {
            let dict = load_dictionary("embedded://ipadic")
                .map_err(|e| format!("failed to load embedded ipadic dictionary: {e}"))?;
            Ok(Segmenter::new(Mode::Normal, dict, None))
        })
        .as_ref()
        .map_err(Clone::clone)
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    enum Cons {
        Zero,
        K,
        Ky,
        G,
        Gy,
        S,
        Sh,
        Z,
        J,
        T,
        Ch,
        Ts,
        D,
        N,
        Ny,
        H,
        Hy,
        F,
        B,
        By,
        P,
        Py,
        M,
        My,
        Y,
        R,
        Ry,
        W,
        V,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    enum Vowel {
        A,
        I,
        U,
        E,
        O,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
    enum Mora {
        Cv(Cons, Vowel),
        Long,
        Sokuon,
        N,
        Other(char),
    }

    #[derive(Clone, Copy, Debug)]
    struct SampleMora {
        mora: Mora,
        /// Mora produced by a mid-window particle token: may align/substitute
        /// against a target mora, but must never be deleted as extra filler.
        from_particle: bool,
    }

    fn to_katakana(c: char) -> char {
        let code = c as u32;
        if (0x3041..=0x3096).contains(&code) {
            char::from_u32(code + 0x60).unwrap_or(c)
        } else {
            c
        }
    }

    fn base_kana_mora(c: char) -> Option<Mora> {
        use Cons::*;
        use Vowel::*;
        Some(match c {
            'ア' | 'ァ' => Mora::Cv(Zero, A),
            'イ' | 'ィ' => Mora::Cv(Zero, I),
            'ウ' | 'ゥ' => Mora::Cv(Zero, U),
            'エ' | 'ェ' => Mora::Cv(Zero, E),
            'オ' | 'ォ' | 'ヲ' => Mora::Cv(Zero, O),
            'カ' | 'ヵ' => Mora::Cv(K, A),
            'キ' => Mora::Cv(K, I),
            'ク' => Mora::Cv(K, U),
            'ケ' | 'ヶ' => Mora::Cv(K, E),
            'コ' => Mora::Cv(K, O),
            'ガ' => Mora::Cv(G, A),
            'ギ' => Mora::Cv(G, I),
            'グ' => Mora::Cv(G, U),
            'ゲ' => Mora::Cv(G, E),
            'ゴ' => Mora::Cv(G, O),
            'サ' => Mora::Cv(S, A),
            'シ' => Mora::Cv(Sh, I),
            'ス' => Mora::Cv(S, U),
            'セ' => Mora::Cv(S, E),
            'ソ' => Mora::Cv(S, O),
            'ザ' => Mora::Cv(Z, A),
            'ジ' | 'ヂ' => Mora::Cv(J, I),
            'ズ' | 'ヅ' => Mora::Cv(Z, U),
            'ゼ' => Mora::Cv(Z, E),
            'ゾ' => Mora::Cv(Z, O),
            'タ' => Mora::Cv(T, A),
            'チ' => Mora::Cv(Ch, I),
            'ツ' => Mora::Cv(Ts, U),
            'テ' => Mora::Cv(T, E),
            'ト' => Mora::Cv(T, O),
            'ダ' => Mora::Cv(D, A),
            'デ' => Mora::Cv(D, E),
            'ド' => Mora::Cv(D, O),
            'ナ' => Mora::Cv(N, A),
            'ニ' => Mora::Cv(N, I),
            'ヌ' => Mora::Cv(N, U),
            'ネ' => Mora::Cv(N, E),
            'ノ' => Mora::Cv(N, O),
            'ハ' => Mora::Cv(H, A),
            'ヒ' => Mora::Cv(H, I),
            'フ' => Mora::Cv(F, U),
            'ヘ' => Mora::Cv(H, E),
            'ホ' => Mora::Cv(H, O),
            'バ' => Mora::Cv(B, A),
            'ビ' => Mora::Cv(B, I),
            'ブ' => Mora::Cv(B, U),
            'ベ' => Mora::Cv(B, E),
            'ボ' => Mora::Cv(B, O),
            'パ' => Mora::Cv(P, A),
            'ピ' => Mora::Cv(P, I),
            'プ' => Mora::Cv(P, U),
            'ペ' => Mora::Cv(P, E),
            'ポ' => Mora::Cv(P, O),
            'マ' => Mora::Cv(M, A),
            'ミ' => Mora::Cv(M, I),
            'ム' => Mora::Cv(M, U),
            'メ' => Mora::Cv(M, E),
            'モ' => Mora::Cv(M, O),
            'ヤ' | 'ャ' => Mora::Cv(Y, A),
            'ユ' | 'ュ' => Mora::Cv(Y, U),
            'ヨ' | 'ョ' => Mora::Cv(Y, O),
            'ラ' => Mora::Cv(R, A),
            'リ' => Mora::Cv(R, I),
            'ル' => Mora::Cv(R, U),
            'レ' => Mora::Cv(R, E),
            'ロ' => Mora::Cv(R, O),
            'ワ' | 'ヮ' => Mora::Cv(W, A),
            'ヰ' => Mora::Cv(Zero, I),
            'ヱ' => Mora::Cv(Zero, E),
            'ヴ' => Mora::Cv(V, U),
            'ヷ' => Mora::Cv(V, A),
            'ヸ' => Mora::Cv(V, I),
            'ヹ' => Mora::Cv(V, E),
            'ヺ' => Mora::Cv(V, O),
            'ッ' => Mora::Sokuon,
            'ン' => Mora::N,
            'ー' => Mora::Long,
            _ => return None,
        })
    }

    fn combine_small(base: char, small: char) -> Option<Mora> {
        use Cons::*;
        use Vowel::*;
        let y_vowel = match small {
            'ャ' => Some(A),
            'ュ' => Some(U),
            'ョ' => Some(O),
            _ => None,
        };
        let s_vowel = match small {
            'ァ' => Some(A),
            'ィ' => Some(I),
            'ゥ' => Some(U),
            'ェ' => Some(E),
            'ォ' => Some(O),
            _ => None,
        };
        if let Some(v) = y_vowel {
            let cons = match base {
                'キ' => Ky,
                'ギ' => Gy,
                'シ' => Sh,
                'ジ' | 'ヂ' => J,
                'チ' => Ch,
                'ニ' => Ny,
                'ヒ' => Hy,
                'ビ' => By,
                'ピ' => Py,
                'ミ' => My,
                'リ' => Ry,
                'テ' => T,
                'デ' => D,
                'フ' => F,
                'ヴ' => V,
                _ => return None,
            };
            return Some(Mora::Cv(cons, v));
        }
        if let Some(v) = s_vowel {
            return Some(match (base, v) {
                ('シ', E) => Mora::Cv(Sh, E),
                ('ジ' | 'ヂ', E) => Mora::Cv(J, E),
                ('チ', E) => Mora::Cv(Ch, E),
                ('テ', I) => Mora::Cv(T, I),
                ('デ', I) => Mora::Cv(D, I),
                ('ト', U) => Mora::Cv(T, U),
                ('ド', U) => Mora::Cv(D, U),
                ('フ', v) => Mora::Cv(F, v),
                ('ヴ', v) => Mora::Cv(V, v),
                ('ウ', v) => Mora::Cv(W, v),
                ('ツ', v) => Mora::Cv(Ts, v),
                ('ク', v) => Mora::Cv(K, v),
                ('グ', v) => Mora::Cv(G, v),
                ('イ', E) => Mora::Cv(Y, E),
                _ => return None,
            });
        }
        None
    }

    fn kana_to_morae(s: &str) -> Vec<Mora> {
        let norm = normalize(s);
        let chars: Vec<char> = norm.chars().map(to_katakana).collect();
        let mut out = Vec::with_capacity(chars.len());
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c.is_whitespace() || c == '・' {
                i += 1;
                continue;
            }
            if i + 1 < chars.len()
                && let Some(m) = combine_small(c, chars[i + 1])
            {
                push_mora(&mut out, m);
                i += 2;
                continue;
            }
            if let Some(m) = base_kana_mora(c) {
                push_mora(&mut out, m);
            } else {
                out.push(Mora::Other(c.to_ascii_lowercase()));
            }
            i += 1;
        }
        out
    }

    fn push_mora(out: &mut Vec<Mora>, m: Mora) {
        if let (Some(Mora::Cv(_, prev_v)), Mora::Cv(Cons::Zero, v)) = (out.last().copied(), m)
            && (prev_v == v || matches!((prev_v, v), (Vowel::O, Vowel::U) | (Vowel::E, Vowel::I)))
        {
            out.push(Mora::Long);
            return;
        }
        if m == Mora::Long && out.last() == Some(&Mora::Long) {
            return;
        }
        out.push(m);
    }

    fn push_sample_mora(out: &mut Vec<SampleMora>, m: Mora, from_particle: bool) {
        if let (Some(last), Mora::Cv(Cons::Zero, v)) = (out.last().copied(), m)
            && let Mora::Cv(_, prev_v) = last.mora
            && (prev_v == v || matches!((prev_v, v), (Vowel::O, Vowel::U) | (Vowel::E, Vowel::I)))
        {
            out.push(SampleMora {
                mora: Mora::Long,
                from_particle,
            });
            return;
        }
        if m == Mora::Long && out.last().is_some_and(|x| x.mora == Mora::Long) {
            return;
        }
        out.push(SampleMora {
            mora: m,
            from_particle,
        });
    }

    fn digit_ja(b: u8) -> &'static str {
        match b {
            b'0' => "ゼロ",
            b'1' => "イチ",
            b'2' => "ニ",
            b'3' => "サン",
            b'4' => "ヨン",
            b'5' => "ゴ",
            b'6' => "ロク",
            b'7' => "ナナ",
            b'8' => "ハチ",
            b'9' => "キュウ",
            _ => "",
        }
    }

    fn number_to_kana(digits: &str) -> String {
        if digits == "0" {
            return "ゼロ".into();
        }
        if digits.len() > 5 || digits.starts_with('0') {
            return digits.bytes().map(digit_ja).collect();
        }
        let Ok(mut n) = digits.parse::<u32>() else {
            return digits.bytes().map(digit_ja).collect();
        };
        let mut out = String::new();
        let man = n / 10000;
        n %= 10000;
        if man > 0 {
            out.push_str(digit_ja(b'0' + man as u8));
            out.push_str("マン");
        }
        let sen = n / 1000;
        n %= 1000;
        if sen > 0 {
            match sen {
                1 => out.push_str("セン"),
                3 => out.push_str("サンゼン"),
                8 => out.push_str("ハッセン"),
                _ => {
                    out.push_str(digit_ja(b'0' + sen as u8));
                    out.push_str("セン");
                }
            }
        }
        let hyaku = n / 100;
        n %= 100;
        if hyaku > 0 {
            match hyaku {
                1 => out.push_str("ヒャク"),
                3 => out.push_str("サンビャク"),
                6 => out.push_str("ロッピャク"),
                8 => out.push_str("ハッピャク"),
                _ => {
                    out.push_str(digit_ja(b'0' + hyaku as u8));
                    out.push_str("ヒャク");
                }
            }
        }
        let juu = n / 10;
        n %= 10;
        if juu > 0 {
            if juu > 1 {
                out.push_str(digit_ja(b'0' + juu as u8));
            }
            out.push_str("ジュウ");
        }
        if n > 0 {
            out.push_str(digit_ja(b'0' + n as u8));
        }
        out
    }

    fn ascii_letter_ja(b: u8) -> &'static str {
        match b.to_ascii_uppercase() {
            b'A' => "エー",
            b'B' => "ビー",
            b'C' => "シー",
            b'D' => "ディー",
            b'E' => "イー",
            b'F' => "エフ",
            b'G' => "ジー",
            b'H' => "エイチ",
            b'I' => "アイ",
            b'J' => "ジェー",
            b'K' => "ケー",
            b'L' => "エル",
            b'M' => "エム",
            b'N' => "エヌ",
            b'O' => "オー",
            b'P' => "ピー",
            b'Q' => "キュー",
            b'R' => "アール",
            b'S' => "エス",
            b'T' => "ティー",
            b'U' => "ユー",
            b'V' => "ブイ",
            b'W' => "ダブリュー",
            b'X' => "エックス",
            b'Y' => "ワイ",
            b'Z' => "ゼット",
            _ => "",
        }
    }

    fn romaji_word_to_kana(word: &str) -> String {
        let lower = word.to_ascii_lowercase();
        let bytes = lower.as_bytes();
        let mut out = String::new();
        let mut i = 0;
        while i < bytes.len() {
            let rem = &lower[i..];
            if let Some((k, step)) = [
                ("sha", "シャ"),
                ("shi", "シ"),
                ("shu", "シュ"),
                ("she", "シェ"),
                ("sho", "ショ"),
                ("cha", "チャ"),
                ("chi", "チ"),
                ("chu", "チュ"),
                ("che", "チェ"),
                ("cho", "チョ"),
                ("tsu", "ツ"),
                ("kya", "キャ"),
                ("kyu", "キュ"),
                ("kyo", "キョ"),
                ("gya", "ギャ"),
                ("gyu", "ギュ"),
                ("gyo", "ギョ"),
                ("nya", "ニャ"),
                ("nyu", "ニュ"),
                ("nyo", "ニョ"),
                ("hya", "ヒャ"),
                ("hyu", "ヒュ"),
                ("hyo", "ヒョ"),
                ("bya", "ビャ"),
                ("byu", "ビュ"),
                ("byo", "ビョ"),
                ("pya", "ピャ"),
                ("pyu", "ピュ"),
                ("pyo", "ピョ"),
                ("mya", "ミャ"),
                ("myu", "ミュ"),
                ("myo", "ミョ"),
                ("rya", "リャ"),
                ("ryu", "リュ"),
                ("ryo", "リョ"),
                ("lya", "リャ"),
                ("lyu", "リュ"),
                ("lyo", "リョ"),
            ]
            .into_iter()
            .find_map(|(p, k)| rem.starts_with(p).then_some((k, p.len())))
            {
                out.push_str(k);
                i += step;
                continue;
            }
            if let Some((k, step)) = [
                ("ka", "カ"),
                ("ki", "キ"),
                ("ku", "ク"),
                ("ke", "ケ"),
                ("ko", "コ"),
                ("ca", "カ"),
                ("cu", "ク"),
                ("co", "コ"),
                ("ce", "セ"),
                ("ci", "シ"),
                ("ga", "ガ"),
                ("gi", "ギ"),
                ("gu", "グ"),
                ("ge", "ゲ"),
                ("go", "ゴ"),
                ("sa", "サ"),
                ("si", "シ"),
                ("su", "ス"),
                ("se", "セ"),
                ("so", "ソ"),
                ("za", "ザ"),
                ("zi", "ジ"),
                ("zu", "ズ"),
                ("ze", "ゼ"),
                ("zo", "ゾ"),
                ("ja", "ジャ"),
                ("ji", "ジ"),
                ("ju", "ジュ"),
                ("je", "ジェ"),
                ("jo", "ジョ"),
                ("ta", "タ"),
                ("ti", "ティ"),
                ("tu", "ツ"),
                ("te", "テ"),
                ("to", "ト"),
                ("da", "ダ"),
                ("di", "ディ"),
                ("du", "ドゥ"),
                ("de", "デ"),
                ("do", "ド"),
                ("na", "ナ"),
                ("ni", "ニ"),
                ("nu", "ヌ"),
                ("ne", "ネ"),
                ("no", "ノ"),
                ("ha", "ハ"),
                ("hi", "ヒ"),
                ("hu", "フ"),
                ("he", "ヘ"),
                ("ho", "ホ"),
                ("fa", "ファ"),
                ("fi", "フィ"),
                ("fu", "フ"),
                ("fe", "フェ"),
                ("fo", "フォ"),
                ("ba", "バ"),
                ("bi", "ビ"),
                ("bu", "ブ"),
                ("be", "ベ"),
                ("bo", "ボ"),
                ("pa", "パ"),
                ("pi", "ピ"),
                ("pu", "プ"),
                ("pe", "ペ"),
                ("po", "ポ"),
                ("ma", "マ"),
                ("mi", "ミ"),
                ("mu", "ム"),
                ("me", "メ"),
                ("mo", "モ"),
                ("ya", "ヤ"),
                ("yu", "ユ"),
                ("yo", "ヨ"),
                ("ra", "ラ"),
                ("ri", "リ"),
                ("ru", "ル"),
                ("re", "レ"),
                ("ro", "ロ"),
                ("la", "ラ"),
                ("li", "リ"),
                ("lu", "ル"),
                ("le", "レ"),
                ("lo", "ロ"),
                ("wa", "ワ"),
                ("wi", "ウィ"),
                ("we", "ウェ"),
                ("wo", "ウォ"),
                ("va", "ヴァ"),
                ("vi", "ヴィ"),
                ("vu", "ヴ"),
                ("ve", "ヴェ"),
                ("vo", "ヴォ"),
                ("th", "ス"),
                ("ph", "フ"),
            ]
            .into_iter()
            .find_map(|(p, k)| rem.starts_with(p).then_some((k, p.len())))
            {
                out.push_str(k);
                i += step;
                continue;
            }
            if i + 1 < bytes.len()
                && bytes[i] == bytes[i + 1]
                && !matches!(bytes[i], b'a' | b'e' | b'i' | b'o' | b'u' | b'n')
            {
                out.push('ッ');
                i += 1;
                continue;
            }
            let k = match bytes[i] {
                b'a' => "ア",
                b'i' => "イ",
                b'u' => "ウ",
                b'e' => "エ",
                b'o' => "オ",
                b'n' => "ン",
                b'm' => "ム",
                b'k' | b'c' | b'q' => "ク",
                b'g' => "グ",
                b's' => "ス",
                b'z' => "ズ",
                b't' => "ト",
                b'd' => "ド",
                b'h' => "ハ",
                b'f' => "フ",
                b'b' => "ブ",
                b'p' => "プ",
                b'r' | b'l' => "ル",
                b'v' => "ヴ",
                b'w' => "ウ",
                b'y' => "イ",
                b'j' => "ジ",
                b'x' => "クス",
                _ => "",
            };
            out.push_str(k);
            i += 1;
        }
        out
    }

    fn ascii_alpha_to_kana(s: &str) -> String {
        let bytes = s.as_bytes();
        let mut out = String::new();
        let mut start = 0;
        let mut i = 1;
        while i <= bytes.len() {
            let split = i == bytes.len()
                || (bytes[i - 1].is_ascii_lowercase() && bytes[i].is_ascii_uppercase())
                || (i + 1 < bytes.len()
                    && bytes[i - 1].is_ascii_uppercase()
                    && bytes[i].is_ascii_uppercase()
                    && bytes[i + 1].is_ascii_lowercase());
            if split {
                let seg = &s[start..i];
                let all_upper = seg.bytes().all(|b| b.is_ascii_uppercase());
                let has_vowel = seg
                    .bytes()
                    .any(|b| matches!(b.to_ascii_lowercase(), b'a' | b'e' | b'i' | b'o' | b'u'));
                if seg.len() == 1 || (all_upper && seg.len() <= 5) || !has_vowel {
                    for b in seg.bytes() {
                        out.push_str(ascii_letter_ja(b));
                    }
                } else {
                    out.push_str(&romaji_word_to_kana(seg));
                }
                start = i;
            }
            i += 1;
        }
        out
    }

    fn variant_kanji(c: char) -> Option<char> {
        Some(match c {
            '髙' => '高',
            '﨑' => '崎',
            '邊' | '邉' => '辺',
            '齊' | '齋' => '斉',
            '藝' => '芸',
            '櫻' => '桜',
            '澤' => '沢',
            '濱' => '浜',
            '廣' => '広',
            '國' => '国',
            '學' => '学',
            '會' => '会',
            '寫' => '写',
            '眞' => '真',
            '龍' => '竜',
            '繪' => '絵',
            '鐵' => '鉄',
            '關' => '関',
            '氣' => '気',
            '實' => '実',
            '壽' => '寿',
            '傳' => '伝',
            '圓' => '円',
            '團' => '団',
            '圖' => '図',
            '變' => '変',
            '寶' => '宝',
            '對' => '対',
            '專' => '専',
            '將' => '将',
            '歸' => '帰',
            '廳' => '庁',
            '德' => '徳',
            '應' => '応',
            '懷' => '懐',
            '戀' => '恋',
            '戰' => '戦',
            '榮' => '栄',
            '樂' => '楽',
            '樣' => '様',
            '權' => '権',
            '橫' => '横',
            '檢' => '検',
            '濟' => '済',
            '淺' => '浅',
            '滿' => '満',
            '瀧' => '滝',
            '灣' => '湾',
            '點' => '点',
            '爲' => '為',
            '燒' => '焼',
            '營' => '営',
            '獨' => '独',
            '發' => '発',
            '禮' => '礼',
            '禪' => '禅',
            '稻' => '稲',
            '經' => '経',
            '綠' => '緑',
            '總' => '総',
            '縣' => '県',
            '續' => '続',
            '聲' => '声',
            '聽' => '聴',
            '腦' => '脳',
            '臺' => '台',
            '與' => '与',
            '舊' => '旧',
            '萬' => '万',
            '藏' => '蔵',
            '藥' => '薬',
            '處' => '処',
            '號' => '号',
            '覺' => '覚',
            '觀' => '観',
            '譯' => '訳',
            '譽' => '誉',
            '讀' => '読',
            '讓' => '譲',
            '豐' => '豊',
            '賣' => '売',
            '轉' => '転',
            '輕' => '軽',
            '辭' => '辞',
            '遲' => '遅',
            '遙' => '遥',
            '鄉' => '郷',
            '醉' => '酔',
            '驛' => '駅',
            '驗' => '験',
            '體' => '体',
            '黨' => '党',
            '齒' => '歯',
            '齡' => '齢',
            '廻' => '回',
            '栁' => '柳',
            '𠮷' => '吉',
            _ => return None,
        })
    }

    fn single_char_reading(seg: &Segmenter, c: char) -> Result<Option<String>> {
        let mut buf = [0u8; 4];
        let s = c.encode_utf8(&mut buf);
        let tokens = seg
            .segment(Cow::Borrowed(s))
            .map_err(|e| format!("lindera segment error: {e}"))?;
        if tokens.len() == 1
            && let Some(mut t) = tokens.into_iter().next()
        {
            let details: Vec<&str> = t.details_iter().collect();
            let pron = details.get(8).copied().unwrap_or("*");
            let read = details.get(7).copied().unwrap_or("*");
            if !pron.is_empty() && pron != "*" {
                return Ok(Some(pron.to_owned()));
            }
            if !read.is_empty() && read != "*" {
                return Ok(Some(read.to_owned()));
            }
        }
        if let Some(alt) = variant_kanji(c) {
            return single_char_reading(seg, alt);
        }
        Ok(None)
    }

    fn fallback_reading(seg: &Segmenter, surface: &str) -> Result<Vec<Mora>> {
        let chars: Vec<char> = surface.chars().collect();
        let mut out = Vec::new();
        let mut i = 0;
        while i < chars.len() {
            let c = chars[i];
            if c.is_ascii_digit() {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_digit() {
                    i += 1;
                }
                let num: String = chars[start..i].iter().collect();
                for m in kana_to_morae(&number_to_kana(&num)) {
                    push_mora(&mut out, m);
                }
                continue;
            }
            if c.is_ascii_alphabetic() {
                let start = i;
                while i < chars.len() && chars[i].is_ascii_alphabetic() {
                    i += 1;
                }
                let alpha: String = chars[start..i].iter().collect();
                for m in kana_to_morae(&ascii_alpha_to_kana(&alpha)) {
                    push_mora(&mut out, m);
                }
                continue;
            }
            if is_kana(c) || c == 'ー' {
                let start = i;
                while i < chars.len() && (is_kana(chars[i]) || chars[i] == 'ー') {
                    i += 1;
                }
                let k: String = chars[start..i].iter().collect();
                for m in kana_to_morae(&k) {
                    push_mora(&mut out, m);
                }
                continue;
            }
            if let Some(r) = single_char_reading(seg, c)? {
                for m in kana_to_morae(&r) {
                    push_mora(&mut out, m);
                }
            } else if !c.is_whitespace() {
                out.push(Mora::Other(c.to_ascii_lowercase()));
            }
            i += 1;
        }
        Ok(out)
    }

    fn is_ja_punct_char(c: char) -> bool {
        if c.is_whitespace() || c.is_ascii_punctuation() {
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
                | '　'
        )
    }

    pub struct JaToken {
        pub start: usize,
        pub end: usize,
        pub is_boundary_block: bool,
        pub is_particle: bool,
        pub is_aux: bool,
        pub is_tail_kana: bool,
        pub is_bad_start: bool,
        pub is_bad_end: bool,
        pub is_common_word: bool,
        is_verb_conj: bool,
        is_verb: bool,
        is_case_particle: bool,
        is_stray_tail: bool,
        is_object_particle: bool,
        follows_name: bool,
        is_verb_continuation: bool,
        /// If IPADIC fused a trailing お/を/わ/は with a following single-char
        /// particle (e.g. お + の -> おの), store the first kana's mora so a
        /// preceding window can cleanly absorb only the first char.
        merged_tail_mora: Option<Mora>,
        morae: Vec<Mora>,
        alt_morae: Vec<Vec<Mora>>,
    }

    fn lookup_alt_morae(seg: &Segmenter, surface: &str, primary: &[Mora]) -> Vec<Vec<Mora>> {
        if !surface.chars().any(pinyin::han) {
            return vec![];
        }
        let mut alts: Vec<Vec<Mora>> = Vec::new();
        let dict = &seg.dictionary;
        for (end_byte, entry) in dict.prefix_dictionary.prefix(surface) {
            if end_byte != surface.len() {
                continue;
            }
            let details: Vec<&str> = dict
                .word_details_iter(entry.word_id().id() as usize)
                .collect();
            let pron = details.get(8).copied().unwrap_or("*");
            let read = details.get(7).copied().unwrap_or("*");
            let r = if !pron.is_empty() && pron != "*" {
                pron
            } else if !read.is_empty() && read != "*" {
                read
            } else {
                continue;
            };
            let m = kana_to_morae(r);
            if !m.is_empty() && m != primary && !alts.contains(&m) {
                alts.push(m);
                if alts.len() >= 8 {
                    break;
                }
            }
        }
        alts
    }

    pub fn tokenize(text: &str, b: &[usize]) -> Result<Vec<JaToken>> {
        let seg = segmenter()?;
        let raw_tokens = seg
            .segment(Cow::Borrowed(text))
            .map_err(|e| format!("lindera segment error: {e}"))?;
        let mut out = Vec::with_capacity(raw_tokens.len());
        let mut alt_cache: HashMap<(&str, Vec<Mora>), Vec<Vec<Mora>>> = HashMap::new();
        let mut cursor = 0usize;
        for mut tok in raw_tokens {
            while cursor < b.len() && b[cursor] < tok.byte_start {
                cursor += 1;
            }
            let start = cursor;
            while cursor < b.len() && b[cursor] < tok.byte_end {
                cursor += 1;
            }
            let end = cursor;
            if start >= end {
                continue;
            }
            let is_known = !tok.word_id.is_unknown();
            let surface = &text[tok.byte_start..tok.byte_end];
            let details: Vec<&str> = tok.details_iter().collect();
            let pos1 = details.first().copied().unwrap_or("*");
            let pos2 = details.get(1).copied().unwrap_or("*");
            let conj_form = details.get(5).copied().unwrap_or("*");
            let reading = details.get(7).copied().unwrap_or("*");
            let pron = details.get(8).copied().unwrap_or("*");

            let is_boundary_block = pos1 == "記号" || surface.chars().any(is_ja_punct_char);
            let is_particle = pos1 == "助詞";
            let is_aux = pos1 == "助動詞";
            let is_tail_kana = matches!(surface, "お" | "を" | "わ" | "は");
            let merged_tail_mora = if surface == "おさん" {
                // The end of a name run together with さん: はやおさん.
                base_kana_mora('オ')
            } else {
                let mut cs = surface.chars();
                match (cs.next(), cs.next(), cs.next()) {
                    (
                        Some(c1 @ ('お' | 'を' | 'わ' | 'は')),
                        Some('の' | 'が' | 'は' | 'を' | 'に' | 'で' | 'と' | 'も' | 'や' | 'へ'),
                        None,
                    ) => base_kana_mora(to_katakana(c1)),
                    _ => None,
                }
            };
            let is_bad_start = matches!(pos1, "助詞" | "助動詞" | "接続詞" | "連体詞" | "記号");
            let is_verb_conj = pos1 == "動詞" && conj_form != "基本形" && conj_form != "*";
            let is_verb_continuation = pos1 == "助動詞" || (pos1 == "助詞" && pos2 == "接続助詞");
            let is_bad_end = matches!(
                pos1,
                "助詞" | "助動詞" | "接頭詞" | "接続詞" | "連体詞" | "記号"
            );
            let is_common_word = is_known
                && (matches!(
                    pos1,
                    "動詞" | "形容詞" | "副詞" | "接続詞" | "連体詞" | "感動詞" | "フィラー"
                ) || (pos1 == "名詞"
                    && matches!(
                        pos2,
                        "一般"
                            | "サ変接続"
                            | "形容動詞語幹"
                            | "副詞可能"
                            | "代名詞"
                            | "非自立"
                            | "接尾"
                    )));

            let morae = if is_boundary_block {
                vec![]
            } else if is_particle && surface == "は" {
                kana_to_morae("ワ")
            } else if is_particle && surface == "へ" {
                kana_to_morae("エ")
            } else if is_particle && surface == "を" {
                kana_to_morae("オ")
            } else if surface.bytes().all(|x| x.is_ascii_alphanumeric()) {
                fallback_reading(seg, surface)?
            } else if !pron.is_empty() && pron != "*" {
                kana_to_morae(pron)
            } else if !reading.is_empty() && reading != "*" {
                kana_to_morae(reading)
            } else {
                fallback_reading(seg, surface)?
            };

            let alt_morae = if is_boundary_block
                || matches!(pos1, "助詞" | "助動詞")
                || !surface.chars().any(pinyin::han)
            {
                vec![]
            } else if let Some(cached) = alt_cache.get(&(surface, morae.clone())) {
                cached.clone()
            } else {
                let computed = lookup_alt_morae(seg, surface, &morae);
                alt_cache.insert((surface, morae.clone()), computed.clone());
                computed
            };

            out.push(JaToken {
                start,
                end,
                is_boundary_block,
                is_particle,
                is_aux,
                is_tail_kana,
                is_bad_start,
                is_bad_end,
                is_common_word,
                is_verb_conj,
                is_verb: is_known && pos1 == "動詞",
                is_case_particle: is_particle
                    && matches!(surface, "へ" | "を" | "に" | "が" | "は"),
                is_stray_tail: false,
                is_object_particle: is_particle && surface == "を",
                follows_name: is_particle
                    || pos1 == "助動詞"
                    || (pos1 == "名詞" && pos2 == "接尾")
                    || matches!(
                        surface,
                        "監督"
                            | "先生"
                            | "選手"
                            | "社長"
                            | "会長"
                            | "部長"
                            | "教授"
                            | "首相"
                            | "大臣"
                            | "本人"
                    ),
                is_verb_continuation,
                merged_tail_mora,
                morae,
                alt_morae,
            });
        }
        // へ is only the drawn-out end of a name where grammar rules the particle out:
        // 翔平へについて is a mishearing, 東京へは is not.
        for i in 1..out.len() {
            let (left, right) = (&out[i - 1], &out[i]);
            if &text[b[left.start]..b[left.end]] == "へ"
                && left.end == right.start
                && matches!(
                    &text[b[right.start]..b[right.end]],
                    "について" | "が" | "を" | "で" | "に" | "から" | "まで"
                )
            {
                out[i - 1].is_tail_kana = true;
                out[i - 1].is_stray_tail = true;
            }
        }
        // Mark conjugated verbs followed immediately by an auxiliary or conjunctive
        // particle (e.g. 出て, 話しました) as invalid window endings; nominalized
        // verb stems before case particles (e.g. やきについて) remain valid.
        for idx in 0..out.len() {
            if out[idx].is_verb_conj
                && out
                    .get(idx + 1)
                    .is_some_and(|n| n.start == out[idx].end && n.is_verb_continuation)
            {
                out[idx].is_bad_end = true;
            }
        }
        Ok(out)
    }

    fn text_to_morae(text: &str) -> Result<Vec<Mora>> {
        let norm = normalize(text);
        let normalized: String = norm
            .chars()
            .map(|c| variant_kanji(c).unwrap_or(c))
            .collect();
        let b = boundaries(&normalized);
        let tokens = tokenize(&normalized, &b)?;
        let mut out = Vec::new();
        for tok in tokens {
            for m in tok.morae {
                push_mora(&mut out, m);
            }
        }
        Ok(out)
    }

    fn is_suffix_only(seg: &Segmenter, tail: &str) -> Result<bool> {
        if tail.is_empty() {
            return Ok(false);
        }
        let dict = &seg.dictionary;
        for (end_byte, entry) in dict.prefix_dictionary.prefix(tail) {
            if end_byte != tail.len() {
                continue;
            }
            let details: Vec<&str> = dict
                .word_details_iter(entry.word_id().id() as usize)
                .collect();
            let pos1 = details.first().copied().unwrap_or("*");
            let pos2 = details.get(1).copied().unwrap_or("*");
            if pos1 == "接尾詞" || (pos1 == "名詞" && pos2 == "接尾") {
                return Ok(true);
            }
        }
        Ok(false)
    }

    /// Item 2: Japanese `convert` and literal aliases must align to token
    /// boundaries, OR fall at the start of a single token whose remainder is a
    /// suffix morpheme (接尾語).
    pub fn valid_exact_span(
        text: &str,
        b: &[usize],
        tokens: &[JaToken],
        start: usize,
        end: usize,
    ) -> Result<bool> {
        let Ok(first) = tokens.binary_search_by_key(&start, |t| t.start) else {
            return Ok(false);
        };
        if tokens[first].is_boundary_block {
            return Ok(false);
        }
        // Single-token prefix followed by a suffix morpheme.
        if end < tokens[first].end {
            let tail = &text[b[end]..b[tokens[first].end]];
            return is_suffix_only(segmenter()?, tail);
        }
        // Full token-aligned span.
        for (idx, tok) in tokens.iter().enumerate().skip(first) {
            if tok.is_boundary_block {
                return Ok(false);
            }
            if idx > first && tok.start != tokens[idx - 1].end {
                return Ok(false);
            }
            if tok.end == end {
                return Ok(true);
            }
            if tok.end > end {
                return Ok(false);
            }
        }
        Ok(false)
    }

    fn vowel_cost(a: Vowel, b: Vowel) -> f64 {
        use Vowel::*;
        if a == b {
            return 0.0;
        }
        if matches!(
            (a, b),
            (A, O) | (O, A) | (I, E) | (E, I) | (U, O) | (O, U) | (E, A) | (A, E) | (I, U) | (U, I)
        ) {
            0.35
        } else {
            0.48
        }
    }

    fn cons_cost(a: Cons, b: Cons) -> f64 {
        use Cons::*;
        if a == b {
            return 0.0;
        }
        let voiced = matches!(
            (a, b),
            (K, G)
                | (G, K)
                | (Ky, Gy)
                | (Gy, Ky)
                | (S, Z)
                | (Z, S)
                | (Sh, J)
                | (J, Sh)
                | (T, D)
                | (D, T)
                | (Ch, J)
                | (J, Ch)
                | (Ts, Z)
                | (Z, Ts)
                | (H, B)
                | (B, H)
                | (H, P)
                | (P, H)
                | (B, P)
                | (P, B)
                | (Hy, By)
                | (By, Hy)
                | (Hy, Py)
                | (Py, Hy)
                | (By, Py)
                | (Py, By)
                | (F, B)
                | (B, F)
                | (F, P)
                | (P, F)
                | (F, V)
                | (V, F)
                | (B, V)
                | (V, B)
        );
        if voiced {
            return 0.22;
        }
        if matches!(
            (a, b),
            (Sh, Ch) | (Ch, Sh) | (S, Ts) | (Ts, S) | (Ch, Ts) | (Ts, Ch)
        ) {
            return 0.28;
        }
        let palatal = matches!(
            (a, b),
            (K, Ky)
                | (Ky, K)
                | (G, Gy)
                | (Gy, G)
                | (S, Sh)
                | (Sh, S)
                | (Z, J)
                | (J, Z)
                | (T, Ch)
                | (Ch, T)
                | (T, Ts)
                | (Ts, T)
                | (N, Ny)
                | (Ny, N)
                | (H, Hy)
                | (Hy, H)
                | (H, F)
                | (F, H)
                | (B, By)
                | (By, B)
                | (P, Py)
                | (Py, P)
                | (M, My)
                | (My, M)
                | (R, Ry)
                | (Ry, R)
                | (W, V)
                | (V, W)
                | (Zero, Y)
                | (Y, Zero)
                | (Zero, W)
                | (W, Zero)
                | (Y, W)
                | (W, Y)
                | (Zero, H)
                | (H, Zero)
        );
        if palatal {
            return 0.30;
        }
        let close = matches!(
            (a, b),
            (N, D)
                | (D, N)
                | (N, R)
                | (R, N)
                | (N, M)
                | (M, N)
                | (R, D)
                | (D, R)
                | (R, W)
                | (W, R)
                | (T, K)
                | (K, T)
                | (H, K)
                | (K, H)
                | (S, H)
                | (H, S)
                | (Sh, H)
                | (H, Sh)
                | (Z, D)
                | (D, Z)
                | (J, D)
                | (D, J)
                | (M, B)
                | (B, M)
                | (M, W)
                | (W, M)
                | (W, B)
                | (B, W)
                | (G, D)
                | (D, G)
        );
        if close {
            return 0.42;
        }
        0.68
    }

    fn sub_cost(a: Mora, b: Mora) -> f64 {
        if a == b {
            return 0.0;
        }
        match (a, b) {
            (Mora::Long, Mora::Cv(Cons::Zero, _)) | (Mora::Cv(Cons::Zero, _), Mora::Long) => 0.25,
            (Mora::Long, Mora::N) | (Mora::N, Mora::Long) => 0.55,
            (Mora::N, Mora::Cv(Cons::N | Cons::M | Cons::R, _))
            | (Mora::Cv(Cons::N | Cons::M | Cons::R, _), Mora::N) => 0.40,
            (Mora::Sokuon, Mora::Cv(Cons::T | Cons::Ts | Cons::K, Vowel::U))
            | (Mora::Cv(Cons::T | Cons::Ts | Cons::K, Vowel::U), Mora::Sokuon) => 0.40,
            (Mora::Cv(c1, v1), Mora::Cv(c2, v2)) => {
                if c1 == c2 {
                    vowel_cost(v1, v2)
                } else if v1 == v2 {
                    cons_cost(c1, c2)
                } else {
                    let cc = cons_cost(c1, c2);
                    let vc = vowel_cost(v1, v2);
                    if cc <= 0.30 && vc <= 0.40 {
                        0.55
                    } else if cc <= 0.45 && vc <= 0.40 {
                        0.72
                    } else {
                        0.95
                    }
                }
            }
            _ => 1.0,
        }
    }

    fn gap_cost(m: Mora) -> f64 {
        match m {
            Mora::Long => 0.20,
            Mora::Sokuon => 0.30,
            Mora::N => 0.35,
            Mora::Cv(Cons::Zero, _) => 0.65,
            Mora::Cv(_, _) => 1.0,
            Mora::Other(_) => 1.0,
        }
    }

    fn sample_del_cost(s: SampleMora) -> f64 {
        if s.from_particle {
            f64::INFINITY
        } else {
            gap_cost(s.mora)
        }
    }

    fn core_len_morae(morae: &[Mora]) -> usize {
        morae
            .iter()
            .filter(|m| !matches!(m, Mora::Long | Mora::Sokuon | Mora::N))
            .count()
    }

    fn core_len_sample(sample: &[SampleMora]) -> usize {
        sample
            .iter()
            .filter(|s| !matches!(s.mora, Mora::Long | Mora::Sokuon | Mora::N))
            .count()
    }

    fn base_tolerance(target_len: usize) -> f64 {
        match target_len {
            0..=2 => -1.0,
            3 => 0.05,
            4 => 0.14,
            5 => 0.20,
            6 => 0.20,
            _ => 0.22,
        }
    }

    fn eff_tolerance(target_len: usize, tol_scale: f64) -> f64 {
        let base = base_tolerance(target_len);
        if base < 0.0 {
            return -1.0;
        }
        if tol_scale < 1.0 {
            (base * tol_scale).min(0.10)
        } else {
            base
        }
    }

    fn core_compatible(sc: usize, tc: usize) -> bool {
        let d = sc.abs_diff(tc);
        d <= 1 || (d <= 2 && d * 4 <= tc)
    }

    fn sample_sub_cost(s: SampleMora, tm: Mora) -> f64 {
        let c = sub_cost(s.mora, tm);
        if s.from_particle && c > 0.45 {
            f64::INFINITY
        } else {
            c
        }
    }

    fn bounded_distance_sample(
        sample: &[SampleMora],
        target: &[Mora],
        limit: f64,
        row: &mut Vec<f64>,
    ) -> f64 {
        row.resize(sample.len() + 1, 0.0);
        row[0] = 0.0;
        for (j, &s) in sample.iter().enumerate() {
            row[j + 1] = row[j] + sample_del_cost(s);
        }
        for &tm in target {
            let mut prev = row[0];
            let gt = gap_cost(tm);
            row[0] += gt;
            let mut least = row[0];
            for (j, &s) in sample.iter().enumerate() {
                let d = (prev + sample_sub_cost(s, tm))
                    .min(row[j + 1] + gt)
                    .min(row[j] + sample_del_cost(s));
                prev = row[j + 1];
                row[j + 1] = d;
                least = least.min(d);
            }
            if least > limit {
                return f64::INFINITY;
            }
        }
        row[sample.len()]
    }

    pub struct Sound {
        surface: String,
        targets: Vec<Vec<Mora>>,
    }

    impl Sound {
        pub fn new(alias: &str, readings: &[String]) -> Result<Self> {
            let surface = normalize(alias);
            let mut targets = Vec::new();
            if !readings.is_empty() {
                for r in readings.iter().filter(|s| !s.is_empty()) {
                    let m = kana_to_morae(r);
                    if !m.is_empty() {
                        targets.push(m);
                    }
                }
            } else {
                let m = text_to_morae(&surface)?;
                if !m.is_empty() {
                    targets.push(m);
                }
            }
            Ok(Self { surface, targets })
        }

        fn exact_error(
            &self,
            sample: &[SampleMora],
            tol_scale: f64,
            row: &mut Vec<f64>,
        ) -> Option<f64> {
            let sc = core_len_sample(sample);
            let mut best: Option<f64> = None;
            for target in &self.targets {
                let tc = core_len_morae(target);
                if !core_compatible(sc, tc) {
                    continue;
                }
                let tol = eff_tolerance(target.len(), tol_scale);
                if tol < 0.0 {
                    continue;
                }
                let max_len = sample.len().max(target.len());
                let limit = tol * max_len as f64 + 1e-9;
                if sample.len().abs_diff(target.len()) as f64 * 0.20 > limit {
                    continue;
                }
                let dist = bounded_distance_sample(sample, target, limit, row);
                if dist <= limit {
                    let e = dist / max_len as f64;
                    best = Some(best.map_or(e, |b| b.min(e)));
                }
            }
            best
        }
    }

    struct Reading {
        offset: usize,
        len: usize,
        shared: usize,
        core: usize,
        item: usize,
        term: usize,
    }

    pub struct Index {
        morae: Vec<Mora>,
        ids: Vec<u32>,
        readings: Vec<Reading>,
        /// Per id: the readings that begin with everything up to and including it.
        branches: Vec<crate::Branch>,
        max_morae: usize,
    }

    #[derive(Clone, Copy)]
    struct Window {
        len: usize,
        end_pos: usize,
        tok_j: usize,
        prev_end: Option<usize>,
    }

    #[derive(Clone, Copy)]
    struct SpanCand {
        window: Window,
        item_idx: usize,
        err: f64,
        alternate: bool,
    }

    #[derive(Default)]
    struct Pass {
        costs: HashMap<(Mora, bool), Vec<f64>>,
        subs: Vec<f64>,
        low: Vec<f64>,
        /// Running totals of the cheapest costs of the current reading.
        sums: Vec<f64>,
        del: Vec<f64>,
        core: Vec<usize>,
        rows: Vec<f64>,
    }

    impl Index {
        pub fn build(items: &[Item]) -> Self {
            let mut morae = Vec::new();
            let mut numbers = HashMap::new();
            let mut prefixes = HashMap::new();
            let mut paths = Vec::new();
            for (idx, item) in items.iter().enumerate() {
                let crate::Sound::Ja(sound) = &item.sound else {
                    continue;
                };
                for target in sound.targets.iter().filter(|t| t.len() >= 3) {
                    // First-seen sibling order preserves the original DFS tie break for aliases.
                    let mut prefix = 0;
                    let mut key = Vec::with_capacity(target.len());
                    for &m in target {
                        numbers.entry(m).or_insert_with(|| {
                            morae.push(m);
                            // Other is a Unicode scalar, so the alphabet fits in u32.
                            (morae.len() - 1) as u32
                        });
                        let next = prefixes.len() + 1;
                        prefix = *prefixes.entry((prefix, m)).or_insert(next);
                        key.push(prefix);
                    }
                    paths.push((key, idx, target));
                }
            }
            paths.sort_by(|a, b| a.0.cmp(&b.0));
            let mut ids = Vec::new();
            let mut readings = Vec::with_capacity(paths.len());
            let mut previous: &[Mora] = &[];
            let mut max_morae = 0;
            for (_, item, target) in paths {
                let shared = previous
                    .iter()
                    .zip(target)
                    .take_while(|(a, b)| a == b)
                    .count();
                readings.push(Reading {
                    offset: ids.len(),
                    len: target.len(),
                    shared,
                    core: core_len_morae(target),
                    item,
                    term: items[item].id,
                });
                ids.extend(target.iter().map(|m| numbers[m]));
                previous = target;
                max_morae = max_morae.max(target.len());
            }
            let branches = crate::branches(readings.iter().map(|r| (r.shared, r.len)));
            Self {
                morae,
                ids,
                readings,
                branches,
                max_morae,
            }
        }

        fn search_windows(
            &self,
            sample: &[SampleMora],
            windows: &[Window],
            scale: f64,
            allowed: &[bool],
            pass: &mut Pass,
            out: &mut Vec<(usize, SpanCand)>,
        ) {
            let Some(last) = windows.last() else { return };
            let n = last.len;
            let width = n + 1;
            pass.rows.resize(width, 0.0);
            pass.subs.resize(self.morae.len() * n, 0.0);
            pass.low.clear();
            pass.low.extend(self.morae.iter().copied().map(gap_cost));
            pass.del.clear();
            pass.core.clear();
            pass.core.push(0);
            for (j, &s) in sample[..n].iter().enumerate() {
                pass.del.push(sample_del_cost(s));
                pass.rows[j + 1] = pass.rows[j] + pass.del[j];
                pass.core
                    .push(pass.core[j] + core_len_sample(&sample[j..=j]));
                // Bound the cache even for inputs with many distinct non-kana characters.
                if pass.costs.len() >= 512 {
                    pass.costs.clear();
                }
                let costs = pass
                    .costs
                    .entry((s.mora, s.from_particle))
                    .or_insert_with(|| self.morae.iter().map(|&m| sample_sub_cost(s, m)).collect());
                for (id, &cost) in costs.iter().enumerate() {
                    pass.subs[id * n + j] = cost;
                    pass.low[id] = pass.low[id].min(cost);
                }
            }

            let limit = |len: usize| eff_tolerance(len, scale) * n.max(len) as f64 + 2e-9;
            pass.sums.clear();
            pass.sums.push(0.0);
            let mut done = 0;
            let mut next = 0;
            'readings: while let Some(r) = self.readings.get(next) {
                next += 1;
                // Skipped readings can shorten the prefix shared with the last computed row.
                done = done.min(r.shared);
                pass.sums.truncate(r.shared + 1);
                let ids = &self.ids[r.offset..r.offset + r.len];
                let branches = &self.branches[r.offset..r.offset + r.len];
                // Each target mora must pay at least its cheapest gap or substitution.
                let mut bound = pass.sums[pass.sums.len() - 1];
                for depth in pass.sums.len() - 1..r.len {
                    bound += pass.low[ids[depth] as usize];
                    pass.sums.push(bound);
                    if bound > limit(branches[depth].longest) {
                        next = branches[depth].end;
                        continue 'readings;
                    }
                }
                let tol = eff_tolerance(r.len, scale);
                let limit_here = limit(r.len);
                if bound > limit_here || !allowed[r.term] {
                    continue;
                }
                for (&id, branch) in ids.iter().zip(branches).skip(done) {
                    let id = id as usize;
                    let gap = gap_cost(self.morae[id]);
                    let subs = &pass.subs[id * n..][..n];
                    let del = &pass.del[..n];
                    if pass.rows.len() < (done + 2) * width {
                        pass.rows.resize((done + 2) * width, 0.0);
                    }
                    let (prev, rest) = pass.rows[done * width..].split_at_mut(width);
                    let row = &mut rest[..width];
                    let mut left = prev[0] + gap;
                    row[0] = left;
                    let mut least = left;
                    for j in 0..n {
                        left = (prev[j] + subs[j])
                            .min(prev[j + 1] + gap)
                            .min(left + del[j]);
                        row[j + 1] = left;
                        least = least.min(left);
                    }
                    done += 1;
                    if least > limit(branch.longest) {
                        next = branch.end;
                        continue 'readings;
                    }
                    if least > limit_here {
                        break;
                    }
                }
                if done < r.len {
                    continue;
                }
                for &window in windows {
                    let dist = pass.rows[done * width + window.len];
                    let len = window.len.max(r.len) as f64;
                    if dist <= tol * len + 1e-9 && core_compatible(pass.core[window.len], r.core) {
                        out.push((
                            r.term,
                            SpanCand {
                                window,
                                item_idx: r.item,
                                err: dist / len,
                                alternate: scale < 1.0,
                            },
                        ));
                    }
                }
            }
        }
    }

    pub fn expand(_term: &str, _cfg: &mut Config) -> Result<()> {
        Ok(())
    }

    type Analysis = Rc<(Vec<usize>, Vec<JaToken>)>;

    /// Morphological analyses of the short strings the residual rules compare.
    /// Near-identical terms ask about the same few strings for every candidate.
    #[derive(Default)]
    struct Memo {
        tokens: HashMap<String, Analysis>,
        morae: HashMap<String, Rc<Vec<Mora>>>,
    }

    impl Memo {
        // Keeps memory flat on very long inputs.
        const MAX: usize = 1 << 14;

        fn tokenize(&mut self, s: &str) -> Result<Analysis> {
            if let Some(hit) = self.tokens.get(s) {
                return Ok(hit.clone());
            }
            let b = boundaries(s);
            let toks = tokenize(s, &b)?;
            let value = Rc::new((b, toks));
            if self.tokens.len() >= Self::MAX {
                self.tokens.clear();
            }
            self.tokens.insert(s.to_owned(), value.clone());
            Ok(value)
        }

        fn morae(&mut self, s: &str) -> Result<Rc<Vec<Mora>>> {
            if let Some(hit) = self.morae.get(s) {
                return Ok(hit.clone());
            }
            let value = Rc::new(text_to_morae(s)?);
            if self.morae.len() >= Self::MAX {
                self.morae.clear();
            }
            self.morae.insert(s.to_owned(), value.clone());
            Ok(value)
        }
    }

    fn residual_tolerance(rem_len: usize, tol_scale: f64) -> f64 {
        match rem_len {
            0 => -1.0,
            // Short 1-2 mora residuals (e.g. 駅, 方, 法, 名, 橋) require exact homophone.
            1..=2 => 0.0,
            _ => eff_tolerance(rem_len, tol_scale),
        }
    }

    fn compare_residual_morae(
        sample: &[SampleMora],
        target: &[Mora],
        tol_scale: f64,
        row: &mut Vec<f64>,
    ) -> Option<f64> {
        if sample.is_empty() || target.is_empty() {
            return None;
        }
        let tol = residual_tolerance(target.len(), tol_scale);
        if tol < 0.0 {
            return None;
        }
        let sc = core_len_sample(sample);
        let tc = core_len_morae(target);
        if target.len() <= 2 {
            if sc != tc {
                return None;
            }
        } else if !core_compatible(sc, tc) {
            return None;
        }
        let max_len = sample.len().max(target.len());
        let limit = tol * max_len as f64 + 1e-9;
        if sample.len().abs_diff(target.len()) as f64 * 0.20 > limit {
            return None;
        }
        let dist = bounded_distance_sample(sample, target, limit, row);
        (dist <= limit).then_some(dist / max_len as f64)
    }

    fn collect_segment_mora_options(tokens: &[JaToken]) -> Vec<Vec<Mora>> {
        let mut primary = Vec::new();
        for tok in tokens {
            for &m in &tok.morae {
                push_mora(&mut primary, m);
            }
        }
        let mut opts = vec![primary];
        for (k, tok) in tokens.iter().enumerate() {
            for alt in &tok.alt_morae {
                let mut buf = Vec::new();
                for (idx, t) in tokens.iter().enumerate() {
                    let src = if idx == k { alt } else { &t.morae };
                    for &m in src {
                        push_mora(&mut buf, m);
                    }
                }
                if !buf.is_empty() && !opts.contains(&buf) {
                    opts.push(buf);
                }
            }
        }
        opts
    }

    fn derive_target_residuals(
        sound: &Sound,
        prefix_opts: &[Vec<Mora>],
        suffix_opts: &[Vec<Mora>],
        target_rem_str: &str,
        memo: &mut Memo,
    ) -> Result<Vec<Vec<Mora>>> {
        let mut out = Vec::new();
        let has_pre = !prefix_opts.is_empty();
        let has_suf = !suffix_opts.is_empty();
        for target in &sound.targets {
            let pre_lens: Vec<usize> = if has_pre {
                prefix_opts
                    .iter()
                    .filter(|p| !p.is_empty() && target.starts_with(p))
                    .map(Vec::len)
                    .collect()
            } else {
                vec![0]
            };
            let suf_lens: Vec<usize> = if has_suf {
                suffix_opts
                    .iter()
                    .filter(|s| !s.is_empty() && target.ends_with(s))
                    .map(Vec::len)
                    .collect()
            } else {
                vec![0]
            };
            for &pl in &pre_lens {
                for &sl in &suf_lens {
                    if pl + sl < target.len() {
                        let slice = target[pl..target.len() - sl].to_vec();
                        if !slice.is_empty() && !out.contains(&slice) {
                            out.push(slice);
                        }
                    }
                }
            }
        }
        if out.is_empty() {
            let m = memo.morae(target_rem_str)?;
            if !m.is_empty() {
                out.push(m.to_vec());
            }
        }
        Ok(out)
    }

    // The same spelling can have different token boundaries, readings or particle roles.
    // Include the following token's effect on the tail, but ignore absolute positions.
    fn same_residual_input(
        text: &str,
        b: &[usize],
        tokens: &[JaToken],
        a: (usize, Window),
        z: (usize, Window),
    ) -> bool {
        let span = |(i, w): (usize, Window)| {
            let start = tokens[i].start;
            let tail = &tokens[w.tok_j];
            let follows = tokens
                .get(w.tok_j + 1)
                .is_some_and(|t| t.start == tail.end && t.follows_name);
            (
                &text[b[start]..b[w.end_pos]],
                w.tok_j - i,
                w.end_pos != tail.end,
                follows,
            )
        };
        span(a) == span(z)
            && tokens[a.0..=a.1.tok_j]
                .iter()
                .zip(&tokens[z.0..=z.1.tok_j])
                .all(|(x, y)| {
                    x.end - x.start == y.end - y.start
                        && x.is_particle == y.is_particle
                        && x.is_aux == y.is_aux
                        && x.is_common_word == y.is_common_word
                        && x.is_tail_kana == y.is_tail_kana
                        && x.merged_tail_mora == y.merged_tail_mora
                        && x.morae == y.morae
                        && x.alt_morae == y.alt_morae
                })
    }

    /// Rules 1, 2, 4, 5: When a candidate window shares a kanji literal prefix
    /// or suffix with the target term/alias, verify the differing residual segment
    /// independently against its own length-appropriate tolerance, particle rules,
    /// and common-word guard.
    #[allow(clippy::too_many_arguments)]
    fn residual_guard(
        norm_text: &str,
        norm_b: &[usize],
        tokens: &[JaToken],
        i: usize,
        best_j: usize,
        best_end: usize,
        sound: &Sound,
        aux_row: &mut Vec<f64>,
        memo: &mut Memo,
    ) -> Result<bool> {
        let win_start_byte = norm_b[tokens[i].start];
        let win_end_byte = norm_b[best_end];
        let win_str = &norm_text[win_start_byte..win_end_byte];
        let target_surf = sound.surface.as_str();
        if win_str == target_surf {
            return Ok(true);
        }

        let is_fused_tail = best_end != tokens[best_j].end;
        let full_end_j = if is_fused_tail { best_j - 1 } else { best_j };

        // 1. Try token-aligned literal prefix & suffix sharing (at least one kanji).
        let mut pre_tok_end: Option<usize> = None; // inclusive token index
        for p in i..=full_end_j {
            if !is_fused_tail && p == full_end_j {
                break;
            }
            let prefix = &norm_text[win_start_byte..norm_b[tokens[p].end]];
            if prefix.len() < target_surf.len()
                && target_surf.starts_with(prefix)
                && prefix.chars().any(pinyin::han)
            {
                pre_tok_end = Some(p);
            }
        }

        let rem_tok_start = pre_tok_end.map_or(i, |p| p + 1);
        let pre_bytes = pre_tok_end.map_or(0, |p| norm_b[tokens[p].end] - win_start_byte);

        let mut suf_tok_start: Option<usize> = None; // inclusive token index
        if !is_fused_tail && rem_tok_start <= full_end_j {
            for s in (rem_tok_start + 1)..=full_end_j {
                let suffix = &norm_text[norm_b[tokens[s].start]..win_end_byte];
                if pre_bytes + suffix.len() < target_surf.len()
                    && target_surf[pre_bytes..].ends_with(suffix)
                    && suffix.chars().any(pinyin::han)
                {
                    suf_tok_start = Some(s);
                    break;
                }
            }
        }

        if pre_tok_end.is_some() || suf_tok_start.is_some() {
            let rem_tok_end_incl = suf_tok_start.map_or(full_end_j, |s| s - 1);
            let suf_bytes = suf_tok_start.map_or(0, |s| win_end_byte - norm_b[tokens[s].start]);
            let target_rem_str = &target_surf[pre_bytes..target_surf.len() - suf_bytes];
            if target_rem_str.is_empty() {
                return Ok(false);
            }

            let prefix_opts = match pre_tok_end {
                Some(p) => collect_segment_mora_options(&tokens[i..=p]),
                None => vec![],
            };
            let suffix_opts = match suf_tok_start {
                Some(s) => collect_segment_mora_options(&tokens[s..=full_end_j]),
                None => vec![],
            };
            let target_rems =
                derive_target_residuals(sound, &prefix_opts, &suffix_opts, target_rem_str, memo)?;
            if target_rems.is_empty() {
                return Ok(false);
            }

            // Build sample residual morae (preserving fused tail kana if present).
            let rem_slice = if rem_tok_start <= rem_tok_end_incl {
                &tokens[rem_tok_start..=rem_tok_end_incl]
            } else {
                &[]
            };
            let mut rem_sample: Vec<SampleMora> = Vec::new();
            for (idx, tok) in rem_slice.iter().enumerate() {
                let is_absorbed_tail = !is_fused_tail
                    && suf_tok_start.is_none()
                    && rem_tok_start + idx == full_end_j
                    && tok.is_tail_kana
                    && tokens
                        .get(full_end_j + 1)
                        .is_some_and(|n| n.start == tok.end && n.follows_name);
                let fp = tok.is_particle && !is_absorbed_tail;
                for &m in &tok.morae {
                    push_sample_mora(&mut rem_sample, m, fp);
                }
            }
            if is_fused_tail && let Some(tm) = tokens[best_j].merged_tail_mora {
                push_sample_mora(&mut rem_sample, tm, false);
            }

            let mut best_rem_err: Option<f64> = None;
            for tr in &target_rems {
                if let Some(e) = compare_residual_morae(&rem_sample, tr, 1.0, aux_row) {
                    best_rem_err = Some(best_rem_err.map_or(e, |b| b.min(e)));
                }
            }
            // Also check single-token IPADIC alternate readings within the residual segment.
            let mut alt_rem = Vec::new();
            for (k, tok) in rem_slice.iter().enumerate() {
                if tok.alt_morae.is_empty() {
                    continue;
                }
                for alt in &tok.alt_morae {
                    alt_rem.clear();
                    for (idx, t) in rem_slice.iter().enumerate() {
                        let fp = t.is_particle;
                        let src = if idx == k { alt } else { &t.morae };
                        for &m in src {
                            push_sample_mora(&mut alt_rem, m, fp);
                        }
                    }
                    if is_fused_tail && let Some(tm) = tokens[best_j].merged_tail_mora {
                        push_sample_mora(&mut alt_rem, tm, false);
                    }
                    for tr in &target_rems {
                        if let Some(e) = compare_residual_morae(&alt_rem, tr, 0.45, aux_row) {
                            best_rem_err = Some(best_rem_err.map_or(e, |b| b.min(e)));
                        }
                    }
                }
            }

            let Some(rem_err) = best_rem_err else {
                return Ok(false);
            };
            let is_exact_homophone = rem_err <= 1e-9;

            // Rule 2: Residual contains particle or auxiliary verb without matching kana
            // in the target residual -> reject unless exact homophone (e.g. 星の源 -> 星野源).
            let rem_has_particle_or_aux = rem_slice.iter().enumerate().any(|(idx, tok)| {
                let is_absorbed_tail = !is_fused_tail
                    && suf_tok_start.is_none()
                    && rem_tok_start + idx == full_end_j
                    && tok.is_tail_kana
                    && tokens
                        .get(full_end_j + 1)
                        .is_some_and(|n| n.start == tok.end && n.follows_name);
                (tok.is_particle && !is_absorbed_tail) || tok.is_aux
            });
            if rem_has_particle_or_aux
                && !target_rem_str.chars().any(is_kana)
                && !is_exact_homophone
            {
                return Ok(false);
            }

            // Rule 4: Residual is a single known common dictionary word and not exact homophone.
            if !is_fused_tail
                && rem_slice.len() == 1
                && rem_slice[0].is_common_word
                && !is_exact_homophone
            {
                return Ok(false);
            }
            return Ok(true);
        }

        // 2. Compound-token fallback (e.g. 東京港 vs 東京駅, 会社名 vs 会社法,
        // 日本人観光 vs 日本銀行 when a compound token embeds the target's kanji
        // prefix/suffix without splitting on the same boundary).
        if !is_fused_tail {
            let mut win_morae = Vec::new();
            for tok in &tokens[i..=full_end_j] {
                for &m in &tok.morae {
                    push_sample_mora(&mut win_morae, m, tok.is_particle);
                }
            }
            let win_plain: Vec<Mora> = win_morae.iter().map(|s| s.mora).collect();

            let analysis = memo.tokenize(target_surf)?;
            let (tb, t_toks) = &*analysis;
            if t_toks.len() >= 2 {
                // Prefix of target tokens shared with window
                let mut split_pre: Option<usize> = None;
                for p in 0..t_toks.len() - 1 {
                    let prefix = &target_surf[..tb[t_toks[p].end]];
                    if prefix.len() < win_str.len()
                        && win_str.starts_with(prefix)
                        && prefix.chars().any(pinyin::han)
                    {
                        split_pre = Some(p);
                    }
                }
                if let Some(p) = split_pre {
                    let pre_len = tb[t_toks[p].end];
                    let win_rem = &win_str[pre_len..];
                    let tgt_rem = &target_surf[pre_len..];
                    return check_compound_residual(
                        &win_morae,
                        &win_plain,
                        win_rem,
                        tgt_rem,
                        sound,
                        &collect_segment_mora_options(&t_toks[..=p]),
                        &[],
                        aux_row,
                        memo,
                    );
                }
                // Suffix of target tokens shared with window
                let mut split_suf: Option<usize> = None;
                for s in 1..t_toks.len() {
                    let suffix = &target_surf[tb[t_toks[s].start]..];
                    if suffix.len() < win_str.len()
                        && win_str.ends_with(suffix)
                        && suffix.chars().any(pinyin::han)
                    {
                        split_suf = Some(s);
                        break;
                    }
                }
                if let Some(s) = split_suf {
                    let suf_bytes = target_surf.len() - tb[t_toks[s].start];
                    let win_rem = &win_str[..win_str.len() - suf_bytes];
                    let tgt_rem = &target_surf[..target_surf.len() - suf_bytes];
                    return check_compound_residual(
                        &win_morae,
                        &win_plain,
                        win_rem,
                        tgt_rem,
                        sound,
                        &[],
                        &collect_segment_mora_options(&t_toks[s..]),
                        aux_row,
                        memo,
                    );
                }
            }

            // 2b. Shared >= 2-kanji compound prefix/suffix even when IPADIC stores
            // both the target and the leading/trailing window word as single tokens
            // (e.g. 日本人+観光 vs single-token 日本銀行). Only splits when the
            // shared prefix/suffix reading aligns with both window and target morae.
            let mut common_pre_ends = Vec::new();
            let mut byte_pos = 0usize;
            for (wc, tc) in win_str.chars().zip(target_surf.chars()) {
                if wc != tc {
                    break;
                }
                byte_pos += wc.len_utf8();
                if byte_pos < win_str.len() && byte_pos < target_surf.len() {
                    common_pre_ends.push(byte_pos);
                }
            }
            for &end_b in common_pre_ends.iter().rev() {
                let pre = &win_str[..end_b];
                if pre.chars().filter(|&c| pinyin::han(c)).count() < 2 {
                    break;
                }
                let pre_opts = collect_segment_mora_options(&memo.tokenize(pre)?.1);
                let aligns = pre_opts.iter().any(|p| {
                    !p.is_empty()
                        && p.len() < win_plain.len()
                        && win_plain.starts_with(p)
                        && sound
                            .targets
                            .iter()
                            .any(|t| p.len() < t.len() && t.starts_with(p))
                });
                if aligns {
                    return check_compound_residual(
                        &win_morae,
                        &win_plain,
                        &win_str[end_b..],
                        &target_surf[end_b..],
                        sound,
                        &pre_opts,
                        &[],
                        aux_row,
                        memo,
                    );
                }
            }

            let mut common_suf_lens = Vec::new();
            let mut suf_bytes = 0usize;
            for (wc, tc) in win_str.chars().rev().zip(target_surf.chars().rev()) {
                if wc != tc {
                    break;
                }
                suf_bytes += wc.len_utf8();
                if suf_bytes < win_str.len() && suf_bytes < target_surf.len() {
                    common_suf_lens.push(suf_bytes);
                }
            }
            for &suf_b in common_suf_lens.iter().rev() {
                let suf = &win_str[win_str.len() - suf_b..];
                if suf.chars().filter(|&c| pinyin::han(c)).count() < 2 {
                    break;
                }
                let suf_opts = collect_segment_mora_options(&memo.tokenize(suf)?.1);
                let aligns = suf_opts.iter().any(|s| {
                    !s.is_empty()
                        && s.len() < win_plain.len()
                        && win_plain.ends_with(s)
                        && sound
                            .targets
                            .iter()
                            .any(|t| s.len() < t.len() && t.ends_with(s))
                });
                if aligns {
                    return check_compound_residual(
                        &win_morae,
                        &win_plain,
                        &win_str[..win_str.len() - suf_b],
                        &target_surf[..target_surf.len() - suf_b],
                        sound,
                        &[],
                        &suf_opts,
                        aux_row,
                        memo,
                    );
                }
            }
        }

        Ok(true)
    }

    #[allow(clippy::too_many_arguments)]
    fn check_compound_residual(
        win_morae: &[SampleMora],
        win_plain: &[Mora],
        win_rem: &str,
        tgt_rem: &str,
        sound: &Sound,
        prefix_opts: &[Vec<Mora>],
        suffix_opts: &[Vec<Mora>],
        aux_row: &mut Vec<f64>,
        memo: &mut Memo,
    ) -> Result<bool> {
        let target_rems = derive_target_residuals(sound, prefix_opts, suffix_opts, tgt_rem, memo)?;
        if target_rems.is_empty() {
            return Ok(false);
        }
        let mut sample_rems: Vec<Vec<SampleMora>> = Vec::new();
        for p in prefix_opts {
            if !p.is_empty() && p.len() < win_plain.len() && win_plain.starts_with(p) {
                sample_rems.push(win_morae[p.len()..].to_vec());
            }
        }
        for s in suffix_opts {
            if !s.is_empty() && s.len() < win_plain.len() && win_plain.ends_with(s) {
                sample_rems.push(win_morae[..win_morae.len() - s.len()].to_vec());
            }
        }
        let analysis = memo.tokenize(win_rem)?;
        let w_toks = &analysis.1;
        if sample_rems.is_empty() {
            if w_toks.is_empty() {
                return Ok(false);
            }
            let mut rem_sample = Vec::new();
            for tok in w_toks {
                for &m in &tok.morae {
                    push_sample_mora(&mut rem_sample, m, tok.is_particle);
                }
            }
            sample_rems.push(rem_sample);
        }
        let mut best_err: Option<f64> = None;
        for sr in &sample_rems {
            for tr in &target_rems {
                if let Some(e) = compare_residual_morae(sr, tr, 1.0, aux_row) {
                    best_err = Some(best_err.map_or(e, |b| b.min(e)));
                }
            }
        }
        let Some(err) = best_err else {
            return Ok(false);
        };
        if err > 1e-9 {
            if w_toks.iter().any(|t| t.is_particle || t.is_aux) && !tgt_rem.chars().any(is_kana) {
                return Ok(false);
            }
            if w_toks.len() == 1 && w_toks[0].is_common_word {
                return Ok(false);
            }
        }
        Ok(true)
    }

    #[allow(clippy::too_many_arguments)]
    pub fn fuzzy(
        scan: &mut Scan,
        norm_text: &str,
        norm_b: &[usize],
        items: &[Item],
        index: &Index,
        tokens: &[JaToken],
        norm_busy: &[bool],
        orig_pos: &[usize],
    ) -> Result<()> {
        if index.max_morae == 0 || tokens.is_empty() {
            return Ok(());
        }
        let max_window_morae = index.max_morae + 3;
        let mut pass = Pass::default();
        let mut windows = Vec::new();
        let mut window_morae: Vec<SampleMora> = Vec::with_capacity(max_window_morae + 4);
        let mut alt_buf: Vec<SampleMora> = Vec::with_capacity(max_window_morae + 4);

        let mut aux_row: Vec<f64> = Vec::new();
        let mut memo = Memo::default();
        // Keep at most one rejected context per alias, independent of transcript length.
        let mut rejected = vec![None; items.len()];

        // Candidates of the current start position, by term id.
        let mut cands: Vec<(usize, SpanCand)> = Vec::new();
        let mut by_end: Vec<SpanCand> = Vec::new();
        let mut accepted: Vec<(usize, f64)> = Vec::new();

        for i in 0..tokens.len() {
            if tokens[i].is_boundary_block || tokens[i].is_bad_start {
                continue;
            }
            let start = tokens[i].start;
            window_morae.clear();

            cands.clear();
            accepted.clear();
            windows.clear();

            for j in i..tokens.len() {
                if tokens[j].is_boundary_block {
                    break;
                }
                if j > i && tokens[j].start != tokens[j - 1].end {
                    break;
                }
                // 東京へ行く is a clause, however close it sounds to 東京駅.
                if j > i && tokens[j].is_verb && tokens[j - 1].is_case_particle {
                    break;
                }
                // Names do not contain を before an ordinary word: ことを気 is not 京都駅.
                if j > i && tokens[j].is_common_word && tokens[j - 1].is_object_particle {
                    break;
                }
                let tail_before_particle = j > i
                    && tokens[j].is_tail_kana
                    && tokens
                        .get(j + 1)
                        .is_some_and(|n| n.start == tokens[j].end && n.follows_name);

                let cur_from_particle = tokens[j].is_particle && !tail_before_particle;
                let prev_len = window_morae.len();
                for &m in &tokens[j].morae {
                    push_sample_mora(&mut window_morae, m, cur_from_particle);
                }
                if window_morae.len() > max_window_morae {
                    break;
                }

                let valid_end = if !tokens[j].is_bad_end {
                    !(i == j && tokens[i].is_common_word)
                } else {
                    tail_before_particle
                };
                if !valid_end {
                    if tokens[j].is_particle && !cur_from_particle {
                        for sm in &mut window_morae[prev_len..] {
                            sm.from_particle = true;
                        }
                    }
                    continue;
                }

                let end = tokens[j].end;
                let prev_end = if tail_before_particle {
                    Some(tokens[j - 1].end)
                } else {
                    None
                };
                if norm_busy[start..end].contains(&true) {
                    if tokens[j].is_particle && !cur_from_particle {
                        for sm in &mut window_morae[prev_len..] {
                            sm.from_particle = true;
                        }
                    }
                    continue;
                }

                let window = Window {
                    len: window_morae.len(),
                    end_pos: end,
                    tok_j: j,
                    prev_end,
                };
                if window.len >= 3 {
                    // Tail particles regain their deletion restriction in longer windows.
                    if tail_before_particle {
                        index.search_windows(
                            &window_morae,
                            &[window],
                            1.0,
                            &scan.allowed,
                            &mut pass,
                            &mut cands,
                        );
                    } else {
                        windows.push(window);
                    }
                }

                // Item 5: If the next token is a fused 2-kana (お/を/わ/は + particle) like おの,
                // evaluate absorbing only the first kana while keeping the particle intact.
                if !tail_before_particle
                    && let Some(next_tok) = tokens.get(j + 1)
                    && next_tok.start == end
                    && let Some(tail_m) = next_tok.merged_tail_mora
                {
                    let ext_end = end + 1;
                    if ext_end <= norm_busy.len() && !norm_busy[start..ext_end].contains(&true) {
                        alt_buf.clear();
                        alt_buf.extend_from_slice(&window_morae);
                        push_sample_mora(&mut alt_buf, tail_m, false);
                        if alt_buf.len() >= 3 && alt_buf.len() <= max_window_morae {
                            let extended = Window {
                                len: alt_buf.len(),
                                end_pos: ext_end,
                                tok_j: j + 1,
                                prev_end: Some(end),
                            };
                            index.search_windows(
                                &alt_buf,
                                &[extended],
                                1.0,
                                &scan.allowed,
                                &mut pass,
                                &mut cands,
                            );
                        }
                    }
                }

                // Check IPADIC homograph alternate readings (strict threshold).
                for k in i..=j {
                    if tokens[k].alt_morae.is_empty() {
                        continue;
                    }
                    for alt in &tokens[k].alt_morae {
                        alt_buf.clear();
                        for (idx, tok) in tokens[i..=j].iter().enumerate() {
                            let is_tail_slot = tail_before_particle && i + idx == j;
                            let fp = tok.is_particle && !is_tail_slot;
                            let src = if i + idx == k { alt } else { &tok.morae };
                            for &m in src {
                                push_sample_mora(&mut alt_buf, m, fp);
                            }
                        }
                        if alt_buf.len() < 3 || alt_buf.len() > max_window_morae {
                            continue;
                        }
                        let alternate = Window {
                            len: alt_buf.len(),
                            ..window
                        };
                        index.search_windows(
                            &alt_buf,
                            &[alternate],
                            0.45,
                            &scan.allowed,
                            &mut pass,
                            &mut cands,
                        );
                    }
                }

                if tokens[j].is_particle && !cur_from_particle {
                    for sm in &mut window_morae[prev_len..] {
                        sm.from_particle = true;
                    }
                }
            }

            index.search_windows(
                &window_morae,
                &windows,
                1.0,
                &scan.allowed,
                &mut pass,
                &mut cands,
            );

            // Item 5: Resolve best span per term for this start position `i`.
            // Terms are tried in dictionary order, so equally close ones resolve the
            // same way on every run.
            cands.sort_by_key(|&(term_id, cand)| (term_id, cand.alternate));
            for group in cands.chunk_by(|a, b| a.0 == b.0) {
                by_end.clear();
                for &(_, cand) in group {
                    match by_end
                        .iter_mut()
                        .find(|e| e.window.end_pos == cand.window.end_pos)
                    {
                        Some(e) if cand.err < e.err => *e = cand,
                        Some(_) => {}
                        None => by_end.push(cand),
                    }
                }

                let valid = by_end.iter().filter(|cand| {
                    cand.window.prev_end.is_none_or(|pe| {
                        by_end
                            .iter()
                            .find(|e| e.window.end_pos == pe)
                            .is_none_or(|prev| cand.err + 1e-9 < prev.err)
                    })
                });

                let Some(&best) = valid.min_by(|a, b| {
                    a.err
                        .partial_cmp(&b.err)
                        .unwrap_or(std::cmp::Ordering::Equal)
                        .then(b.window.end_pos.cmp(&a.window.end_pos))
                }) else {
                    continue;
                };

                let item = &items[best.item_idx];
                let orig_start = orig_pos[start];
                let orig_end = orig_pos[best.window.end_pos];
                // Literal aliases can be promoted ahead of conversions, even from other languages.
                // Keep them independent of the ordinary score race.
                let original = &scan.text[scan.b[orig_start]..scan.b[orig_end]];
                let literal = original.eq_ignore_ascii_case(&item.alias);
                let prior = accepted.iter_mut().find(|(end, _)| *end == orig_end);
                if !literal && let Some((_, score)) = &prior {
                    let cfg = &scan.engine.dict.0[item.id].1;
                    let candidate = best.err - cfg.weight - scan.bonus(cfg, orig_start, orig_end);
                    // Equal scores retain the earlier dictionary entry in Scan::finish.
                    if candidate >= *score {
                        continue;
                    }
                }

                // Item 5: Never leave a stray trailing kana/mora from the same name.
                if best.err > 1e-9
                    && best.window.end_pos == tokens[best.window.tok_j].end
                    && let Some(next_tok) = tokens.get(best.window.tok_j + 1)
                    && next_tok.start == best.window.end_pos
                    && !next_tok.is_boundary_block
                    && next_tok.is_tail_kana
                {
                    // Replacing the name would leave the stray sound behind.
                    if next_tok.is_stray_tail {
                        continue;
                    }
                    let crate::Sound::Ja(sound) = &item.sound else {
                        continue;
                    };
                    let mut ext: Vec<SampleMora> = Vec::new();
                    for tok in &tokens[i..=best.window.tok_j] {
                        for &m in &tok.morae {
                            push_sample_mora(&mut ext, m, tok.is_particle);
                        }
                    }
                    for &m in &next_tok.morae {
                        push_sample_mora(&mut ext, m, false);
                    }
                    if let Some(ext_err) = sound.exact_error(&ext, 1.0, &mut aux_row)
                        && ext_err + 1e-9 < best.err
                    {
                        continue;
                    }
                }

                let context = (i, best.window);
                if rejected[best.item_idx]
                    .is_some_and(|old| same_residual_input(norm_text, norm_b, tokens, old, context))
                {
                    continue;
                }
                // Rules 1, 2, 4, 5: Shared literal prefix/suffix residual-segment check.
                if let crate::Sound::Ja(sound) = &item.sound
                    && !residual_guard(
                        norm_text,
                        norm_b,
                        tokens,
                        i,
                        best.window.tok_j,
                        best.window.end_pos,
                        sound,
                        &mut aux_row,
                        &mut memo,
                    )?
                {
                    rejected[best.item_idx] = Some(context);
                    continue;
                }

                if grapheme_safe(scan.text, scan.b[orig_start], scan.b[orig_end]) {
                    let before = scan.changes.len();
                    scan.add(item, orig_start, orig_end, best.err);
                    // A rejected or already indexed match must not suppress another term.
                    if !literal && let Some(change) = scan.changes.get(before) {
                        if let Some((_, score)) = prior {
                            *score = change.score;
                        } else {
                            accepted.push((orig_end, change.score));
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
        fn shared_windows_match_independent_distances() {
            let mut seed = 0x56a7_u32;
            let mut pick = |n: usize| {
                seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
                (seed >> 8) as usize % n
            };
            let alphabet = kana_to_morae("カガトナッンーイxy");
            let mut targets = vec![kana_to_morae("カガトナx")];
            for _ in 0..80 {
                let mut target = kana_to_morae("カガト");
                for _ in 0..pick(7) {
                    target.push(alphabet[pick(alphabet.len())]);
                }
                targets.push(target);
            }
            let items: Vec<_> = targets
                .iter()
                .enumerate()
                .map(|(id, t)| Item {
                    explicit: false,
                    id,
                    alias: String::new(),
                    len: t.len(),
                    sound: crate::Sound::Ja(Sound {
                        surface: String::new(),
                        targets: vec![t.clone()],
                    }),
                })
                .collect();
            let index = Index::build(&items);
            let mut pass = Pass::default();
            let mut row = Vec::new();
            let mut hits = Vec::new();
            for trial in 0..100 {
                // A unit substitution at length five lands exactly on the normal limit.
                let mut input = if trial == 0 {
                    kana_to_morae("カガトナy")
                } else {
                    targets[pick(targets.len())].clone()
                };
                if trial != 0 {
                    let pos = pick(input.len());
                    input[pos] = alphabet[pick(alphabet.len())];
                    for _ in 0..pick(4) {
                        input.push(alphabet[pick(alphabet.len())]);
                    }
                }
                let sample: Vec<_> = input
                    .into_iter()
                    .map(|mora| SampleMora {
                        mora,
                        from_particle: trial != 0 && pick(7) == 0,
                    })
                    .collect();
                let windows: Vec<_> = (3..=sample.len())
                    .map(|len| Window {
                        len,
                        end_pos: len,
                        tok_j: 0,
                        prev_end: None,
                    })
                    .collect();
                let allowed: Vec<_> = items.iter().map(|_| trial == 0 || pick(4) != 0).collect();
                for scale in [1.0, 0.45] {
                    hits.clear();
                    index.search_windows(&sample, &windows, scale, &allowed, &mut pass, &mut hits);
                    let mut actual: Vec<_> = hits
                        .iter()
                        .map(|&(_, c)| (c.window.len, c.item_idx, c.err.to_bits()))
                        .collect();
                    actual.sort_unstable();
                    let mut expected = Vec::new();
                    for w in &windows {
                        for item in &items {
                            let crate::Sound::Ja(sound) = &item.sound else {
                                unreachable!()
                            };
                            if allowed[item.id]
                                && let Some(err) =
                                    sound.exact_error(&sample[..w.len], scale, &mut row)
                            {
                                expected.push((w.len, item.id, err.to_bits()));
                            }
                        }
                    }
                    assert_eq!(actual, expected, "trial {trial}, scale {scale}");
                }
            }
        }

        #[test]
        fn same_span_respects_weights_keywords_and_dictionary_order() {
            let corrector = Corrector::new(
                Lang::Ja,
                serde_json::json!({
                    "甲": {"reading":["トウキョウダイガク"]},
                    "乙": {"reading":["トウキョウダイガク"], "weight":0.1},
                    "丙": {"reading":["トウキョウダイガク"], "weight":0.1},
                    "丁": {"reading":["トウキョウダイガク"], "keywords":["研究"]},
                }),
            )
            .unwrap();
            for (text, winner) in [
                ("トウキョウダイガク。", "乙"),
                ("トウキョウダイガク。研究", "丁"),
            ] {
                let result = corrector.correct_with_changes(text, false).unwrap();
                assert_eq!(result.changes.len(), 1);
                assert_eq!(result.changes[0].replacement, winner);
            }
        }

        #[test]
        fn mora_normalization_and_particles() {
            assert_eq!(kana_to_morae("そうせき"), kana_to_morae("ソーセキ"));
            assert_eq!(kana_to_morae("しいなりんご"), kana_to_morae("シーナリンゴ"));
            assert_eq!(kana_to_morae("ずじお"), kana_to_morae("づぢを"));
            let text = "東京へは行く";
            let b = boundaries(text);
            let toks = tokenize(text, &b).unwrap();
            let he = toks
                .iter()
                .find(|t| &text[b[t.start]..b[t.end]] == "へ")
                .unwrap();
            let ha = toks
                .iter()
                .find(|t| &text[b[t.start]..b[t.end]] == "は")
                .unwrap();
            assert_eq!(he.morae, kana_to_morae("エ"));
            assert_eq!(ha.morae, kana_to_morae("ワ"));
        }

        #[test]
        fn numbers_and_ascii_in_japanese() {
            assert_eq!(number_to_kana("4"), "ヨン");
            assert_eq!(number_to_kana("10"), "ジュウ");
            assert_eq!(ascii_alpha_to_kana("CNLingo"), "シーエヌリンゴ");
            assert_eq!(ascii_alpha_to_kana("NHK"), "エヌエイチケー");
        }

        #[test]
        fn unicode_normalization_preserves_byte_map() {
            let decomposed = "ニンテント\u{3099}ウ";
            let (norm, map) = normalize_with_map(decomposed);
            assert_eq!(norm, "ニンテンドウ");
            assert_eq!(map.len(), norm.chars().count() + 1);
            assert_eq!(&decomposed[map[4]..map[5]], "ト\u{3099}");
            assert_eq!(map[6], decomposed.len());

            let half = "ﾆﾝﾃﾝﾄﾞｳ";
            let (norm2, map2) = normalize_with_map(half);
            assert_eq!(norm2, "ニンテンドウ");
            assert_eq!(&half[map2[4]..map2[5]], "ﾄﾞ");
            assert_eq!(map2[6], half.len());
        }
    }
}

#[cfg(feature = "ja")]
pub use imp::{Index, Sound, ensure_available, expand};
#[cfg(feature = "ja")]
pub(super) use imp::{fuzzy, tokenize, valid_exact_span};
