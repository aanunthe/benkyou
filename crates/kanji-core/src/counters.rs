//! Pure-Rust deterministic Japanese counters & numbers drill engine (`助数詞`).
//! Covers 15 high-frequency JLPT N5-N4 counters with exact rendaku / gemination
//! (`いっぽん`, `さんぼん`, `ろっぽん`, `いっぴき`, `さんびき`, `ついたち`, `はつか`, etc.).

use crate::model::{CurriculumStage, JlptLevel};
use crate::romaji::reading_matches;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum CounterKind {
    Tsu,
    Nin,
    Hon,
    Mai,
    Dai,
    Ji,
    Fun,
    En,
    Hiki,
    Ko,
    Hai,
    Satsu,
    KaiFloor,
    KaiTimes,
    Nichi,
}

impl CounterKind {
    pub const ALL: [CounterKind; 15] = [
        CounterKind::Tsu,
        CounterKind::Nin,
        CounterKind::Hon,
        CounterKind::Mai,
        CounterKind::Dai,
        CounterKind::Ji,
        CounterKind::Fun,
        CounterKind::En,
        CounterKind::Hiki,
        CounterKind::Ko,
        CounterKind::Hai,
        CounterKind::Satsu,
        CounterKind::KaiFloor,
        CounterKind::KaiTimes,
        CounterKind::Nichi,
    ];

    pub fn code(self) -> &'static str {
        match self {
            CounterKind::Tsu => "counter_tsu",
            CounterKind::Nin => "counter_nin",
            CounterKind::Hon => "counter_hon",
            CounterKind::Mai => "counter_mai",
            CounterKind::Dai => "counter_dai",
            CounterKind::Ji => "counter_ji",
            CounterKind::Fun => "counter_fun",
            CounterKind::En => "counter_en",
            CounterKind::Hiki => "counter_hiki",
            CounterKind::Ko => "counter_ko",
            CounterKind::Hai => "counter_hai",
            CounterKind::Satsu => "counter_satsu",
            CounterKind::KaiFloor => "counter_kai_floor",
            CounterKind::KaiTimes => "counter_kai_times",
            CounterKind::Nichi => "counter_nichi",
        }
    }

    pub fn symbol(self) -> &'static str {
        match self {
            CounterKind::Tsu => "つ",
            CounterKind::Nin => "人",
            CounterKind::Hon => "本",
            CounterKind::Mai => "枚",
            CounterKind::Dai => "台",
            CounterKind::Ji => "時",
            CounterKind::Fun => "分",
            CounterKind::En => "円",
            CounterKind::Hiki => "匹",
            CounterKind::Ko => "個",
            CounterKind::Hai => "杯",
            CounterKind::Satsu => "冊",
            CounterKind::KaiFloor => "階",
            CounterKind::KaiTimes => "回",
            CounterKind::Nichi => "日",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CounterKind::Tsu => "Generic objects (〜つ)",
            CounterKind::Nin => "People (〜人)",
            CounterKind::Hon => "Long objects (〜本)",
            CounterKind::Mai => "Flat objects (〜枚)",
            CounterKind::Dai => "Machines & vehicles (〜台)",
            CounterKind::Ji => "Hours / o'clock (〜時)",
            CounterKind::Fun => "Minutes (〜分)",
            CounterKind::En => "Yen (〜円)",
            CounterKind::Hiki => "Small animals (〜匹)",
            CounterKind::Ko => "Small round items (〜個)",
            CounterKind::Hai => "Cups & bowls (〜杯)",
            CounterKind::Satsu => "Bound books (〜冊)",
            CounterKind::KaiFloor => "Building floors (〜階)",
            CounterKind::KaiTimes => "Times / occurrences (〜回)",
            CounterKind::Nichi => "Days of month (〜日)",
        }
    }

    pub fn level(self) -> JlptLevel {
        match self {
            CounterKind::Tsu
            | CounterKind::Nin
            | CounterKind::Hon
            | CounterKind::Mai
            | CounterKind::Dai
            | CounterKind::Ji
            | CounterKind::Fun
            | CounterKind::En => JlptLevel::N5,
            CounterKind::Hiki
            | CounterKind::Ko
            | CounterKind::Hai
            | CounterKind::Satsu
            | CounterKind::KaiFloor
            | CounterKind::KaiTimes
            | CounterKind::Nichi => JlptLevel::N4,
        }
    }

    pub fn stage(self) -> CurriculumStage {
        match self.level() {
            JlptLevel::N5 => CurriculumStage::N5Kanji,
            JlptLevel::N4 => CurriculumStage::N4Kanji,
            JlptLevel::N3 => CurriculumStage::N3Kanji,
            JlptLevel::N2 => CurriculumStage::N2Kanji,
            JlptLevel::N1 => CurriculumStage::N1Kanji,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CounterEntry {
    pub kind: CounterKind,
    pub number: u32,
    pub display: &'static str,
    pub kana: &'static str,
    pub alt_kana: Option<&'static str>,
    pub note: &'static str,
}

const fn c(
    kind: CounterKind,
    number: u32,
    display: &'static str,
    kana: &'static str,
    alt_kana: Option<&'static str>,
    note: &'static str,
) -> CounterEntry {
    CounterEntry {
        kind,
        number,
        display,
        kana,
        alt_kana,
        note,
    }
}

/// Complete high-frequency counter table covering N5 & N4 items with exact euphony.
pub const COUNTER_ENTRIES: &[CounterEntry] = &[
    // つ (native Japanese generic counter, 1-10)
    c(CounterKind::Tsu, 1, "1つ", "ひとつ", None, "Native Japanese counting form (1)."),
    c(CounterKind::Tsu, 2, "2つ", "ふたつ", None, "Native Japanese counting form (2)."),
    c(CounterKind::Tsu, 3, "3つ", "みっつ", None, "Geminate っ in native counting (3)."),
    c(CounterKind::Tsu, 4, "4つ", "よっつ", None, "Geminate っ in native counting (4)."),
    c(CounterKind::Tsu, 5, "5つ", "いつつ", None, "Native Japanese counting form (5)."),
    c(CounterKind::Tsu, 6, "6つ", "むっつ", None, "Geminate っ in native counting (6)."),
    c(CounterKind::Tsu, 7, "7つ", "ななつ", None, "Native Japanese counting form (7)."),
    c(CounterKind::Tsu, 8, "8つ", "やっつ", None, "Geminate っ in native counting (8)."),
    c(CounterKind::Tsu, 9, "9つ", "ここのつ", None, "Native Japanese counting form (9)."),
    c(CounterKind::Tsu, 10, "10", "とお", None, "No つ suffix is used for ten (とお)."),
    // 人 (people, 1-10)
    c(CounterKind::Nin, 1, "1人", "ひとり", None, "Irregular native reading for 1 person."),
    c(CounterKind::Nin, 2, "2人", "ふたり", None, "Irregular native reading for 2 people."),
    c(CounterKind::Nin, 3, "3人", "さんにん", None, "Regular sino-Japanese reading + にん."),
    c(CounterKind::Nin, 4, "4人", "よにん", None, "Drops ん: よにん (not よんにん)."),
    c(CounterKind::Nin, 5, "5人", "ごにん", None, "Regular sino-Japanese reading + にん."),
    c(CounterKind::Nin, 6, "6人", "ろくにん", None, "Regular sino-Japanese reading + にん."),
    c(CounterKind::Nin, 7, "7人", "ななにん", Some("しちにん"), "Both ななにん and しちにん are used."),
    c(CounterKind::Nin, 8, "8人", "はちにん", None, "Regular sino-Japanese reading + にん."),
    c(CounterKind::Nin, 9, "9人", "きゅうにん", Some("くにん"), "きゅうにん is most common (くにん also heard)."),
    c(CounterKind::Nin, 10, "10人", "じゅうにん", None, "Regular sino-Japanese reading + にん."),
    // 本 (long cylindrical items, h -> p/b sound changes)
    c(CounterKind::Hon, 1, "1本", "いっぽん", None, "Gemination + p-shift: いっぽん."),
    c(CounterKind::Hon, 2, "2本", "にほん", None, "No sound change on 2: にほん."),
    c(CounterKind::Hon, 3, "3本", "さんぼん", None, "Rendaku after ん: さんぼん."),
    c(CounterKind::Hon, 4, "4本", "よんほん", None, "Regular ほん after よん."),
    c(CounterKind::Hon, 5, "5本", "ごほん", None, "Regular ほん after ご."),
    c(CounterKind::Hon, 6, "6本", "ろっぽん", None, "Gemination + p-shift: ろっぽん."),
    c(CounterKind::Hon, 7, "7本", "ななほん", None, "Regular ほん after なな."),
    c(CounterKind::Hon, 8, "8本", "はっぽん", Some("はちほん"), "Gemination + p-shift: はっぽん."),
    c(CounterKind::Hon, 9, "9本", "きゅうほん", None, "Regular ほん after きゅう."),
    c(CounterKind::Hon, 10, "10本", "じゅっぽん", Some("じっぽん"), "Gemination + p-shift: じゅっぽん (formal: じっぽん)."),
    // 枚 (flat objects)
    c(CounterKind::Mai, 1, "1枚", "いちまい", None, "Regular counter: no sound change."),
    c(CounterKind::Mai, 3, "3枚", "さんまい", None, "Regular counter: no sound change."),
    c(CounterKind::Mai, 4, "4枚", "よんまい", None, "Uses よん + まい."),
    c(CounterKind::Mai, 6, "6枚", "ろくまい", None, "Regular counter: no sound change."),
    c(CounterKind::Mai, 8, "8枚", "はちまい", None, "Regular counter: no sound change."),
    c(CounterKind::Mai, 10, "10枚", "じゅうまい", None, "Regular counter: no sound change."),
    // 台 (machines & vehicles)
    c(CounterKind::Dai, 1, "1台", "いちだい", None, "Regular counter: no sound change."),
    c(CounterKind::Dai, 3, "3台", "さんだい", None, "Regular counter: no sound change."),
    c(CounterKind::Dai, 4, "4台", "よんだい", None, "Uses よん + だい."),
    c(CounterKind::Dai, 6, "6台", "ろくだい", None, "Regular counter: no sound change."),
    c(CounterKind::Dai, 8, "8台", "はちだい", None, "Regular counter: no sound change."),
    c(CounterKind::Dai, 10, "10台", "じゅうだい", None, "Regular counter: no sound change."),
    // 時 (o'clock, 4/7/9 irregularities)
    c(CounterKind::Ji, 1, "1時", "いちじ", None, "Regular number + じ."),
    c(CounterKind::Ji, 4, "4時", "よじ", None, "Drops ん: よじ (not よんじ)."),
    c(CounterKind::Ji, 7, "7時", "しちじ", Some("ななじ"), "Standard しちじ (ななじ also used to avoid mishearing)."),
    c(CounterKind::Ji, 9, "9時", "くじ", None, "Uses く: くじ (not きゅうじ)."),
    c(CounterKind::Ji, 10, "10時", "じゅうじ", None, "Regular number + じ."),
    c(CounterKind::Ji, 12, "12時", "じゅうにじ", None, "Regular number + じ."),
    // 分 (minutes, f -> p gemination)
    c(CounterKind::Fun, 1, "1分", "いっぷん", None, "Gemination + p-shift: いっぷん."),
    c(CounterKind::Fun, 2, "2分", "にふん", None, "Regular ふん on 2."),
    c(CounterKind::Fun, 3, "3分", "さんぷん", None, "p-shift after ん: さんぷん."),
    c(CounterKind::Fun, 4, "4分", "よんぷん", Some("よんふん"), "Commonly よんぷん (よんふん also accepted)."),
    c(CounterKind::Fun, 5, "5分", "ごふん", None, "Regular ふん on 5."),
    c(CounterKind::Fun, 6, "6分", "ろっぷん", None, "Gemination + p-shift: ろっぷん."),
    c(CounterKind::Fun, 7, "7分", "ななふん", Some("しちふん"), "Regular ふん on 7."),
    c(CounterKind::Fun, 8, "8分", "はっぷん", Some("はちふん"), "Gemination + p-shift: はっぷん (はちふん also heard)."),
    c(CounterKind::Fun, 9, "9分", "きゅうふん", None, "Regular ふん on 9."),
    c(CounterKind::Fun, 10, "10分", "じゅっぷん", Some("じっぷん"), "Gemination + p-shift: じゅっぷん (じっぷん)."),
    c(CounterKind::Fun, 15, "15分", "じゅうごふん", None, "Ends in 5 → regular ごふん."),
    c(CounterKind::Fun, 30, "30分", "さんじゅっぷん", Some("さんじっぷん"), "Ends in 10 → geminate じゅっぷん."),
    // 円 (yen, hundreds & thousands euphony)
    c(CounterKind::En, 100, "100円", "ひゃくえん", None, "100 reads ひゃく (no いち)."),
    c(CounterKind::En, 300, "300円", "さんびゃくえん", None, "Rendaku: 300 = さんびゃく."),
    c(CounterKind::En, 400, "400円", "よんひゃくえん", None, "Regular ひゃく after よん."),
    c(CounterKind::En, 500, "500円", "ごひゃくえん", None, "Regular ひゃく after ご."),
    c(CounterKind::En, 600, "600円", "ろっぴゃくえん", None, "Gemination + p-shift: 600 = ろっぴゃく."),
    c(CounterKind::En, 800, "800円", "はっぴゃくえん", None, "Gemination + p-shift: 800 = はっぴゃく."),
    c(CounterKind::En, 1000, "1000円", "せんえん", Some("いっせんえん"), "Usually せんえん (formal: いっせんえん)."),
    c(CounterKind::En, 3000, "3000円", "さんぜんえん", None, "Rendaku: 3000 = さんぜん."),
    c(CounterKind::En, 8000, "8000円", "はっせんえん", None, "Gemination: 8000 = はっせん."),
    c(CounterKind::En, 10000, "10000円", "いちまんえん", None, "10,000 requires いち: いちまんえん."),
    // 匹 (small animals, h -> p/b)
    c(CounterKind::Hiki, 1, "1匹", "いっぴき", None, "Gemination + p-shift: いっぴき."),
    c(CounterKind::Hiki, 2, "2匹", "にひき", None, "Regular ひき on 2."),
    c(CounterKind::Hiki, 3, "3匹", "さんびき", None, "Rendaku after ん: さんびき."),
    c(CounterKind::Hiki, 4, "4匹", "よんひき", None, "Regular ひき on 4."),
    c(CounterKind::Hiki, 6, "6匹", "ろっぴき", None, "Gemination + p-shift: ろっぴき."),
    c(CounterKind::Hiki, 8, "8匹", "はっぴき", Some("はちひき"), "Gemination + p-shift: はっぴき."),
    c(CounterKind::Hiki, 10, "10匹", "じゅっぴき", Some("じっぴき"), "Gemination + p-shift: じゅっぴき."),
    // 個 (small round objects, gemination on 1/6/8/10)
    c(CounterKind::Ko, 1, "1個", "いっこ", None, "Gemination on 1: いっこ."),
    c(CounterKind::Ko, 3, "3個", "さんこ", None, "Regular こ on 3."),
    c(CounterKind::Ko, 6, "6個", "ろっこ", None, "Gemination on 6: ろっこ."),
    c(CounterKind::Ko, 8, "8個", "はっこ", Some("はちこ"), "Gemination on 8: はっこ."),
    c(CounterKind::Ko, 10, "10個", "じゅっこ", Some("じっこ"), "Gemination on 10: じゅっこ."),
    // 杯 (cups/bowls, h -> p/b)
    c(CounterKind::Hai, 1, "1杯", "いっぱい", None, "Gemination + p-shift: いっぱい."),
    c(CounterKind::Hai, 2, "2杯", "にはい", None, "Regular はい on 2."),
    c(CounterKind::Hai, 3, "3杯", "さんばい", None, "Rendaku after ん: さんばい."),
    c(CounterKind::Hai, 4, "4杯", "よんはい", None, "Regular はい on 4."),
    c(CounterKind::Hai, 6, "6杯", "ろっぱい", None, "Gemination + p-shift: ろっぱい."),
    c(CounterKind::Hai, 8, "8杯", "はっぱい", Some("はちはい"), "Gemination + p-shift: はっぱい."),
    c(CounterKind::Hai, 10, "10杯", "じゅっぱい", Some("じっぱい"), "Gemination + p-shift: じゅっぱい."),
    // 冊 (books, gemination on 1/8/10)
    c(CounterKind::Satsu, 1, "1冊", "いっさつ", None, "Gemination on 1: いっさつ."),
    c(CounterKind::Satsu, 3, "3冊", "さんさつ", None, "Regular さつ on 3."),
    c(CounterKind::Satsu, 6, "6冊", "ろくさつ", None, "Regular さつ on 6 (not geminated)."),
    c(CounterKind::Satsu, 8, "8冊", "はっさつ", Some("はちさつ"), "Gemination on 8: はっさつ."),
    c(CounterKind::Satsu, 10, "10冊", "じゅっさつ", Some("じっさつ"), "Gemination on 10: じゅっさつ."),
    // 階 (floors, 3rd floor rendaku)
    c(CounterKind::KaiFloor, 1, "1階", "いっかい", None, "Gemination on 1: いっかい."),
    c(CounterKind::KaiFloor, 2, "2階", "にかい", None, "Regular かい on 2."),
    c(CounterKind::KaiFloor, 3, "3階", "さんがい", Some("さんかい"), "Rendaku on 3rd floor: さんがい (さんかい also used)."),
    c(CounterKind::KaiFloor, 6, "6階", "ろっかい", None, "Gemination on 6: ろっかい."),
    c(CounterKind::KaiFloor, 8, "8階", "はっかい", Some("はちかい"), "Gemination on 8: はっかい."),
    c(CounterKind::KaiFloor, 10, "10階", "じゅっかい", Some("じっかい"), "Gemination on 10: じゅっかい."),
    // 回 (times/occurrences, 3 times is さんかい)
    c(CounterKind::KaiTimes, 1, "1回", "いっかい", None, "Gemination on 1: いっかい."),
    c(CounterKind::KaiTimes, 3, "3回", "さんかい", None, "No rendaku for occurrences: さんかい."),
    c(CounterKind::KaiTimes, 6, "6回", "ろっかい", None, "Gemination on 6: ろっかい."),
    c(CounterKind::KaiTimes, 8, "8回", "はっかい", Some("はちかい"), "Gemination on 8: はっかい."),
    c(CounterKind::KaiTimes, 10, "10回", "じゅっかい", Some("じっかい"), "Gemination on 10: じゅっかい."),
    // 日 (special calendar day readings)
    c(CounterKind::Nichi, 1, "1日", "ついたち", None, "Special calendar reading for the 1st of the month."),
    c(CounterKind::Nichi, 2, "2日", "ふつか", None, "Native day reading for the 2nd."),
    c(CounterKind::Nichi, 3, "3日", "みっか", None, "Geminate native day reading for the 3rd."),
    c(CounterKind::Nichi, 4, "4日", "よっか", None, "Geminate native day reading for the 4th."),
    c(CounterKind::Nichi, 5, "5日", "いつか", None, "Native day reading for the 5th."),
    c(CounterKind::Nichi, 6, "6日", "むいか", None, "Native day reading for the 6th."),
    c(CounterKind::Nichi, 7, "7日", "なのか", None, "Native day reading for the 7th."),
    c(CounterKind::Nichi, 8, "8日", "ようか", None, "Long vowel native day reading for the 8th."),
    c(CounterKind::Nichi, 9, "9日", "ここのか", None, "Native day reading for the 9th."),
    c(CounterKind::Nichi, 10, "10日", "とおか", None, "Native day reading for the 10th."),
    c(CounterKind::Nichi, 14, "14日", "じゅうよっか", None, "Combines じゅう + special よっか."),
    c(CounterKind::Nichi, 20, "20日", "はつか", None, "Special native reading for the 20th."),
    c(CounterKind::Nichi, 24, "24日", "にじゅうよっか", None, "Combines にじゅう + special よっか."),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CounterPrompt {
    pub kind: CounterKind,
    pub level: JlptLevel,
    pub stage: CurriculumStage,
    pub number: u32,
    pub display: String,
    pub expected_kana: String,
    pub alt_kana: Option<String>,
    pub note: String,
}

impl CounterPrompt {
    pub fn matches_input(&self, input: &str) -> bool {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return false;
        }
        reading_matches(trimmed, &self.expected_kana)
            || self
                .alt_kana
                .as_deref()
                .is_some_and(|alt| reading_matches(trimmed, alt))
    }
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Deterministically builds an offline counters drill scoped strictly up to `max_level`,
/// repeating counter kinds with recorded weakness `1 + w.min(4)` times before shuffling
/// and deduplicating `(kind, number)` so weak counters resurface without duplicates.
pub fn build_counter_drill_adaptive(
    max_level: JlptLevel,
    seed: u64,
    count: usize,
    weakness: &BTreeMap<String, u32>,
) -> Vec<CounterPrompt> {
    let mut pool: Vec<CounterEntry> = Vec::new();
    for &e in COUNTER_ENTRIES {
        if e.kind.level() > max_level {
            continue;
        }
        let weight = 1 + weakness.get(e.kind.code()).copied().unwrap_or(0).min(4) as usize;
        for _ in 0..weight {
            pool.push(e);
        }
    }
    if pool.is_empty() || count == 0 {
        return Vec::new();
    }

    let mut rng = seed.wrapping_add(0xF0F0_0F0F_1357_9BDF);
    for i in (1..pool.len()).rev() {
        let j = (splitmix64(&mut rng) as usize) % (i + 1);
        pool.swap(i, j);
    }

    let mut seen: HashSet<(CounterKind, u32)> = HashSet::new();
    let mut out = Vec::with_capacity(count);
    for e in pool {
        if out.len() >= count {
            break;
        }
        if !seen.insert((e.kind, e.number)) {
            continue;
        }
        out.push(CounterPrompt {
            kind: e.kind,
            level: e.kind.level(),
            stage: e.kind.stage(),
            number: e.number,
            display: e.display.to_string(),
            expected_kana: e.kana.to_string(),
            alt_kana: e.alt_kana.map(str::to_string),
            note: e.note.to_string(),
        });
    }
    out
}

/// Deterministically builds an offline counters drill scoped strictly up to `max_level`.
pub fn build_counter_drill(max_level: JlptLevel, seed: u64, count: usize) -> Vec<CounterPrompt> {
    build_counter_drill_adaptive(max_level, seed, count, &BTreeMap::new())
}
