use super::*;
#[derive(Clone, Copy)]
enum Script {
    Han,
    Kana,
}
const MARGIN: f64 = 0.05;
// Everyday function words. They surround a transliteration but are not used to write one, so a
// window holding any of them is ordinary Chinese (他的 sounds like Docker).
const FUNCTION_CHARS: &str = "的地得了着著过過吗嗎呢吧啊啦嘛好是不没沒会會能要想有在到和跟与與\
就也都还還又再才很太更最好我你妳您他她它们們这這那哪个個些谁誰什怎每各另把被给給让讓从從对對\
向往为為所以因但如若只啥来來去说說看用做一二两兩三四五六七八九十";
fn syllable(s: &str) -> String {
    let (a, f) = zh::split(s);
    let initial = match a {
        "b" | "p" => "p",
        "d" | "t" => "t",
        "g" | "k" => "k",
        "j" | "zh" => "ʤ",
        "q" | "ch" => "ʧ",
        "x" | "sh" => "ʃ",
        "r" => "ɹ",
        "c" => "s",
        "y" if f.starts_with('i') => "",
        "y" => "j",
        "w" if f == "u" => "",
        _ => a,
    };
    let vowel = match f {
        "i" if matches!(a, "zh" | "ch" | "sh" | "r" | "z" | "c" | "s") => "ə",
        "a" => "ɑ",
        "e" => "ə",
        "v" => "u",
        "ai" => "aɪ",
        "ei" => "eɪ",
        "ao" => "aʊ",
        "ou" => "oʊ",
        "an" => "æn",
        "en" => "ən",
        "ang" => "ɑŋ",
        "eng" => "əŋ",
        "ong" => "oŋ",
        "ia" => "jɑ",
        "ie" | "ue" | "ve" => "jɛ",
        "iao" => "jaʊ",
        "iu" => "ju",
        "ian" => "jɛn",
        "in" => "ɪn",
        "iang" => "jɑŋ",
        "ing" => "ɪŋ",
        "iong" => "joŋ",
        "ua" => "wɑ",
        "uo" => "wo",
        "uai" => "waɪ",
        "ui" => "weɪ",
        "uan" => "wɑn",
        "un" => "wən",
        "uang" => "wɑŋ",
        "er" => "əɹ",
        _ => f,
    };
    format!("{initial}{vowel}")
}
pub(super) fn katakana(c: char) -> bool {
    matches!(c, 'ァ'..='ヺ' | 'ー')
}
fn mora(c: char) -> Option<&'static str> {
    let rows = [
        ("アイウエオ", "a i u e o"),
        ("カキクケコ", "ka ki ku ke ko"),
        ("ガギグゲゴ", "ga gi gu ge go"),
        ("サシスセソ", "sa shi su se so"),
        ("ザジズゼゾ", "za ji zu ze zo"),
        ("タチツテト", "ta chi tsu te to"),
        ("ダヂヅデド", "da ji zu de do"),
        ("ナニヌネノ", "na ni nu ne no"),
        ("ハヒフヘホ", "ha hi fu he ho"),
        ("バビブベボ", "ba bi bu be bo"),
        ("パピプペポ", "pa pi pu pe po"),
        ("マミムメモ", "ma mi mu me mo"),
        ("ヤユヨ", "ya yu yo"),
        ("ラリルレロ", "ra ri ru re ro"),
        ("ワヰヱヲンヴヵヶヮ", "wa i e o n vu ka ke wa"),
        ("ヷヸヹヺ", "va vi ve vo"),
        ("ァィゥェォャュョ", "a i u e o ya yu yo"),
    ];
    rows.iter()
        .find_map(|(k, r)| r.split_whitespace().nth(k.chars().position(|x| x == c)?))
}
fn japanese(s: &str) -> Option<Vec<char>> {
    let mut r = String::new();
    let mut double = false;
    let mut it = s.chars().peekable();
    while let Some(c) = it.next() {
        match c {
            '・' => continue,
            'ッ' => {
                double = true;
                continue;
            }
            'ー' => {
                if let Some(v @ ('a' | 'e' | 'i' | 'o' | 'u')) = r.chars().next_back() {
                    r.push(v)
                }
                continue;
            }
            _ => {}
        }
        let mut m = mora(c)?.to_owned();
        if let Some(&small) = it.peek().filter(|x| "ァィゥェォャュョヮ".contains(**x)) {
            let mut suffix = mora(small)?;
            m.pop();
            if matches!(m.as_str(), "sh" | "ch" | "j") {
                suffix = suffix.trim_start_matches('y')
            }
            if c == 'ウ' || (matches!(c, 'ク' | 'グ') && "ァィェォ".contains(small)) {
                m.push('w')
            }
            if c == 'イ' {
                m.push('y')
            }
            if small == 'ヮ' {
                suffix = "wa"
            }
            m.push_str(suffix);
            it.next();
        }
        if double {
            r.push(m.chars().next()?);
            double = false
        }
        r.push_str(&m);
    }
    let mut it = r.chars().peekable();
    let mut out = String::new();
    while let Some(c) = it.next() {
        out.push(c);
        it.next_if_eq(&c);
    }
    let mut out = out.replace("ou", "o");
    for (k, v) in [
        ("sh", "ʃ"),
        ("ch", "ʧ"),
        ("ts", "s"),
        ("j", "ʤ"),
        ("y", "j"),
        ("r", "l"),
    ] {
        out = out.replace(k, v);
    }
    (!out.is_empty()).then(|| out.chars().collect())
}
fn best<'a>(
    sample: &[char],
    targets: &[(&'a Item, Vec<char>)],
    script: Script,
) -> Option<(&'a Item, f64)> {
    let limit = match script {
        Script::Han => 0.28,
        Script::Kana => 0.38,
    };
    let mut first: Option<(&Item, &Vec<char>)> = None;
    let mut low = f64::INFINITY;
    let mut next = f64::INFINITY;
    for (item, t) in targets {
        let n = t.len().max(sample.len()) as f64;
        if t.len().abs_diff(sample.len()) as f64 * 0.6 > n * (limit + MARGIN) {
            continue;
        }
        let d = en::weighted(sample, t) / n;
        let same = first.is_some_and(|(i, _)| i.id == item.id);
        if d < low {
            if !same {
                next = low;
            }
            low = d;
            first = Some((*item, t))
        } else if !same {
            next = next.min(d)
        }
    }
    if low <= limit + 1e-12 && next - low >= MARGIN - 1e-12 {
        // Do not promote a runner-up when the nearest term fails a precision check.
        let (item, target) = first?;
        let onset = en::cost(*sample.first()?, *target.first()?);
        if matches!(script, Script::Han) {
            if onset > 0.3 || (onset != 0. && sample.last() != target.last()) {
                return None;
            }
        } else if onset > 0.5
            || (target.len() <= 3 && low > 0.15)
            || (sample.len() <= 5 && low > 0.30)
        {
            return None;
        }
        Some((item, low))
    } else {
        None
    }
}
fn match_kana(scan: &mut Scan, targets: &[(&Item, Vec<char>)], start: usize, end: usize) -> bool {
    static COMMON: std::sync::LazyLock<std::collections::HashSet<&str>> =
        std::sync::LazyLock::new(|| {
            include_str!("../data/katakana_words.txt")
                .split_whitespace()
                .chain(include_str!("../data/katakana_extra.txt").split_whitespace())
                .collect()
        });
    let raw = &scan.text[scan.b[start]..scan.b[end]];
    let Some(sample) = japanese(raw) else {
        return false;
    };
    let common = COMMON.contains(raw);
    let candidate = best(&sample, targets, Script::Kana).or_else(|| {
        // Japanese inserts /u/ in consonant clusters such as /kl/ and /fl/.
        if common {
            return None;
        }
        let mut reduced = Vec::with_capacity(sample.len());
        for (i, &c) in sample.iter().enumerate() {
            if i > 0
                && matches!(
                    sample[i - 1..].get(..3),
                    Some(['k' | 'g' | 'f' | 'b' | 'p', 'u', 'l'])
                )
            {
                continue;
            }
            reduced.push(c);
        }
        if reduced.len() == sample.len() {
            return None;
        }
        best(&reduced, targets, Script::Kana)
    });
    if let Some((item, d)) = candidate
        && (d <= 0.10 || !common)
    {
        scan.add(item, start, end, d);
        return true;
    }
    false
}
pub fn find(scan: &mut Scan) -> Result<()> {
    let engine = scan.engine;
    let mut targets = vec![];
    for item in &engine.items {
        let Sound::En(sound) = &item.sound else {
            continue;
        };
        if !scan.allowed[item.id]
            || (item.alias != engine.dict.0[item.id].0 && !item.explicit)
            || sound.ipa.is_empty()
            || sound.spelled
            || (!item.alias.contains(|c: char| c.is_ascii_lowercase())
                && item.alias.bytes().filter(u8::is_ascii_uppercase).count() <= 5)
        {
            continue;
        }
        // Preserve a spoken AI suffix when uppercase removes the camel-case boundary.
        let split;
        let sound = if let Some(base) = item.alias.strip_suffix("AI")
            && base.len() >= 4
            && base.bytes().all(|c| c.is_ascii_uppercase())
        {
            split = en::Sound::new(&format!("{} AI", base.to_ascii_lowercase()))?;
            &split
        } else {
            sound
        };
        let ipa = sound
            .ipa
            .iter()
            .collect::<String>()
            .replace("tʃ", "ʧ")
            .replace("dʒ", "ʤ");
        targets.push((item, ipa.chars().collect()));
    }
    if targets.is_empty() {
        return Ok(());
    }
    let chars: Vec<_> = scan.text.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let start = i;
        if katakana(chars[i]) {
            while i < chars.len() && (katakana(chars[i]) || chars[i] == '・') {
                i += 1
            }
            let mut end = i;
            while chars[end - 1] == '・' {
                end -= 1;
            }
            if !match_kana(scan, &targets, start, end) && chars[start..end].contains(&'・') {
                let mut left = start;
                for part in chars[start..end].split(|&c| c == '・') {
                    if !part.is_empty() {
                        match_kana(scan, &targets, left, left + part.len());
                    }
                    left += part.len() + 1;
                }
            }
            continue;
        }
        i += 1;
        if !pinyin::han(chars[start]) {
            continue;
        }
        for j in start..chars.len().min(start + 6) {
            if !pinyin::han(chars[j])
                || scan.tokens[j].multi()
                || scan.busy[j]
                || FUNCTION_CHARS.contains(chars[j])
            {
                break;
            }
            if j == start {
                continue;
            }
            let (syllables, _) = pinyin(&scan.text[scan.b[start]..scan.b[j + 1]])?;
            let ipa: String = syllables.iter().map(|s| syllable(s)).collect();
            if let Some((item, d)) = best(&ipa.chars().collect::<Vec<_>>(), &targets, Script::Han) {
                scan.add(item, start, j + 1, d)
            }
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sounds() {
        for (kana, ipa) in [
            ("クォグォクァ", "kwogwokwa"),
            ("キャット", "kjato"),
            ("ファ・ティ・ヴェ", "fative"),
            ("シャツ", "ʃasu"),
            ("チョウ", "ʧo"),
            ("コーヒー", "kohi"),
            ("ジェット", "ʤeto"),
        ] {
            assert_eq!(japanese(kana).unwrap().into_iter().collect::<String>(), ipa);
        }
        for (s, ipa) in [
            ("zhi", "ʤə"),
            ("yin", "ɪn"),
            ("wu", "u"),
            ("xue", "ʃjɛ"),
            ("qiao", "ʧjaʊ"),
        ] {
            assert_eq!(syllable(s), ipa);
        }
    }
}
