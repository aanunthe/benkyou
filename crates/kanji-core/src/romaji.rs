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

/// Strips okurigana dots, affix hyphens, middle dots, and whitespace from a kana reading
/// while preserving hiragana, katakana, and the prolonged vowel mark `ー`.
pub fn clean_kana_reading(input: &str) -> String {
    input
        .chars()
        .filter(|c| !matches!(c, ' ' | '\t' | '\n' | '\r' | '\u{3000}' | '.' | '-' | '・'))
        .collect()
}

/// Converts hiragana/katakana readings into lowercase Hepburn romaji.
/// Handles digraphs, loanword pairs, sokuon (`っ`), syllabic `ん`, and `ー`.
pub fn kana_to_romaji(input: &str) -> String {
    let cleaned = katakana_to_hiragana(&clean_kana_reading(input));
    let chars: Vec<char> = cleaned.chars().collect();
    let mut out = String::with_capacity(chars.len() * 2);
    let mut i = 0usize;
    let mut pending_sokuon = false;

    while i < chars.len() {
        let c = chars[i];

        if c == 'っ' {
            pending_sokuon = true;
            i += 1;
            continue;
        }

        if c == 'ー' {
            if let Some(last_v) = out
                .chars()
                .rev()
                .find(|ch| matches!(ch, 'a' | 'i' | 'u' | 'e' | 'o'))
            {
                out.push(last_v);
            }
            pending_sokuon = false;
            i += 1;
            continue;
        }

        if c == 'ん' {
            let next_is_vowel_or_y = chars
                .get(i + 1)
                .map(|&nx| {
                    matches!(
                        nx,
                        'あ' | 'い' | 'う' | 'え' | 'お' | 'や' | 'ゆ' | 'よ' | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ'
                    )
                })
                .unwrap_or(false);
            out.push_str(if next_is_vowel_or_y { "n'" } else { "n" });
            pending_sokuon = false;
            i += 1;
            continue;
        }

        let rom = if i + 1 < chars.len() {
            kana_digraph(c, chars[i + 1])
                .map(|s| (s, 2))
                .or_else(|| kana_monograph(c).map(|s| (s, 1)))
        } else {
            kana_monograph(c).map(|s| (s, 1))
        };

        if let Some((syllable, consumed)) = rom {
            if pending_sokuon {
                if syllable.starts_with("ch") {
                    out.push('t');
                } else if let Some(first) = syllable.chars().next() {
                    if !matches!(first, 'a' | 'i' | 'u' | 'e' | 'o') {
                        out.push(first);
                    }
                }
                pending_sokuon = false;
            }
            out.push_str(syllable);
            i += consumed;
        } else {
            pending_sokuon = false;
            out.push(c);
            i += 1;
        }
    }

    out
}

fn is_kana_unit_char(c: char) -> bool {
    matches!(
        c,
        '\u{3041}'..='\u{3096}' | '\u{30A1}'..='\u{30FA}' | 'ー' | '゛' | '゜'
    )
}

fn to_hira_char(c: char) -> char {
    let cp = c as u32;
    if (0x30A1..=0x30F6).contains(&cp) {
        char::from_u32(cp - 0x60).unwrap_or(c)
    } else {
        c
    }
}

/// Breaks kana into labeled phonetic units (e.g. `あ(a) · さ(sa)`, `シ(shi) · ー(long) · ツ(tsu)`),
/// preserving the original Hiragana or Katakana script and skipping non-kana characters.
pub fn format_kana_breakdown(input: &str) -> String {
    let chars: Vec<char> = input.chars().collect();
    let mut parts = Vec::new();
    let mut i = 0usize;

    while i < chars.len() {
        let c = chars[i];
        if !is_kana_unit_char(c) {
            i += 1;
            continue;
        }
        match c {
            'っ' | 'ッ' => {
                parts.push(format!("{c}(pause)"));
                i += 1;
            }
            'ー' => {
                parts.push("ー(long)".to_string());
                i += 1;
            }
            '゛' => {
                parts.push("゛(dakuten)".to_string());
                i += 1;
            }
            '゜' => {
                parts.push("゜(handakuten)".to_string());
                i += 1;
            }
            'ん' | 'ン' => {
                parts.push(format!("{c}(n)"));
                i += 1;
            }
            'を' | 'ヲ' => {
                parts.push(format!("{c}(wo)"));
                i += 1;
            }
            _ => {
                if let Some(&next) = chars.get(i + 1) {
                    if is_kana_unit_char(next) {
                        if let Some(rom) = kana_digraph(to_hira_char(c), to_hira_char(next)) {
                            parts.push(format!("{c}{next}({rom})"));
                            i += 2;
                            continue;
                        }
                    }
                }
                if let Some(rom) = kana_monograph(to_hira_char(c)) {
                    parts.push(format!("{c}({rom})"));
                }
                i += 1;
            }
        }
    }

    parts.join(" · ")
}

/// Formats a per-character kana breakdown, preserving Katakana `surface` when pure kana
/// and otherwise breaking down the first entry of `reading`.
pub fn kana_breakdown_for(surface: &str, reading: &str) -> String {
    let trimmed = surface.trim();
    let is_pure_kana = !trimmed.is_empty()
        && trimmed.chars().any(is_kana_unit_char)
        && trimmed
            .chars()
            .all(|c| is_kana_unit_char(c) || matches!(c, ' ' | '\u{3000}' | '・' | '.' | '-'));
    if is_pure_kana {
        return format_kana_breakdown(trimmed);
    }
    let first_reading = reading
        .split(['、', ',', ';', '/'])
        .next()
        .unwrap_or("")
        .trim();
    format_kana_breakdown(first_reading)
}

fn kana_digraph(a: char, b: char) -> Option<&'static str> {
    let s = match (a, b) {
        ('き', 'ゃ') => "kya",
        ('き', 'ゅ') => "kyu",
        ('き', 'ょ') => "kyo",
        ('ぎ', 'ゃ') => "gya",
        ('ぎ', 'ゅ') => "gyu",
        ('ぎ', 'ょ') => "gyo",
        ('し', 'ゃ') => "sha",
        ('し', 'ゅ') => "shu",
        ('し', 'ょ') => "sho",
        ('し', 'ぇ') => "she",
        ('じ', 'ゃ') | ('ぢ', 'ゃ') => "ja",
        ('じ', 'ゅ') | ('ぢ', 'ゅ') => "ju",
        ('じ', 'ょ') | ('ぢ', 'ょ') => "jo",
        ('じ', 'ぇ') => "je",
        ('ち', 'ゃ') => "cha",
        ('ち', 'ゅ') => "chu",
        ('ち', 'ょ') => "cho",
        ('ち', 'ぇ') => "che",
        ('に', 'ゃ') => "nya",
        ('に', 'ゅ') => "nyu",
        ('に', 'ょ') => "nyo",
        ('ひ', 'ゃ') => "hya",
        ('ひ', 'ゅ') => "hyu",
        ('ひ', 'ょ') => "hyo",
        ('び', 'ゃ') => "bya",
        ('び', 'ゅ') => "byu",
        ('び', 'ょ') => "byo",
        ('ぴ', 'ゃ') => "pya",
        ('ぴ', 'ゅ') => "pyu",
        ('ぴ', 'ょ') => "pyo",
        ('み', 'ゃ') => "mya",
        ('み', 'ゅ') => "myu",
        ('み', 'ょ') => "myo",
        ('り', 'ゃ') => "rya",
        ('り', 'ゅ') => "ryu",
        ('り', 'ょ') => "ryo",
        // Loanword digraphs
        ('ふ', 'ぁ') => "fa",
        ('ふ', 'ぃ') => "fi",
        ('ふ', 'ぇ') => "fe",
        ('ふ', 'ぉ') => "fo",
        ('て', 'ぃ') => "ti",
        ('で', 'ぃ') => "di",
        ('て', 'ゅ') => "tyu",
        ('で', 'ゅ') => "dyu",
        ('と', 'ぅ') => "tu",
        ('ど', 'ぅ') => "du",
        ('う', 'ぃ') => "wi",
        ('う', 'ぇ') => "we",
        ('う', 'ぉ') => "wo",
        ('ゔ', 'ぁ') => "va",
        ('ゔ', 'ぃ') => "vi",
        ('ゔ', 'ぇ') => "ve",
        ('ゔ', 'ぉ') => "vo",
        ('つ', 'ぁ') => "tsa",
        ('つ', 'ぃ') => "tsi",
        ('つ', 'ぇ') => "tse",
        ('つ', 'ぉ') => "tso",
        _ => return None,
    };
    Some(s)
}

fn kana_monograph(c: char) -> Option<&'static str> {
    let s = match c {
        'あ' | 'ぁ' => "a",
        'い' | 'ぃ' => "i",
        'う' | 'ぅ' => "u",
        'え' | 'ぇ' => "e",
        'お' | 'ぉ' => "o",
        'か' | 'ゕ' => "ka",
        'き' => "ki",
        'く' => "ku",
        'け' | 'ゖ' => "ke",
        'こ' => "ko",
        'が' => "ga",
        'ぎ' => "gi",
        'ぐ' => "gu",
        'げ' => "ge",
        'ご' => "go",
        'さ' => "sa",
        'し' => "shi",
        'す' => "su",
        'せ' => "se",
        'そ' => "so",
        'ざ' => "za",
        'じ' => "ji",
        'ず' => "zu",
        'ぜ' => "ze",
        'ぞ' => "zo",
        'た' => "ta",
        'ち' => "chi",
        'つ' => "tsu",
        'て' => "te",
        'と' => "to",
        'だ' => "da",
        'ぢ' => "ji",
        'づ' => "zu",
        'で' => "de",
        'ど' => "do",
        'な' => "na",
        'に' => "ni",
        'ぬ' => "nu",
        'ね' => "ne",
        'の' => "no",
        'は' => "ha",
        'ひ' => "hi",
        'ふ' => "fu",
        'へ' => "he",
        'ほ' => "ho",
        'ば' => "ba",
        'び' => "bi",
        'ぶ' => "bu",
        'べ' => "be",
        'ぼ' => "bo",
        'ぱ' => "pa",
        'ぴ' => "pi",
        'ぷ' => "pu",
        'ぺ' => "pe",
        'ぽ' => "po",
        'ま' => "ma",
        'み' => "mi",
        'む' => "mu",
        'め' => "me",
        'も' => "mo",
        'や' | 'ゃ' => "ya",
        'ゆ' | 'ゅ' => "yu",
        'よ' | 'ょ' => "yo",
        'ら' => "ra",
        'り' => "ri",
        'る' => "ru",
        'れ' => "re",
        'ろ' => "ro",
        'わ' | 'ゎ' => "wa",
        'ゐ' => "wi",
        'ゑ' => "we",
        'を' => "o",
        'ゔ' => "vu",
        _ => return None,
    };
    Some(s)
}
