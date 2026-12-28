//! Pure-Rust deterministic Japanese verb and adjective conjugation engine.
//! Supports JLPT N5-N2 godan, ichidan, irregular (`する`/`来る`/`行く`/`ある`),
//! い-adjective (`いい` included), and な-adjective drills with zero external dependencies.

use crate::model::{CurriculumStage, JlptLevel};
use crate::romaji::reading_matches;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum WordClass {
    Godan,
    Ichidan,
    Suru,
    Kuru,
    IAdj,
    NaAdj,
}

impl WordClass {
    pub fn label(self) -> &'static str {
        match self {
            WordClass::Godan => "Godan verb",
            WordClass::Ichidan => "Ichidan verb",
            WordClass::Suru => "Irregular (する)",
            WordClass::Kuru => "Irregular (来る)",
            WordClass::IAdj => "い-adjective",
            WordClass::NaAdj => "な-adjective",
        }
    }

    pub fn is_verb(self) -> bool {
        matches!(
            self,
            WordClass::Godan | WordClass::Ichidan | WordClass::Suru | WordClass::Kuru
        )
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ConjugationForm {
    // N5
    Polite,
    Negative,
    Past,
    TeForm,
    PoliteNegative,
    // N4
    Potential,
    Volitional,
    ConditionalBa,
    ConditionalTara,
    Imperative,
    // N3
    Passive,
    Causative,
    // N2
    CausativePassive,
}

impl ConjugationForm {
    pub const ALL: [ConjugationForm; 13] = [
        ConjugationForm::Polite,
        ConjugationForm::Negative,
        ConjugationForm::Past,
        ConjugationForm::TeForm,
        ConjugationForm::PoliteNegative,
        ConjugationForm::Potential,
        ConjugationForm::Volitional,
        ConjugationForm::ConditionalBa,
        ConjugationForm::ConditionalTara,
        ConjugationForm::Imperative,
        ConjugationForm::Passive,
        ConjugationForm::Causative,
        ConjugationForm::CausativePassive,
    ];

    pub fn label(self) -> &'static str {
        match self {
            ConjugationForm::Polite => "Polite (ます)",
            ConjugationForm::Negative => "Plain negative",
            ConjugationForm::Past => "Plain past",
            ConjugationForm::TeForm => "Te-form",
            ConjugationForm::PoliteNegative => "Polite negative",
            ConjugationForm::Potential => "Potential",
            ConjugationForm::Volitional => "Volitional",
            ConjugationForm::ConditionalBa => "Conditional (ば)",
            ConjugationForm::ConditionalTara => "Conditional (たら)",
            ConjugationForm::Imperative => "Imperative",
            ConjugationForm::Passive => "Passive",
            ConjugationForm::Causative => "Causative",
            ConjugationForm::CausativePassive => "Causative-passive",
        }
    }

    pub fn jp_hint(self) -> &'static str {
        match self {
            ConjugationForm::Polite => "〜ます / 〜です",
            ConjugationForm::Negative => "〜ない",
            ConjugationForm::Past => "〜た / 〜かった / 〜だった",
            ConjugationForm::TeForm => "〜て / 〜くて / 〜で",
            ConjugationForm::PoliteNegative => "〜ません / 〜くないです",
            ConjugationForm::Potential => "can do",
            ConjugationForm::Volitional => "let's",
            ConjugationForm::ConditionalBa => "if (〜ば / 〜なら)",
            ConjugationForm::ConditionalTara => "if / when (〜たら)",
            ConjugationForm::Imperative => "command",
            ConjugationForm::Passive => "be done",
            ConjugationForm::Causative => "make / let",
            ConjugationForm::CausativePassive => "be made to",
        }
    }

    pub fn min_level(self) -> JlptLevel {
        match self {
            ConjugationForm::Polite
            | ConjugationForm::Negative
            | ConjugationForm::Past
            | ConjugationForm::TeForm
            | ConjugationForm::PoliteNegative => JlptLevel::N5,
            ConjugationForm::Potential
            | ConjugationForm::Volitional
            | ConjugationForm::ConditionalBa
            | ConjugationForm::ConditionalTara
            | ConjugationForm::Imperative => JlptLevel::N4,
            ConjugationForm::Passive | ConjugationForm::Causative => JlptLevel::N3,
            ConjugationForm::CausativePassive => JlptLevel::N2,
        }
    }

    pub fn applicable_to(self, class: WordClass) -> bool {
        if class.is_verb() {
            true
        } else {
            matches!(
                self,
                ConjugationForm::Polite
                    | ConjugationForm::Negative
                    | ConjugationForm::Past
                    | ConjugationForm::TeForm
                    | ConjugationForm::PoliteNegative
                    | ConjugationForm::ConditionalBa
                    | ConjugationForm::ConditionalTara
            )
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Lexeme {
    pub level: JlptLevel,
    pub dict_kanji: &'static str,
    pub dict_kana: &'static str,
    pub meaning: &'static str,
    pub class: WordClass,
}

impl Lexeme {
    pub fn stage(self) -> CurriculumStage {
        match self.level {
            JlptLevel::N5 => CurriculumStage::N5Kanji,
            JlptLevel::N4 => CurriculumStage::N4Kanji,
            JlptLevel::N3 => CurriculumStage::N3Kanji,
            JlptLevel::N2 => CurriculumStage::N2Kanji,
            JlptLevel::N1 => CurriculumStage::N1Kanji,
        }
    }
}

const fn lex(
    level: JlptLevel,
    dict_kanji: &'static str,
    dict_kana: &'static str,
    meaning: &'static str,
    class: WordClass,
) -> Lexeme {
    Lexeme {
        level,
        dict_kanji,
        dict_kana,
        meaning,
        class,
    }
}

/// Originally curated JLPT N5-N2 verb & adjective bank covering every godan row,
/// irregular verbs, ichidan verbs, い-adjectives (incl. いい), and な-adjectives.
pub const LEXEME_BANK: &[Lexeme] = &[
    // N5 (26)
    lex(JlptLevel::N5, "買う", "かう", "to buy", WordClass::Godan),
    lex(JlptLevel::N5, "書く", "かく", "to write", WordClass::Godan),
    lex(JlptLevel::N5, "泳ぐ", "およぐ", "to swim", WordClass::Godan),
    lex(JlptLevel::N5, "話す", "はなす", "to speak", WordClass::Godan),
    lex(JlptLevel::N5, "待つ", "まつ", "to wait", WordClass::Godan),
    lex(JlptLevel::N5, "死ぬ", "しぬ", "to die", WordClass::Godan),
    lex(JlptLevel::N5, "遊ぶ", "あそぶ", "to play", WordClass::Godan),
    lex(JlptLevel::N5, "飲む", "のむ", "to drink", WordClass::Godan),
    lex(JlptLevel::N5, "作る", "つくる", "to make", WordClass::Godan),
    lex(JlptLevel::N5, "行く", "いく", "to go", WordClass::Godan),
    lex(JlptLevel::N5, "ある", "ある", "to exist (inanimate)", WordClass::Godan),
    lex(JlptLevel::N5, "帰る", "かえる", "to return home", WordClass::Godan),
    lex(JlptLevel::N5, "食べる", "たべる", "to eat", WordClass::Ichidan),
    lex(JlptLevel::N5, "見る", "みる", "to see / watch", WordClass::Ichidan),
    lex(JlptLevel::N5, "起きる", "おきる", "to wake up", WordClass::Ichidan),
    lex(JlptLevel::N5, "寝る", "ねる", "to sleep", WordClass::Ichidan),
    lex(JlptLevel::N5, "する", "する", "to do", WordClass::Suru),
    lex(JlptLevel::N5, "勉強する", "べんきょうする", "to study", WordClass::Suru),
    lex(JlptLevel::N5, "来る", "くる", "to come", WordClass::Kuru),
    lex(JlptLevel::N5, "いい", "いい", "good", WordClass::IAdj),
    lex(JlptLevel::N5, "高い", "たかい", "high / expensive", WordClass::IAdj),
    lex(JlptLevel::N5, "新しい", "あたらしい", "new", WordClass::IAdj),
    lex(JlptLevel::N5, "暑い", "あつい", "hot (weather)", WordClass::IAdj),
    lex(JlptLevel::N5, "静か", "しずか", "quiet", WordClass::NaAdj),
    lex(JlptLevel::N5, "元気", "げんき", "healthy / energetic", WordClass::NaAdj),
    lex(JlptLevel::N5, "便利", "べんり", "convenient", WordClass::NaAdj),
    // N4 (19)
    lex(JlptLevel::N4, "走る", "はしる", "to run", WordClass::Godan),
    lex(JlptLevel::N4, "切る", "きる", "to cut", WordClass::Godan),
    lex(JlptLevel::N4, "知る", "しる", "to know", WordClass::Godan),
    lex(JlptLevel::N4, "入る", "はいる", "to enter", WordClass::Godan),
    lex(JlptLevel::N4, "急ぐ", "いそぐ", "to hurry", WordClass::Godan),
    lex(JlptLevel::N4, "呼ぶ", "よぶ", "to call", WordClass::Godan),
    lex(JlptLevel::N4, "選ぶ", "えらぶ", "to choose", WordClass::Godan),
    lex(JlptLevel::N4, "落とす", "おとす", "to drop", WordClass::Godan),
    lex(JlptLevel::N4, "覚える", "おぼえる", "to memorize", WordClass::Ichidan),
    lex(JlptLevel::N4, "教える", "おしえる", "to teach", WordClass::Ichidan),
    lex(JlptLevel::N4, "決める", "きめる", "to decide", WordClass::Ichidan),
    lex(JlptLevel::N4, "続ける", "つづける", "to continue", WordClass::Ichidan),
    lex(JlptLevel::N4, "準備する", "じゅんびする", "to prepare", WordClass::Suru),
    lex(JlptLevel::N4, "難しい", "むずかしい", "difficult", WordClass::IAdj),
    lex(JlptLevel::N4, "優しい", "やさしい", "kind / gentle", WordClass::IAdj),
    lex(JlptLevel::N4, "忙しい", "いそがしい", "busy", WordClass::IAdj),
    lex(JlptLevel::N4, "親切", "しんせつ", "kind", WordClass::NaAdj),
    lex(JlptLevel::N4, "大切", "たいせつ", "important", WordClass::NaAdj),
    lex(JlptLevel::N4, "有名", "ゆうめい", "famous", WordClass::NaAdj),
    // N3 (13)
    lex(JlptLevel::N3, "届く", "とどく", "to reach / arrive", WordClass::Godan),
    lex(JlptLevel::N3, "移る", "うつる", "to move / shift", WordClass::Godan),
    lex(JlptLevel::N3, "直す", "なおす", "to fix / repair", WordClass::Godan),
    lex(JlptLevel::N3, "払う", "はらう", "to pay", WordClass::Godan),
    lex(JlptLevel::N3, "守る", "まもる", "to protect / obey", WordClass::Godan),
    lex(JlptLevel::N3, "働く", "はたらく", "to work", WordClass::Godan),
    lex(JlptLevel::N3, "比べる", "くらべる", "to compare", WordClass::Ichidan),
    lex(JlptLevel::N3, "信じる", "しんじる", "to believe", WordClass::Ichidan),
    lex(JlptLevel::N3, "増える", "ふえる", "to increase", WordClass::Ichidan),
    lex(JlptLevel::N3, "確認する", "かくにんする", "to confirm", WordClass::Suru),
    lex(JlptLevel::N3, "厳しい", "きびしい", "strict / severe", WordClass::IAdj),
    lex(JlptLevel::N3, "複雑", "ふくざつ", "complex", WordClass::NaAdj),
    lex(JlptLevel::N3, "必要", "ひつよう", "necessary", WordClass::NaAdj),
    // N2 (11)
    lex(JlptLevel::N2, "補う", "おぎなう", "to supplement", WordClass::Godan),
    lex(JlptLevel::N2, "省く", "はぶく", "to omit", WordClass::Godan),
    lex(JlptLevel::N2, "担う", "になう", "to bear / carry", WordClass::Godan),
    lex(JlptLevel::N2, "削る", "けずる", "to shave / reduce", WordClass::Godan),
    lex(JlptLevel::N2, "示す", "しめす", "to show / indicate", WordClass::Godan),
    lex(JlptLevel::N2, "設ける", "もうける", "to establish", WordClass::Ichidan),
    lex(JlptLevel::N2, "捉える", "とらえる", "to grasp / capture", WordClass::Ichidan),
    lex(JlptLevel::N2, "応じる", "おうじる", "to respond", WordClass::Ichidan),
    lex(JlptLevel::N2, "対応する", "たいおうする", "to handle / address", WordClass::Suru),
    lex(JlptLevel::N2, "明確", "めいかく", "clear / explicit", WordClass::NaAdj),
    lex(JlptLevel::N2, "適切", "てきせつ", "appropriate", WordClass::NaAdj),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConjugationResult {
    pub kanji: String,
    pub kana: String,
    pub alt_kana: Option<String>,
    pub rule_note: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConjugationPrompt {
    pub level: JlptLevel,
    pub stage: CurriculumStage,
    pub dict_kanji: String,
    pub dict_kana: String,
    pub meaning: String,
    pub class: WordClass,
    pub form: ConjugationForm,
    pub expected_kanji: String,
    pub expected_kana: String,
    pub alt_kana: Option<String>,
    pub rule_note: String,
}

impl ConjugationPrompt {
    pub fn matches_input(&self, input: &str) -> bool {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return false;
        }
        trimmed == self.expected_kanji
            || reading_matches(trimmed, &self.expected_kana)
            || self
                .alt_kana
                .as_deref()
                .is_some_and(|alt| reading_matches(trimmed, alt))
    }
}

struct GodanRow {
    i: &'static str,
    a: &'static str,
    e: &'static str,
    o: &'static str,
    te: &'static str,
    ta: &'static str,
    tara: &'static str,
}

fn godan_row(ending: char) -> Option<GodanRow> {
    let row = match ending {
        'う' => GodanRow { i: "い", a: "わ", e: "え", o: "お", te: "って", ta: "った", tara: "ったら" },
        'く' => GodanRow { i: "き", a: "か", e: "け", o: "こ", te: "いて", ta: "いた", tara: "いたら" },
        'ぐ' => GodanRow { i: "ぎ", a: "が", e: "げ", o: "ご", te: "いで", ta: "いだ", tara: "いだら" },
        'す' => GodanRow { i: "し", a: "さ", e: "せ", o: "そ", te: "して", ta: "した", tara: "したら" },
        'つ' => GodanRow { i: "ち", a: "た", e: "て", o: "と", te: "って", ta: "った", tara: "ったら" },
        'ぬ' => GodanRow { i: "に", a: "な", e: "ね", o: "の", te: "んで", ta: "んだ", tara: "んだら" },
        'ぶ' => GodanRow { i: "び", a: "ば", e: "べ", o: "ぼ", te: "んで", ta: "んだ", tara: "んだら" },
        'む' => GodanRow { i: "み", a: "ま", e: "め", o: "も", te: "んで", ta: "んだ", tara: "んだら" },
        'る' => GodanRow { i: "り", a: "ら", e: "れ", o: "ろ", te: "って", ta: "った", tara: "ったら" },
        _ => return None,
    };
    Some(row)
}

fn strip_last_char(s: &str) -> Option<(&str, char)> {
    let mut chars = s.char_indices();
    let (idx, ch) = chars.next_back()?;
    Some((&s[..idx], ch))
}

/// Computes the exact inflected Japanese form for a lexeme.
pub fn conjugate(lexeme: &Lexeme, form: ConjugationForm) -> Option<ConjugationResult> {
    if !form.applicable_to(lexeme.class) {
        return None;
    }

    match lexeme.class {
        WordClass::Godan => conjugate_godan(lexeme, form),
        WordClass::Ichidan => conjugate_ichidan(lexeme, form),
        WordClass::Suru => conjugate_suru(lexeme, form),
        WordClass::Kuru => conjugate_kuru(lexeme, form),
        WordClass::IAdj => conjugate_i_adj(lexeme, form),
        WordClass::NaAdj => conjugate_na_adj(lexeme, form),
    }
}

fn conjugate_godan(lexeme: &Lexeme, form: ConjugationForm) -> Option<ConjugationResult> {
    let (stem_k, end_k) = strip_last_char(lexeme.dict_kanji)?;
    let (stem_r, end_r) = strip_last_char(lexeme.dict_kana)?;
    if end_k != end_r {
        return None;
    }
    let row = godan_row(end_r)?;

    if lexeme.dict_kana == "ある" {
        match form {
            ConjugationForm::Negative => {
                return Some(ConjugationResult {
                    kanji: "ない".into(),
                    kana: "ない".into(),
                    alt_kana: None,
                    rule_note: "Irregular negative: ある becomes ない.".into(),
                });
            }
            ConjugationForm::PoliteNegative => {
                return Some(ConjugationResult {
                    kanji: "ありません".into(),
                    kana: "ありません".into(),
                    alt_kana: None,
                    rule_note: "Polite negative of ある is ありません.".into(),
                });
            }
            ConjugationForm::Potential => {
                return Some(ConjugationResult {
                    kanji: "ありえる".into(),
                    kana: "ありえる".into(),
                    alt_kana: Some("ありうる".into()),
                    rule_note: "Inanimate ある uses ありえる / ありうる (can exist/happen).".into(),
                });
            }
            ConjugationForm::Passive | ConjugationForm::Causative | ConjugationForm::CausativePassive => {
                return None;
            }
            _ => {}
        }
    }

    if lexeme.dict_kana == "いく" {
        match form {
            ConjugationForm::TeForm => {
                return Some(ConjugationResult {
                    kanji: format!("{stem_k}って"),
                    kana: format!("{stem_r}って"),
                    alt_kana: None,
                    rule_note: "Exception: 行く uses geminate って (not いて).".into(),
                });
            }
            ConjugationForm::Past => {
                return Some(ConjugationResult {
                    kanji: format!("{stem_k}った"),
                    kana: format!("{stem_r}った"),
                    alt_kana: None,
                    rule_note: "Exception: 行く uses geminate った (not いた).".into(),
                });
            }
            ConjugationForm::ConditionalTara => {
                return Some(ConjugationResult {
                    kanji: format!("{stem_k}ったら"),
                    kana: format!("{stem_r}ったら"),
                    alt_kana: None,
                    rule_note: "Exception: 行く forms past conditional 行ったら.".into(),
                });
            }
            _ => {}
        }
    }

    let (suf, alt_suf, note) = match form {
        ConjugationForm::Polite => (
            format!("{}ます", row.i),
            None,
            format!("Godan {end_r} → {} + ます.", row.i),
        ),
        ConjugationForm::Negative => (
            format!("{}ない", row.a),
            None,
            if end_r == 'う' {
                "Godan う shifts to わ before ない.".into()
            } else {
                format!("Godan {end_r} → {} + ない.", row.a)
            },
        ),
        ConjugationForm::Past => (
            row.ta.to_string(),
            None,
            format!("Godan onbin: {end_r} → {}.", row.ta),
        ),
        ConjugationForm::TeForm => (
            row.te.to_string(),
            None,
            format!("Godan onbin: {end_r} → {}.", row.te),
        ),
        ConjugationForm::PoliteNegative => (
            format!("{}ません", row.i),
            None,
            format!("Godan {end_r} → {} + ません.", row.i),
        ),
        ConjugationForm::Potential => (
            format!("{}る", row.e),
            None,
            format!("Godan {end_r} → {} + る.", row.e),
        ),
        ConjugationForm::Volitional => (
            format!("{}う", row.o),
            None,
            format!("Godan {end_r} → {} + う.", row.o),
        ),
        ConjugationForm::ConditionalBa => (
            format!("{}ば", row.e),
            None,
            format!("Godan {end_r} → {} + ば.", row.e),
        ),
        ConjugationForm::ConditionalTara => (
            row.tara.to_string(),
            None,
            format!("Godan past {end_r} → {} + ら.", row.ta),
        ),
        ConjugationForm::Imperative => (
            row.e.to_string(),
            None,
            format!("Godan imperative shifts {end_r} → {}.", row.e),
        ),
        ConjugationForm::Passive => (
            format!("{}れる", row.a),
            None,
            format!("Godan passive: {end_r} → {} + れる.", row.a),
        ),
        ConjugationForm::Causative => (
            format!("{}せる", row.a),
            None,
            format!("Godan causative: {end_r} → {} + せる.", row.a),
        ),
        ConjugationForm::CausativePassive => {
            let full = format!("{}せられる", row.a);
            if end_r == 'す' {
                (full, None, "す-ending godan uses uncontracted さ + せられる.".into())
            } else {
                let short = format!("{}される", row.a);
                (
                    full,
                    Some(short.clone()),
                    format!("Godan causative-passive: {}せられる (contracted: {short}).", row.a),
                )
            }
        }
    };

    Some(ConjugationResult {
        kanji: format!("{stem_k}{suf}"),
        kana: format!("{stem_r}{suf}"),
        alt_kana: alt_suf.map(|a| format!("{stem_r}{a}")),
        rule_note: note,
    })
}

fn conjugate_ichidan(lexeme: &Lexeme, form: ConjugationForm) -> Option<ConjugationResult> {
    let stem_k = lexeme.dict_kanji.strip_suffix('る')?;
    let stem_r = lexeme.dict_kana.strip_suffix('る')?;

    let (suf, note) = match form {
        ConjugationForm::Polite => ("ます", "Ichidan: drop る, add ます."),
        ConjugationForm::Negative => ("ない", "Ichidan: drop る, add ない."),
        ConjugationForm::Past => ("た", "Ichidan: drop る, add た."),
        ConjugationForm::TeForm => ("て", "Ichidan: drop る, add て."),
        ConjugationForm::PoliteNegative => ("ません", "Ichidan: drop る, add ません."),
        ConjugationForm::Potential => ("られる", "Ichidan standard potential: drop る, add られる."),
        ConjugationForm::Volitional => ("よう", "Ichidan volitional: drop る, add よう."),
        ConjugationForm::ConditionalBa => ("れば", "Ichidan conditional: drop る, add れば."),
        ConjugationForm::ConditionalTara => ("たら", "Ichidan past conditional: drop る, add たら."),
        ConjugationForm::Imperative => ("ろ", "Ichidan imperative: drop る, add ろ."),
        ConjugationForm::Passive => ("られる", "Ichidan passive: drop る, add られる."),
        ConjugationForm::Causative => ("させる", "Ichidan causative: drop る, add させる."),
        ConjugationForm::CausativePassive => ("させられる", "Ichidan causative-passive: drop る, add させられる."),
    };

    Some(ConjugationResult {
        kanji: format!("{stem_k}{suf}"),
        kana: format!("{stem_r}{suf}"),
        alt_kana: None,
        rule_note: note.into(),
    })
}

fn conjugate_suru(lexeme: &Lexeme, form: ConjugationForm) -> Option<ConjugationResult> {
    let stem_k = lexeme.dict_kanji.strip_suffix("する")?;
    let stem_r = lexeme.dict_kana.strip_suffix("する")?;

    let (suf, alt_suf, note) = match form {
        ConjugationForm::Polite => ("します", None, "Irregular: する → します."),
        ConjugationForm::Negative => ("しない", None, "Irregular: する → しない."),
        ConjugationForm::Past => ("した", None, "Irregular: する → した."),
        ConjugationForm::TeForm => ("して", None, "Irregular: する → して."),
        ConjugationForm::PoliteNegative => ("しません", None, "Irregular: する → しません."),
        ConjugationForm::Potential => ("できる", None, "Irregular: potential of する is できる."),
        ConjugationForm::Volitional => ("しよう", None, "Irregular: する → しよう."),
        ConjugationForm::ConditionalBa => ("すれば", None, "Irregular: する → すれば."),
        ConjugationForm::ConditionalTara => ("したら", None, "Irregular: する → したら."),
        ConjugationForm::Imperative => ("しろ", Some("せよ"), "Irregular: する → しろ (literary: せよ)."),
        ConjugationForm::Passive => ("される", None, "Irregular: する → される."),
        ConjugationForm::Causative => ("させる", None, "Irregular: する → させる."),
        ConjugationForm::CausativePassive => ("させられる", None, "Irregular: する → させられる."),
    };

    Some(ConjugationResult {
        kanji: format!("{stem_k}{suf}"),
        kana: format!("{stem_r}{suf}"),
        alt_kana: alt_suf.map(|a| format!("{stem_r}{a}")),
        rule_note: note.into(),
    })
}

fn conjugate_kuru(lexeme: &Lexeme, form: ConjugationForm) -> Option<ConjugationResult> {
    let stem_k = lexeme.dict_kanji.strip_suffix("来る")?;
    let stem_r = lexeme.dict_kana.strip_suffix("くる")?;

    let (k_suf, r_suf, note) = match form {
        ConjugationForm::Polite => ("来ます", "きます", "Irregular: 来る → き-ます."),
        ConjugationForm::Negative => ("来ない", "こない", "Irregular: 来る → こ-ない."),
        ConjugationForm::Past => ("来た", "きた", "Irregular: 来る → き-た."),
        ConjugationForm::TeForm => ("来て", "きて", "Irregular: 来る → き-て."),
        ConjugationForm::PoliteNegative => ("来ません", "きません", "Irregular: 来る → き-ません."),
        ConjugationForm::Potential => ("来られる", "こられる", "Irregular: 来る → こ-られる."),
        ConjugationForm::Volitional => ("来よう", "こよう", "Irregular: 来る → こ-よう."),
        ConjugationForm::ConditionalBa => ("来れば", "くれば", "Irregular: 来る → く-れば."),
        ConjugationForm::ConditionalTara => ("来たら", "きたら", "Irregular: 来る → き-たら."),
        ConjugationForm::Imperative => ("来い", "こい", "Irregular: 来る → こい."),
        ConjugationForm::Passive => ("来られる", "こられる", "Irregular: 来る → こ-られる."),
        ConjugationForm::Causative => ("来させる", "こさせる", "Irregular: 来る → こ-させる."),
        ConjugationForm::CausativePassive => ("来させられる", "こさせられる", "Irregular: 来る → こ-させられる."),
    };

    Some(ConjugationResult {
        kanji: format!("{stem_k}{k_suf}"),
        kana: format!("{stem_r}{r_suf}"),
        alt_kana: None,
        rule_note: note.into(),
    })
}

fn conjugate_i_adj(lexeme: &Lexeme, form: ConjugationForm) -> Option<ConjugationResult> {
    if lexeme.dict_kana == "いい" {
        let (kanji, kana, alt_kana, rule_note) = match form {
            ConjugationForm::Polite => ("いいです", "いいです", Some("よいです"), "いい stays いい before です (formal: よいです)."),
            ConjugationForm::Negative => ("よくない", "よくない", None, "Irregular: いい inflects on stem よ- → よくない."),
            ConjugationForm::Past => ("よかった", "よかった", None, "Irregular: いい inflects on stem よ- → よかった."),
            ConjugationForm::TeForm => ("よくて", "よくて", None, "Irregular: いい inflects on stem よ- → よくて."),
            ConjugationForm::PoliteNegative => ("よくないです", "よくないです", Some("よくありません"), "Irregular stem よ- + くないです / くありません."),
            ConjugationForm::ConditionalBa => ("よければ", "よければ", None, "Irregular: いい inflects on stem よ- → よければ."),
            ConjugationForm::ConditionalTara => ("よかったら", "よかったら", None, "Irregular: いい inflects on stem よ- → よかったら."),
            _ => return None,
        };
        return Some(ConjugationResult {
            kanji: kanji.into(),
            kana: kana.into(),
            alt_kana: alt_kana.map(str::to_string),
            rule_note: rule_note.into(),
        });
    }

    let stem_k = lexeme.dict_kanji.strip_suffix('い')?;
    let stem_r = lexeme.dict_kana.strip_suffix('い')?;

    let (suf, alt_suf, note) = match form {
        ConjugationForm::Polite => ("いです", None, "い-adjective polite: add です."),
        ConjugationForm::Negative => ("くない", None, "い-adjective negative: replace い with くない."),
        ConjugationForm::Past => ("かった", None, "い-adjective past: replace い with かった."),
        ConjugationForm::TeForm => ("くて", None, "い-adjective te-form: replace い with くて."),
        ConjugationForm::PoliteNegative => (
            "くないです",
            Some("くありません"),
            "い-adjective polite negative: くないです or くありません.",
        ),
        ConjugationForm::ConditionalBa => ("ければ", None, "い-adjective conditional: replace い with ければ."),
        ConjugationForm::ConditionalTara => ("かったら", None, "い-adjective past conditional: replace い with かったら."),
        _ => return None,
    };

    Some(ConjugationResult {
        kanji: format!("{stem_k}{suf}"),
        kana: format!("{stem_r}{suf}"),
        alt_kana: alt_suf.map(|a| format!("{stem_r}{a}")),
        rule_note: note.into(),
    })
}

fn conjugate_na_adj(lexeme: &Lexeme, form: ConjugationForm) -> Option<ConjugationResult> {
    let stem_k = lexeme.dict_kanji;
    let stem_r = lexeme.dict_kana;

    let (suf, alt_suf, note) = match form {
        ConjugationForm::Polite => ("です", None, "な-adjective polite: stem + です."),
        ConjugationForm::Negative => ("じゃない", Some("ではない"), "な-adjective negative: じゃない (formal: ではない)."),
        ConjugationForm::Past => ("だった", None, "な-adjective past: stem + だった."),
        ConjugationForm::TeForm => ("で", None, "な-adjective te-form: stem + で."),
        ConjugationForm::PoliteNegative => (
            "じゃありません",
            Some("ではありません"),
            "な-adjective polite negative: じゃありません / ではありません.",
        ),
        ConjugationForm::ConditionalBa => ("なら", Some("であれば"), "な-adjective conditional: なら (formal: であれば)."),
        ConjugationForm::ConditionalTara => ("だったら", None, "な-adjective past conditional: stem + だったら."),
        _ => return None,
    };

    Some(ConjugationResult {
        kanji: format!("{stem_k}{suf}"),
        kana: format!("{stem_r}{suf}"),
        alt_kana: alt_suf.map(|a| format!("{stem_r}{a}")),
        rule_note: note.into(),
    })
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Deterministically builds an offline conjugation drill scoped strictly up to `max_level`.
/// Uses splitmix64 so it works identically on WASM, Android, iOS, and desktop with no OS entropy.
pub fn build_conjugation_drill(
    max_level: JlptLevel,
    seed: u64,
    count: usize,
) -> Vec<ConjugationPrompt> {
    let mut pool: Vec<(Lexeme, ConjugationForm, ConjugationResult)> = Vec::new();
    for &lexeme in LEXEME_BANK {
        if lexeme.level > max_level {
            continue;
        }
        for form in ConjugationForm::ALL {
            if form.min_level() > max_level {
                continue;
            }
            if let Some(res) = conjugate(&lexeme, form) {
                pool.push((lexeme, form, res));
            }
        }
    }

    if pool.is_empty() || count == 0 {
        return Vec::new();
    }

    let mut rng = seed.wrapping_add(0xA5A5_5A5A_1234_5678);
    for i in (1..pool.len()).rev() {
        let j = (splitmix64(&mut rng) as usize) % (i + 1);
        pool.swap(i, j);
    }

    pool.into_iter()
        .take(count)
        .map(|(lexeme, form, res)| ConjugationPrompt {
            level: lexeme.level,
            stage: lexeme.stage(),
            dict_kanji: lexeme.dict_kanji.to_string(),
            dict_kana: lexeme.dict_kana.to_string(),
            meaning: lexeme.meaning.to_string(),
            class: lexeme.class,
            form,
            expected_kanji: res.kanji,
            expected_kana: res.kana,
            alt_kana: res.alt_kana,
            rule_note: res.rule_note,
        })
        .collect()
}
