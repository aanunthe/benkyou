//! Pure-Rust deterministic Hepburn & Kunrei-shiki romaji-to-kana conversion
//! and reading verification for offline contextual sentence drills.

/// Converts Latin romaji input into hiragana (preserves existing kana & punctuation).
pub fn romaji_to_hiragana(input: &str) -> String {
    let lower = input.to_ascii_lowercase();
    let chars: Vec<char> = lower.chars().collect();
    let mut out = String::with_capacity(input.len() * 2);
    let mut i = 0usize;

    while i < chars.len() {
        let c = chars[i];

        // Pass through whitespace or non-ASCII (already kana, etc.).
        if !c.is_ascii_alphabetic() {
            if c == '\'' {
                // Apostrophe separates syllabic `n'` (handled below) or syllable boundaries.
                i += 1;
                continue;
            }
            if c == '-' {
                out.push('ー');
                i += 1;
                continue;
            }
            out.push(c);
            i += 1;
            continue;
        }

        // Check 4-char sequences first.
        if i + 4 <= chars.len() {
            let slice4: String = chars[i..i + 4].iter().collect();
            if let Some(kana) = match_4(&slice4) {
                out.push_str(kana);
                i += 4;
                continue;
            }
        }

        // Check 3-char sequences.
        if i + 3 <= chars.len() {
            let slice3: String = chars[i..i + 3].iter().collect();
            if let Some(kana) = match_3(&slice3) {
                out.push_str(kana);
                i += 3;
                continue;
            }
        }

        // Handle sokuon (double consonant: kk, tt, pp, ss, cc, bb, dd, gg, zz, etc.).
        if i + 1 < chars.len() {
            let next = chars[i + 1];
            if c == next && is_sokuon_consonant(c) {
                out.push('っ');
                i += 1;
                continue;
            }
            // Hepburn `tch` -> `っち` (e.g., match -> まっち).
            if c == 't' && next == 'c' && i + 2 < chars.len() && chars[i + 2] == 'h' {
                out.push('っ');
                i += 1;
                continue;
            }
        }

        // Handle `nn` / `n'` / syllabic `n` before consonant or end-of-word.
        if c == 'n' {
            if i + 1 >= chars.len() {
                out.push('ん');
                i += 1;
                continue;
            }
            let next = chars[i + 1];
            if next == '\'' {
                out.push('ん');
                i += 2;
                continue;
            }
            if next == 'n' {
                // `nn` followed by a vowel (`nna` -> `んな`) consumes one `n` as `ん`.
                // `nn` at end or before consonant (`konnichi` vs `kantan` vs `onnna`).
                out.push('ん');
                if i + 2 < chars.len() && is_vowel_or_y(chars[i + 2]) {
                    i += 1;
                } else {
                    i += 2;
                }
                continue;
            }
            if !is_vowel_or_y(next) && next.is_ascii_alphabetic() {
                out.push('ん');
                i += 1;
                continue;
            }
            if !next.is_ascii_alphabetic() {
                out.push('ん');
                i += 1;
                continue;
            }
        }

        // Handle `m` before `b`/`p`/`m` (common Hepburn loanword/transliteration like `shimbun`).
        if c == 'm' && i + 1 < chars.len() && matches!(chars[i + 1], 'b' | 'p') {
            out.push('ん');
            i += 1;
            continue;
        }

        // Check 2-char sequences.
        if i + 2 <= chars.len() {
            let slice2: String = chars[i..i + 2].iter().collect();
            if let Some(kana) = match_2(&slice2) {
                out.push_str(kana);
                i += 2;
                continue;
            }
        }

        // Check 1-char vowels.
        if let Some(kana) = match_1(c) {
            out.push_str(kana);
            i += 1;
            continue;
        }

        // Trailing incomplete consonant (user is still typing) — keep verbatim.
        out.push(c);
        i += 1;
    }

    out
}

pub fn romaji_to_katakana(input: &str) -> String {
    hiragana_to_katakana(&romaji_to_hiragana(input))
}

pub fn hiragana_to_katakana(s: &str) -> String {
    s.chars()
        .map(|c| {
            let cp = c as u32;
            if (0x3041..=0x3096).contains(&cp) {
                char::from_u32(cp + 0x60).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

pub fn katakana_to_hiragana(s: &str) -> String {
    s.chars()
        .map(|c| {
            let cp = c as u32;
            if (0x30A1..=0x30F6).contains(&cp) {
                char::from_u32(cp - 0x60).unwrap_or(c)
            } else {
                c
            }
        })
        .collect()
}

/// Normalizes readings for comparison: trims whitespace/okurigana dots/hyphens,
/// converts romaji to hiragana, and folds katakana into hiragana.
pub fn normalize_reading(input: &str) -> String {
    let trimmed: String = input
        .chars()
        .filter(|c| !matches!(c, ' ' | '\u{3000}' | '.' | '・'))
        .collect();
    let converted = if trimmed.chars().any(|c| c.is_ascii_alphabetic()) {
        // In romaji input, `-` denotes the katakana prolonged vowel mark `ー`.
        romaji_to_hiragana(&trimmed)
    } else {
        // In kana dictionary entries (e.g. `-ご`), strip affix hyphens.
        trimmed.chars().filter(|&c| c != '-').collect()
    };
    katakana_to_hiragana(&converted)
}

/// Returns true if user input (romaji, hiragana, or katakana) matches the expected kana reading.
pub fn reading_matches(user_input: &str, expected_kana: &str) -> bool {
    let u = normalize_reading(user_input);
    let e = normalize_reading(expected_kana);
    !u.is_empty() && u == e
}

/// Returns true if user input matches any reading in `expected_readings`.
pub fn reading_matches_any(user_input: &str, expected_readings: &[String]) -> bool {
    let u = normalize_reading(user_input);
    if u.is_empty() {
        return false;
    }
    expected_readings.iter().any(|r| normalize_reading(r) == u)
}

fn is_vowel_or_y(c: char) -> bool {
    matches!(c, 'a' | 'i' | 'u' | 'e' | 'o' | 'y')
}

fn is_sokuon_consonant(c: char) -> bool {
    matches!(
        c,
        'k' | 'g' | 's' | 'z' | 't' | 'd' | 'h' | 'b' | 'p' | 'f' | 'j' | 'r' | 'w' | 'c'
    )
}

fn match_4(s: &str) -> Option<&'static str> {
    match s {
        "xtsu" | "ltsu" => Some("っ"),
        _ => None,
    }
}

fn match_3(s: &str) -> Option<&'static str> {
    let kana = match s {
        "kya" => "きゃ",
        "kyu" => "きゅ",
        "kyo" => "きょ",
        "gya" => "ぎゃ",
        "gyu" => "ぎゅ",
        "gyo" => "ぎょ",
        "sha" | "sya" => "しゃ",
        "shu" | "syu" => "しゅ",
        "she" | "sye" => "しぇ",
        "sho" | "syo" => "しょ",
        "shi" => "し",
        "jya" | "zya" => "じゃ",
        "jyu" | "zyu" => "じゅ",
        "jye" | "zye" => "じぇ",
        "jyo" | "zyo" => "じょ",
        "cha" | "tya" | "cya" => "ちゃ",
        "chu" | "tyu" | "cyu" => "ちゅ",
        "che" | "tye" | "cye" => "ちぇ",
        "cho" | "tyo" | "cyo" => "ちょ",
        "chi" => "ち",
        "dya" => "ぢゃ",
        "dyu" => "ぢゅ",
        "dyo" => "ぢょ",
        "tsu" => "つ",
        "nya" => "にゃ",
        "nyu" => "にゅ",
        "nyo" => "にょ",
        "hya" => "ひゃ",
        "hyu" => "ひゅ",
        "hyo" => "ひょ",
        "bya" => "びゃ",
        "byu" => "びゅ",
        "byo" => "びょ",
        "pya" => "ぴゃ",
        "pyu" => "ぴゅ",
        "pyo" => "ぴょ",
        "mya" => "みゃ",
        "myu" => "みゅ",
        "myo" => "みょ",
        "rya" => "りゃ",
        "ryu" => "りゅ",
        "ryo" => "りょ",
        "xya" | "lya" => "ゃ",
        "xyu" | "lyu" => "ゅ",
        "xyo" | "lyo" => "ょ",
        "xtu" | "ltu" => "っ",
        "dzu" => "づ",
        "thi" => "てぃ",
        "dhi" => "でぃ",
        "thu" => "てゅ",
        "dhu" => "でゅ",
        "twu" => "とぅ",
        "dwu" => "どぅ",
        "wha" => "うぁ",
        "whi" => "うぃ",
        "whe" => "うぇ",
        "who" => "うぉ",
        "tsa" => "つぁ",
        "tsi" => "つぃ",
        "tse" => "つぇ",
        "tso" => "つぉ",
        _ => return None,
    };
    Some(kana)
}

fn match_2(s: &str) -> Option<&'static str> {
    let kana = match s {
        "ka" => "か",
        "ki" => "き",
        "ku" => "く",
        "ke" => "け",
        "ko" => "こ",
        "ga" => "が",
        "gi" => "ぎ",
        "gu" => "ぐ",
        "ge" => "げ",
        "go" => "ご",
        "sa" => "さ",
        "si" => "し",
        "su" => "す",
        "se" => "せ",
        "so" => "そ",
        "za" => "ざ",
        "zi" | "ji" => "じ",
        "zu" => "ず",
        "ze" => "ぜ",
        "zo" => "ぞ",
        "ja" => "じゃ",
        "ju" => "じゅ",
        "je" => "じぇ",
        "jo" => "じょ",
        "ta" => "た",
        "ti" => "ち",
        "tu" => "つ",
        "te" => "て",
        "to" => "と",
        "da" => "だ",
        "di" => "ぢ",
        "du" => "づ",
        "de" => "で",
        "do" => "ど",
        "na" => "な",
        "ni" => "に",
        "nu" => "ぬ",
        "ne" => "ね",
        "no" => "の",
        "ha" => "は",
        "hi" => "ひ",
        "hu" | "fu" => "ふ",
        "he" => "へ",
        "ho" => "ほ",
        "fa" => "ふぁ",
        "fi" => "ふぃ",
        "fe" => "ふぇ",
        "fo" => "ふぉ",
        "ba" => "ば",
        "bi" => "び",
        "bu" => "ぶ",
        "be" => "べ",
        "bo" => "ぼ",
        "pa" => "ぱ",
        "pi" => "ぴ",
        "pu" => "ぷ",
        "pe" => "ぺ",
        "po" => "ぽ",
        "ma" => "ま",
        "mi" => "み",
        "mu" => "む",
        "me" => "め",
        "mo" => "も",
        "ya" => "や",
        "yu" => "ゆ",
        "yo" => "よ",
        "ra" | "la" => "ら",
        "ri" | "li" => "り",
        "ru" | "lu" => "る",
        "re" | "le" => "れ",
        "ro" | "lo" => "ろ",
        "wa" => "わ",
        "wi" => "うぃ",
        "we" => "うぇ",
        "wo" => "を",
        "vu" => "ゔ",
        "va" => "ゔぁ",
        "vi" => "ゔぃ",
        "ve" => "ゔぇ",
        "vo" => "ゔぉ",
        "xa" => "ぁ",
        "xi" => "ぃ",
        "xu" => "ぅ",
        "xe" => "ぇ",
        "xo" => "ぉ",
        _ => return None,
    };
    Some(kana)
}

fn match_1(c: char) -> Option<&'static str> {
    match c {
        'a' => Some("あ"),
        'i' => Some("い"),
        'u' => Some("う"),
        'e' => Some("え"),
        'o' => Some("お"),
        _ => None,
    }
}
