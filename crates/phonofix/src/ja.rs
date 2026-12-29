use super::*;

pub(crate) fn is_kana(c: char) -> bool {
    matches!(
        c as u32,
        0x3041..=0x3096 | 0x309D..=0x309F | 0x30A1..=0x30FA | 0x30FD..=0x30FF | 0x31F0..=0x31FF
    )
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
pub fn expand(_term: &str, _cfg: &mut Config) -> Result<()> {
    Err("Japanese support requires the ja feature".into())
}

#[cfg(not(feature = "ja"))]
pub fn ensure_available() -> Result<()> {
    Err("Japanese support requires the ja feature".into())
}

#[cfg(not(feature = "ja"))]
pub fn fuzzy(_scan: &mut Scan, _items: &[Item], _tokens: &[JaToken]) -> Result<()> {
    Err("Japanese support requires the ja feature".into())
}

#[cfg(not(feature = "ja"))]
pub(super) struct JaToken;

#[cfg(not(feature = "ja"))]
pub(super) fn tokenize(_text: &str, _b: &[usize]) -> Result<Vec<JaToken>> {
    Err("Japanese support requires the ja feature".into())
}

#[cfg(not(feature = "ja"))]
pub(super) fn valid_literal_span(_tokens: &[JaToken], _start: usize, _end: usize) -> bool {
    false
}

#[cfg(feature = "ja")]
mod imp {
    use super::*;
    use lindera::dictionary::load_dictionary;
    use lindera::mode::Mode;
    use lindera::segmenter::Segmenter;
    use std::borrow::Cow;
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

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Vowel {
        A,
        I,
        U,
        E,
        O,
    }

    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Mora {
        Cv(Cons, Vowel),
        Long,
        Sokuon,
        N,
        Other(char),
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

    /// Convert a katakana/hiragana string to a normalized mora sequence.
    fn kana_to_morae(s: &str) -> Vec<Mora> {
        let chars: Vec<char> = s.chars().map(to_katakana).collect();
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
        // Normalize vowel lengthening (aa/ii/uu/ee/oo, ou, ei) into Mora::Long.
        if let (Some(Mora::Cv(_, prev_v)), Mora::Cv(Cons::Zero, v)) = (out.last().copied(), m)
            && (prev_v == v || matches!((prev_v, v), (Vowel::O, Vowel::U) | (Vowel::E, Vowel::I)))
        {
            out.push(Mora::Long);
            return;
        }
        // Collapse consecutive Long marks.
        if m == Mora::Long && out.last() == Some(&Mora::Long) {
            return;
        }
        out.push(m);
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

    /// Approximate romaji/English word segment into katakana for mixed-script ASR output.
    fn romaji_word_to_kana(word: &str) -> String {
        let lower = word.to_ascii_lowercase();
        let bytes = lower.as_bytes();
        let mut out = String::new();
        let mut i = 0;
        while i < bytes.len() {
            let rem = &lower[i..];
            // Check 3-letter combinations first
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
            // Check 2-letter CV combinations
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
            // Geminate consonant (e.g. tt, kk)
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
        // Split CamelCase / acronym transitions: e.g. "CNLingo" -> ["CN", "Lingo"].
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

    /// Common Japanese kyūjitai / variant kanji -> shinjitai mapping for single-kanji
    /// reading fallback when a character is missing from IPADIC.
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

    /// Fallback reading for an unknown/OOV token: walk character by character,
    /// turning kana, digits, ASCII letters, and single kanji into katakana/morae.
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
        pub is_bad_start: bool,
        pub is_bad_end: bool,
        pub is_common_word: bool,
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
            let is_bad_start = matches!(pos1, "助詞" | "助動詞" | "接続詞" | "連体詞" | "記号");
            // A non-terminal verb inflection (e.g. 出て's 出) cannot end a proper-noun window.
            let incomplete_verb = pos1 == "動詞" && conj_form != "基本形" && conj_form != "*";
            let is_bad_end = incomplete_verb
                || matches!(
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
            } else if pos1 == "助詞" && surface == "は" {
                kana_to_morae("ワ")
            } else if pos1 == "助詞" && surface == "へ" {
                kana_to_morae("エ")
            } else if pos1 == "助詞" && surface == "を" {
                kana_to_morae("オ")
            } else if surface.bytes().all(|x| x.is_ascii_alphanumeric()) {
                // Always read ASCII letters and digits in Japanese.
                fallback_reading(seg, surface)?
            } else if !pron.is_empty() && pron != "*" {
                kana_to_morae(pron)
            } else if !reading.is_empty() && reading != "*" {
                kana_to_morae(reading)
            } else {
                fallback_reading(seg, surface)?
            };

            let alt_morae = if is_boundary_block || matches!(pos1, "助詞" | "助動詞") {
                vec![]
            } else {
                lookup_alt_morae(seg, surface, &morae)
            };

            out.push(JaToken {
                start,
                end,
                is_boundary_block,
                is_bad_start,
                is_bad_end,
                is_common_word,
                morae,
                alt_morae,
            });
        }
        Ok(out)
    }

    fn text_to_morae(text: &str) -> Result<Vec<Mora>> {
        // Normalize variant kanji (e.g. 髙島屋 -> 高島屋) when deriving a term's reading.
        let normalized: String = text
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

    pub fn valid_literal_span(tokens: &[JaToken], start: usize, end: usize) -> bool {
        let Ok(first) = tokens.binary_search_by_key(&start, |t| t.start) else {
            return false;
        };
        if tokens[first].is_boundary_block || tokens[first].is_bad_start {
            return false;
        }
        for (idx, tok) in tokens.iter().enumerate().skip(first) {
            if tok.is_boundary_block {
                return false;
            }
            if idx > first && tok.start != tokens[idx - 1].end {
                return false;
            }
            if tok.end == end {
                return !tok.is_bad_end;
            }
            if tok.end > end {
                return false;
            }
        }
        false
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
        // Voicing / semi-voicing pairs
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
        // し/ち, す/つ, ち/つ
        if matches!(
            (a, b),
            (Sh, Ch) | (Ch, Sh) | (S, Ts) | (Ts, S) | (Ch, Ts) | (Ts, Ch)
        ) {
            return 0.28;
        }
        // Palatalization / glide variants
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
        // Close place / manner confusions common in Japanese ASR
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

    fn bounded_distance(a: &[Mora], b: &[Mora], limit: f64, row: &mut Vec<f64>) -> f64 {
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

    pub struct Sound {
        targets: Vec<Vec<Mora>>,
        pub max_morae: usize,
    }

    impl Sound {
        pub fn new(alias: &str, readings: &[String]) -> Result<Self> {
            let mut targets = Vec::new();
            if !readings.is_empty() {
                for r in readings.iter().filter(|s| !s.is_empty()) {
                    let m = kana_to_morae(r);
                    if !m.is_empty() {
                        targets.push(m);
                    }
                }
            } else {
                let m = text_to_morae(alias)?;
                if !m.is_empty() {
                    targets.push(m);
                }
            }
            let max_morae = targets.iter().map(Vec::len).max().unwrap_or(0);
            Ok(Self { targets, max_morae })
        }

        fn error(&self, sample: &[Mora], tol_scale: f64, row: &mut Vec<f64>) -> Option<f64> {
            let mut best: Option<f64> = None;
            for target in &self.targets {
                if let Some(e) = compare_morae(sample, target, tol_scale, row) {
                    best = Some(best.map_or(e, |b| b.min(e)));
                }
            }
            best
        }
    }

    fn core_len(morae: &[Mora]) -> usize {
        morae
            .iter()
            .filter(|m| !matches!(m, Mora::Long | Mora::Sokuon | Mora::N))
            .count()
    }

    fn compare_morae(
        sample: &[Mora],
        target: &[Mora],
        tol_scale: f64,
        row: &mut Vec<f64>,
    ) -> Option<f64> {
        if sample.is_empty() || target.is_empty() {
            return None;
        }
        let sc = core_len(sample);
        let tc = core_len(target);
        let core_diff = sc.abs_diff(tc);
        if core_diff > 1 && (core_diff > 2 || core_diff * 4 > tc) {
            return None;
        }
        let max_len = sample.len().max(target.len());
        let base_tol: f64 = match target.len() {
            0..=2 => return None,
            3 => 0.05,
            4 => 0.14,
            5 => 0.20,
            6 => 0.20,
            _ => 0.22,
        };
        let tolerance = if tol_scale < 1.0 {
            (base_tol * tol_scale).min(0.10)
        } else {
            base_tol
        };
        let limit = tolerance * max_len as f64 + 1e-9;
        let diff = sample.len().abs_diff(target.len());
        if diff as f64 * 0.20 > limit {
            return None;
        }
        let dist = bounded_distance(sample, target, limit, row);
        if dist > limit {
            return None;
        }
        Some(dist / max_len as f64)
    }

    pub fn expand(_term: &str, _cfg: &mut Config) -> Result<()> {
        Ok(())
    }

    pub fn fuzzy(scan: &mut Scan, items: &[Item], tokens: &[JaToken]) -> Result<()> {
        let targets: Vec<(&Item, &Sound)> = items
            .iter()
            .filter_map(|item| {
                let crate::Sound::Ja(sound) = &item.sound else {
                    return None;
                };
                (scan.allowed[item.id] && !sound.targets.is_empty()).then_some((item, sound))
            })
            .collect();
        if targets.is_empty() || tokens.is_empty() {
            return Ok(());
        }
        let max_morae = targets.iter().map(|(_, s)| s.max_morae).max().unwrap_or(0) + 3;
        let mut row = Vec::new();
        let mut window_morae = Vec::with_capacity(max_morae + 4);
        let mut alt_buf = Vec::with_capacity(max_morae + 4);
        for i in 0..tokens.len() {
            if tokens[i].is_boundary_block || tokens[i].is_bad_start {
                continue;
            }
            let start = tokens[i].start;
            window_morae.clear();
            for j in i..tokens.len() {
                if tokens[j].is_boundary_block {
                    break;
                }
                if j > i && tokens[j].start != tokens[j - 1].end {
                    break;
                }
                for &m in &tokens[j].morae {
                    push_mora(&mut window_morae, m);
                }
                if window_morae.len() > max_morae {
                    break;
                }
                // Never swallow a trailing particle, auxiliary verb, prefix, etc.
                if tokens[j].is_bad_end {
                    continue;
                }
                // Never replace a window that is just a single known common noun/verb token.
                if i == j && tokens[i].is_common_word {
                    continue;
                }
                let end = tokens[j].end;
                if scan.busy[start..end].contains(&true) {
                    continue;
                }
                if window_morae.len() >= 3 {
                    for &(item, sound) in &targets {
                        if let Some(err) = sound.error(&window_morae, 1.0, &mut row) {
                            scan.add(item, start, end, err);
                        }
                    }
                }
                // Check IPADIC homograph alternate readings (strict threshold to prevent false positives).
                for k in i..=j {
                    if tokens[k].alt_morae.is_empty() {
                        continue;
                    }
                    for alt in &tokens[k].alt_morae {
                        alt_buf.clear();
                        for (idx, tok) in tokens[i..=j].iter().enumerate() {
                            let src = if i + idx == k { alt } else { &tok.morae };
                            for &m in src {
                                push_mora(&mut alt_buf, m);
                            }
                        }
                        if alt_buf.len() < 3 || alt_buf.len() > max_morae {
                            continue;
                        }
                        for &(item, sound) in &targets {
                            if let Some(err) = sound.error(&alt_buf, 0.45, &mut row) {
                                scan.add(item, start, end, err);
                            }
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
        fn mora_normalization_and_particles() {
            // Long vowel normalization: そうせき == ソーセキ, しいなりんご == シーナリンゴ
            assert_eq!(kana_to_morae("そうせき"), kana_to_morae("ソーセキ"));
            assert_eq!(kana_to_morae("しいなりんご"), kana_to_morae("シーナリンゴ"));
            // ず/づ, じ/ぢ, お/を
            assert_eq!(kana_to_morae("ずじお"), kana_to_morae("づぢを"));
            // Particle は/へ readings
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
    }
}

#[cfg(feature = "ja")]
pub use imp::{Sound, ensure_available, expand, fuzzy};
#[cfg(feature = "ja")]
pub(super) use imp::{tokenize, valid_literal_span};
