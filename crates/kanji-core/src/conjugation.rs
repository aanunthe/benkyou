//! Pure-Rust deterministic Japanese conjugation, transitivity-pair, and keigo drill engine.
//! Supports JLPT N5-N1 godan, ichidan, irregular (`する`/`来る`/`行く`/`ある`),
//! い-adjective (`いい` included), and な-adjective inflections, transitive/intransitive
//! verb pairs (`自動詞・他動詞`), and honorific/humble (`尊敬語・謙譲語`) drills.

use crate::model::{CurriculumStage, JlptLevel};
use crate::romaji::reading_matches;
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, HashSet};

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
    PolitePast,
    Negative,
    NegativePast,
    Past,
    TeForm,
    PoliteNegative,
    PoliteNegativePast,
    // N4
    Potential,
    Volitional,
    ConditionalBa,
    ConditionalTara,
    Imperative,
    Desiderative,
    TeNegative,
    // N3
    Passive,
    Causative,
    // N2
    CausativePassive,
}

impl ConjugationForm {
    pub const ALL: [ConjugationForm; 18] = [
        ConjugationForm::Polite,
        ConjugationForm::PolitePast,
        ConjugationForm::Negative,
        ConjugationForm::NegativePast,
        ConjugationForm::Past,
        ConjugationForm::TeForm,
        ConjugationForm::PoliteNegative,
        ConjugationForm::PoliteNegativePast,
        ConjugationForm::Potential,
        ConjugationForm::Volitional,
        ConjugationForm::ConditionalBa,
        ConjugationForm::ConditionalTara,
        ConjugationForm::Imperative,
        ConjugationForm::Desiderative,
        ConjugationForm::TeNegative,
        ConjugationForm::Passive,
        ConjugationForm::Causative,
        ConjugationForm::CausativePassive,
    ];

    pub fn code(self) -> &'static str {
        match self {
            ConjugationForm::Polite => "polite",
            ConjugationForm::PolitePast => "polite_past",
            ConjugationForm::Negative => "negative",
            ConjugationForm::NegativePast => "negative_past",
            ConjugationForm::Past => "past",
            ConjugationForm::TeForm => "te_form",
            ConjugationForm::PoliteNegative => "polite_negative",
            ConjugationForm::PoliteNegativePast => "polite_negative_past",
            ConjugationForm::Potential => "potential",
            ConjugationForm::Volitional => "volitional",
            ConjugationForm::ConditionalBa => "conditional_ba",
            ConjugationForm::ConditionalTara => "conditional_tara",
            ConjugationForm::Imperative => "imperative",
            ConjugationForm::Desiderative => "desiderative",
            ConjugationForm::TeNegative => "te_negative",
            ConjugationForm::Passive => "passive",
            ConjugationForm::Causative => "causative",
            ConjugationForm::CausativePassive => "causative_passive",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            ConjugationForm::Polite => "Polite (ます)",
            ConjugationForm::PolitePast => "Polite past",
            ConjugationForm::Negative => "Plain negative",
            ConjugationForm::NegativePast => "Plain negative past",
            ConjugationForm::Past => "Plain past",
            ConjugationForm::TeForm => "Te-form",
            ConjugationForm::PoliteNegative => "Polite negative",
            ConjugationForm::PoliteNegativePast => "Polite negative past",
            ConjugationForm::Potential => "Potential",
            ConjugationForm::Volitional => "Volitional",
            ConjugationForm::ConditionalBa => "Conditional (ば)",
            ConjugationForm::ConditionalTara => "Conditional (たら)",
            ConjugationForm::Imperative => "Imperative",
            ConjugationForm::Desiderative => "Desiderative (want to)",
            ConjugationForm::TeNegative => "Negative te-form",
            ConjugationForm::Passive => "Passive",
            ConjugationForm::Causative => "Causative",
            ConjugationForm::CausativePassive => "Causative-passive",
        }
    }

    pub fn jp_hint(self) -> &'static str {
        match self {
            ConjugationForm::Polite => "〜ます / 〜です",
            ConjugationForm::PolitePast => "〜ました / 〜でした",
            ConjugationForm::Negative => "〜ない",
            ConjugationForm::NegativePast => "〜なかった / 〜くなかった",
            ConjugationForm::Past => "〜た / 〜かった / 〜だった",
            ConjugationForm::TeForm => "〜て / 〜くて / 〜で",
            ConjugationForm::PoliteNegative => "〜ません / 〜くないです",
            ConjugationForm::PoliteNegativePast => "〜ませんでした / 〜くなかったです",
            ConjugationForm::Potential => "can do",
            ConjugationForm::Volitional => "let's",
            ConjugationForm::ConditionalBa => "if (〜ば / 〜なら)",
            ConjugationForm::ConditionalTara => "if / when (〜たら)",
            ConjugationForm::Imperative => "command",
            ConjugationForm::Desiderative => "〜たい (want to)",
            ConjugationForm::TeNegative => "〜ないで (without doing)",
            ConjugationForm::Passive => "be done",
            ConjugationForm::Causative => "make / let",
            ConjugationForm::CausativePassive => "be made to",
        }
    }

    pub fn min_level(self) -> JlptLevel {
        match self {
            ConjugationForm::Polite
            | ConjugationForm::PolitePast
            | ConjugationForm::Negative
            | ConjugationForm::NegativePast
            | ConjugationForm::Past
            | ConjugationForm::TeForm
            | ConjugationForm::PoliteNegative
            | ConjugationForm::PoliteNegativePast => JlptLevel::N5,
            ConjugationForm::Potential
            | ConjugationForm::Volitional
            | ConjugationForm::ConditionalBa
            | ConjugationForm::ConditionalTara
            | ConjugationForm::Imperative
            | ConjugationForm::Desiderative
            | ConjugationForm::TeNegative => JlptLevel::N4,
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
                    | ConjugationForm::PolitePast
                    | ConjugationForm::Negative
                    | ConjugationForm::NegativePast
                    | ConjugationForm::Past
                    | ConjugationForm::TeForm
                    | ConjugationForm::PoliteNegative
                    | ConjugationForm::PoliteNegativePast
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

/// Originally curated JLPT N5-N1 verb & adjective bank covering every godan row,
/// irregular verbs, ichidan verbs, い-adjectives (incl. いい), and な-adjectives.
pub const LEXEME_BANK: &[Lexeme] = &[
    // N5 (36)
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
    lex(JlptLevel::N5, "会う", "あう", "to meet", WordClass::Godan),
    lex(JlptLevel::N5, "聞く", "きく", "to listen / ask", WordClass::Godan),
    lex(JlptLevel::N5, "読む", "よむ", "to read", WordClass::Godan),
    lex(JlptLevel::N5, "立つ", "たつ", "to stand", WordClass::Godan),
    lex(JlptLevel::N5, "出す", "だす", "to take out / submit", WordClass::Godan),
    lex(JlptLevel::N5, "食べる", "たべる", "to eat", WordClass::Ichidan),
    lex(JlptLevel::N5, "見る", "みる", "to see / watch", WordClass::Ichidan),
    lex(JlptLevel::N5, "起きる", "おきる", "to wake up", WordClass::Ichidan),
    lex(JlptLevel::N5, "寝る", "ねる", "to sleep", WordClass::Ichidan),
    lex(JlptLevel::N5, "開ける", "あける", "to open (something)", WordClass::Ichidan),
    lex(JlptLevel::N5, "閉める", "しめる", "to close (something)", WordClass::Ichidan),
    lex(JlptLevel::N5, "借りる", "かりる", "to borrow", WordClass::Ichidan),
    lex(JlptLevel::N5, "する", "する", "to do", WordClass::Suru),
    lex(JlptLevel::N5, "勉強する", "べんきょうする", "to study", WordClass::Suru),
    lex(JlptLevel::N5, "来る", "くる", "to come", WordClass::Kuru),
    lex(JlptLevel::N5, "いい", "いい", "good", WordClass::IAdj),
    lex(JlptLevel::N5, "高い", "たかい", "high / expensive", WordClass::IAdj),
    lex(JlptLevel::N5, "新しい", "あたらしい", "new", WordClass::IAdj),
    lex(JlptLevel::N5, "暑い", "あつい", "hot (weather)", WordClass::IAdj),
    lex(JlptLevel::N5, "大きい", "おおきい", "big / large", WordClass::IAdj),
    lex(JlptLevel::N5, "静か", "しずか", "quiet", WordClass::NaAdj),
    lex(JlptLevel::N5, "元気", "げんき", "healthy / energetic", WordClass::NaAdj),
    lex(JlptLevel::N5, "便利", "べんり", "convenient", WordClass::NaAdj),
    lex(JlptLevel::N5, "好き", "すき", "liked / fond of", WordClass::NaAdj),
    // N4 (32)
    lex(JlptLevel::N4, "走る", "はしる", "to run", WordClass::Godan),
    lex(JlptLevel::N4, "切る", "きる", "to cut", WordClass::Godan),
    lex(JlptLevel::N4, "知る", "しる", "to know", WordClass::Godan),
    lex(JlptLevel::N4, "入る", "はいる", "to enter", WordClass::Godan),
    lex(JlptLevel::N4, "急ぐ", "いそぐ", "to hurry", WordClass::Godan),
    lex(JlptLevel::N4, "呼ぶ", "よぶ", "to call", WordClass::Godan),
    lex(JlptLevel::N4, "選ぶ", "えらぶ", "to choose", WordClass::Godan),
    lex(JlptLevel::N4, "落とす", "おとす", "to drop", WordClass::Godan),
    lex(JlptLevel::N4, "探す", "さがす", "to search for", WordClass::Godan),
    lex(JlptLevel::N4, "運ぶ", "はこぶ", "to carry / transport", WordClass::Godan),
    lex(JlptLevel::N4, "笑う", "わらう", "to laugh / smile", WordClass::Godan),
    lex(JlptLevel::N4, "勝つ", "かつ", "to win", WordClass::Godan),
    lex(JlptLevel::N4, "覚える", "おぼえる", "to memorize", WordClass::Ichidan),
    lex(JlptLevel::N4, "教える", "おしえる", "to teach", WordClass::Ichidan),
    lex(JlptLevel::N4, "決める", "きめる", "to decide", WordClass::Ichidan),
    lex(JlptLevel::N4, "続ける", "つづける", "to continue", WordClass::Ichidan),
    lex(JlptLevel::N4, "調べる", "しらべる", "to investigate / look up", WordClass::Ichidan),
    lex(JlptLevel::N4, "捨てる", "すてる", "to throw away", WordClass::Ichidan),
    lex(JlptLevel::N4, "迎える", "むかえる", "to welcome / pick up", WordClass::Ichidan),
    lex(JlptLevel::N4, "建てる", "たてる", "to build", WordClass::Ichidan),
    lex(JlptLevel::N4, "準備する", "じゅんびする", "to prepare", WordClass::Suru),
    lex(JlptLevel::N4, "案内する", "あんないする", "to guide", WordClass::Suru),
    lex(JlptLevel::N4, "説明する", "せつめいする", "to explain", WordClass::Suru),
    lex(JlptLevel::N4, "難しい", "むずかしい", "difficult", WordClass::IAdj),
    lex(JlptLevel::N4, "優しい", "やさしい", "kind / gentle", WordClass::IAdj),
    lex(JlptLevel::N4, "忙しい", "いそがしい", "busy", WordClass::IAdj),
    lex(JlptLevel::N4, "嬉しい", "うれしい", "happy / glad", WordClass::IAdj),
    lex(JlptLevel::N4, "怖い", "こわい", "scary / afraid", WordClass::IAdj),
    lex(JlptLevel::N4, "親切", "しんせつ", "kind", WordClass::NaAdj),
    lex(JlptLevel::N4, "大切", "たいせつ", "important", WordClass::NaAdj),
    lex(JlptLevel::N4, "有名", "ゆうめい", "famous", WordClass::NaAdj),
    lex(JlptLevel::N4, "丁寧", "ていねい", "polite / careful", WordClass::NaAdj),
    // N3 (27)
    lex(JlptLevel::N3, "届く", "とどく", "to reach / arrive", WordClass::Godan),
    lex(JlptLevel::N3, "移る", "うつる", "to move / shift", WordClass::Godan),
    lex(JlptLevel::N3, "直す", "なおす", "to fix / repair", WordClass::Godan),
    lex(JlptLevel::N3, "払う", "はらう", "to pay", WordClass::Godan),
    lex(JlptLevel::N3, "守る", "まもる", "to protect / obey", WordClass::Godan),
    lex(JlptLevel::N3, "働く", "はたらく", "to work", WordClass::Godan),
    lex(JlptLevel::N3, "通う", "かよう", "to commute / attend", WordClass::Godan),
    lex(JlptLevel::N3, "残す", "のこす", "to leave behind", WordClass::Godan),
    lex(JlptLevel::N3, "防ぐ", "ふせぐ", "to prevent / defend", WordClass::Godan),
    lex(JlptLevel::N3, "結ぶ", "むすぶ", "to tie / conclude", WordClass::Godan),
    lex(JlptLevel::N3, "育つ", "そだつ", "to grow up", WordClass::Godan),
    lex(JlptLevel::N3, "比べる", "くらべる", "to compare", WordClass::Ichidan),
    lex(JlptLevel::N3, "信じる", "しんじる", "to believe", WordClass::Ichidan),
    lex(JlptLevel::N3, "増える", "ふえる", "to increase", WordClass::Ichidan),
    lex(JlptLevel::N3, "認める", "みとめる", "to recognize / admit", WordClass::Ichidan),
    lex(JlptLevel::N3, "避ける", "さける", "to avoid", WordClass::Ichidan),
    lex(JlptLevel::N3, "伝える", "つたえる", "to convey / tell", WordClass::Ichidan),
    lex(JlptLevel::N3, "求める", "もとめる", "to seek / demand", WordClass::Ichidan),
    lex(JlptLevel::N3, "確認する", "かくにんする", "to confirm", WordClass::Suru),
    lex(JlptLevel::N3, "相談する", "そうだんする", "to consult", WordClass::Suru),
    lex(JlptLevel::N3, "賛成する", "さんせいする", "to agree / approve", WordClass::Suru),
    lex(JlptLevel::N3, "厳しい", "きびしい", "strict / severe", WordClass::IAdj),
    lex(JlptLevel::N3, "悔しい", "くやしい", "frustrating / regrettable", WordClass::IAdj),
    lex(JlptLevel::N3, "正しい", "ただしい", "correct / right", WordClass::IAdj),
    lex(JlptLevel::N3, "複雑", "ふくざつ", "complex", WordClass::NaAdj),
    lex(JlptLevel::N3, "必要", "ひつよう", "necessary", WordClass::NaAdj),
    lex(JlptLevel::N3, "安全", "あんぜん", "safe", WordClass::NaAdj),
    // N2 (25)
    lex(JlptLevel::N2, "補う", "おぎなう", "to supplement", WordClass::Godan),
    lex(JlptLevel::N2, "省く", "はぶく", "to omit", WordClass::Godan),
    lex(JlptLevel::N2, "担う", "になう", "to bear / carry", WordClass::Godan),
    lex(JlptLevel::N2, "削る", "けずる", "to shave / reduce", WordClass::Godan),
    lex(JlptLevel::N2, "示す", "しめす", "to show / indicate", WordClass::Godan),
    lex(JlptLevel::N2, "扱う", "あつかう", "to handle / treat", WordClass::Godan),
    lex(JlptLevel::N2, "導く", "みちびく", "to guide / lead", WordClass::Godan),
    lex(JlptLevel::N2, "促す", "うながす", "to urge / prompt", WordClass::Godan),
    lex(JlptLevel::N2, "保つ", "たもつ", "to maintain / keep", WordClass::Godan),
    lex(JlptLevel::N2, "臨む", "のぞむ", "to face / attend", WordClass::Godan),
    lex(JlptLevel::N2, "及ぼす", "およぼす", "to exert / cause", WordClass::Godan),
    lex(JlptLevel::N2, "設ける", "もうける", "to establish", WordClass::Ichidan),
    lex(JlptLevel::N2, "捉える", "とらえる", "to grasp / capture", WordClass::Ichidan),
    lex(JlptLevel::N2, "応じる", "おうじる", "to respond", WordClass::Ichidan),
    lex(JlptLevel::N2, "述べる", "のべる", "to state / express", WordClass::Ichidan),
    lex(JlptLevel::N2, "掲げる", "かかげる", "to put up / advocate", WordClass::Ichidan),
    lex(JlptLevel::N2, "改める", "あらためる", "to revise / reform", WordClass::Ichidan),
    lex(JlptLevel::N2, "妨げる", "さまたげる", "to hinder / obstruct", WordClass::Ichidan),
    lex(JlptLevel::N2, "対応する", "たいおうする", "to handle / address", WordClass::Suru),
    lex(JlptLevel::N2, "把握する", "はあくする", "to grasp / comprehend", WordClass::Suru),
    lex(JlptLevel::N2, "検討する", "けんとうする", "to examine / review", WordClass::Suru),
    lex(JlptLevel::N2, "乏しい", "とぼしい", "scarce / lacking", WordClass::IAdj),
    lex(JlptLevel::N2, "明確", "めいかく", "clear / explicit", WordClass::NaAdj),
    lex(JlptLevel::N2, "適切", "てきせつ", "appropriate", WordClass::NaAdj),
    lex(JlptLevel::N2, "慎重", "しんちょう", "cautious / prudent", WordClass::NaAdj),
    // N1 (12)
    lex(JlptLevel::N1, "貫く", "つらぬく", "to pierce / stay true to", WordClass::Godan),
    lex(JlptLevel::N1, "償う", "つぐなう", "to compensate / atone", WordClass::Godan),
    lex(JlptLevel::N1, "募る", "つのる", "to grow stronger / recruit", WordClass::Godan),
    lex(JlptLevel::N1, "覆す", "くつがえす", "to overturn", WordClass::Godan),
    lex(JlptLevel::N1, "企てる", "くわだてる", "to plot / scheme", WordClass::Ichidan),
    lex(JlptLevel::N1, "遂げる", "とげる", "to accomplish / achieve", WordClass::Ichidan),
    lex(JlptLevel::N1, "省みる", "かえりみる", "to reflect on / look back", WordClass::Ichidan),
    lex(JlptLevel::N1, "撤回する", "てっかいする", "to withdraw / retract", WordClass::Suru),
    lex(JlptLevel::N1, "是正する", "ぜせいする", "to rectify / correct", WordClass::Suru),
    lex(JlptLevel::N1, "著しい", "いちじるしい", "remarkable / marked", WordClass::IAdj),
    lex(JlptLevel::N1, "潔い", "いさぎよい", "graceful / resolute", WordClass::IAdj),
    lex(JlptLevel::N1, "顕著", "けんちょ", "conspicuous / notable", WordClass::NaAdj),
    // --- Wave 6 expansion (+52 unique N5-N1 lexemes -> 184 total) ---
    lex(JlptLevel::N5, "使う", "つかう", "to use", WordClass::Godan),
    lex(JlptLevel::N5, "歩く", "あるく", "to walk", WordClass::Godan),
    lex(JlptLevel::N5, "脱ぐ", "ぬぐ", "to take off (clothes)", WordClass::Godan),
    lex(JlptLevel::N5, "貸す", "かす", "to lend", WordClass::Godan),
    lex(JlptLevel::N5, "持つ", "もつ", "to hold / carry", WordClass::Godan),
    lex(JlptLevel::N5, "飛ぶ", "とぶ", "to fly / jump", WordClass::Godan),
    lex(JlptLevel::N5, "休む", "やすむ", "to rest / be absent", WordClass::Godan),
    lex(JlptLevel::N5, "乗る", "のる", "to ride / board", WordClass::Godan),
    lex(JlptLevel::N5, "浴びる", "あびる", "to take a shower", WordClass::Ichidan),
    lex(JlptLevel::N5, "着る", "きる", "to wear (upper body)", WordClass::Ichidan),
    lex(JlptLevel::N5, "安い", "やすい", "inexpensive / cheap", WordClass::IAdj),
    lex(JlptLevel::N5, "寒い", "さむい", "cold (weather)", WordClass::IAdj),
    lex(JlptLevel::N4, "洗う", "あらう", "to wash", WordClass::Godan),
    lex(JlptLevel::N4, "置く", "おく", "to put / place", WordClass::Godan),
    lex(JlptLevel::N4, "注ぐ", "そそぐ", "to pour", WordClass::Godan),
    lex(JlptLevel::N4, "押す", "おす", "to push / press", WordClass::Godan),
    lex(JlptLevel::N4, "打つ", "うつ", "to hit / type", WordClass::Godan),
    lex(JlptLevel::N4, "並ぶ", "ならぶ", "to line up", WordClass::Godan),
    lex(JlptLevel::N4, "頼む", "たのむ", "to ask / request", WordClass::Godan),
    lex(JlptLevel::N4, "祈る", "いのる", "to pray / wish", WordClass::Godan),
    lex(JlptLevel::N4, "褒める", "ほめる", "to praise", WordClass::Ichidan),
    lex(JlptLevel::N4, "確かめる", "たしかめる", "to verify", WordClass::Ichidan),
    lex(JlptLevel::N4, "連絡する", "れんらくする", "to contact", WordClass::Suru),
    lex(JlptLevel::N4, "甘い", "あまい", "sweet / lenient", WordClass::IAdj),
    lex(JlptLevel::N3, "習う", "ならう", "to learn", WordClass::Godan),
    lex(JlptLevel::N3, "磨く", "みがく", "to polish / brush", WordClass::Godan),
    lex(JlptLevel::N3, "稼ぐ", "かせぐ", "to earn", WordClass::Godan),
    lex(JlptLevel::N3, "許す", "ゆるす", "to forgive / permit", WordClass::Godan),
    lex(JlptLevel::N3, "育てる", "そだてる", "to raise / nurture", WordClass::Ichidan),
    lex(JlptLevel::N3, "並べる", "ならべる", "to arrange", WordClass::Ichidan),
    lex(JlptLevel::N3, "解決する", "かいけつする", "to solve / resolve", WordClass::Suru),
    lex(JlptLevel::N3, "参加する", "さんかする", "to participate", WordClass::Suru),
    lex(JlptLevel::N3, "珍しい", "めずらしい", "rare / unusual", WordClass::IAdj),
    lex(JlptLevel::N3, "快適", "かいてき", "comfortable / pleasant", WordClass::NaAdj),
    lex(JlptLevel::N2, "担ぐ", "かつぐ", "to shoulder / carry", WordClass::Godan),
    lex(JlptLevel::N2, "砕く", "くだく", "to smash / break down", WordClass::Godan),
    lex(JlptLevel::N2, "尽くす", "つくす", "to devote / exhaust", WordClass::Godan),
    lex(JlptLevel::N2, "蓄える", "たくわえる", "to store / stockpile", WordClass::Ichidan),
    lex(JlptLevel::N2, "整える", "ととのえる", "to put in order / prepare", WordClass::Ichidan),
    lex(JlptLevel::N2, "見直す", "みなおす", "to review / reconsider", WordClass::Godan),
    lex(JlptLevel::N2, "実施する", "じっしする", "to implement / conduct", WordClass::Suru),
    lex(JlptLevel::N2, "維持する", "いじする", "to maintain", WordClass::Suru),
    lex(JlptLevel::N2, "誇らしい", "ほこらしい", "proud", WordClass::IAdj),
    lex(JlptLevel::N2, "円滑", "えんかつ", "smooth / harmonious", WordClass::NaAdj),
    lex(JlptLevel::N1, "仰ぐ", "あおぐ", "to look up to / seek", WordClass::Godan),
    lex(JlptLevel::N1, "紡ぐ", "つむぐ", "to spin (yarn / words)", WordClass::Godan),
    lex(JlptLevel::N1, "慈しむ", "いつくしむ", "to cherish / care for", WordClass::Godan),
    lex(JlptLevel::N1, "阻む", "はばむ", "to block / thwart", WordClass::Godan),
    lex(JlptLevel::N1, "見極める", "みきわめる", "to ascertain / judge clearly", WordClass::Ichidan),
    lex(JlptLevel::N1, "踏み切る", "ふみきる", "to take the plunge", WordClass::Godan),
    lex(JlptLevel::N1, "払拭する", "ふっしょくする", "to wipe away / dispel", WordClass::Suru),
    lex(JlptLevel::N1, "堅牢", "けんろう", "sturdy / robust", WordClass::NaAdj),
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
            ConjugationForm::NegativePast => {
                return Some(ConjugationResult {
                    kanji: "なかった".into(),
                    kana: "なかった".into(),
                    alt_kana: None,
                    rule_note: "Irregular negative past: ある becomes なかった.".into(),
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
            ConjugationForm::PoliteNegativePast => {
                return Some(ConjugationResult {
                    kanji: "ありませんでした".into(),
                    kana: "ありませんでした".into(),
                    alt_kana: None,
                    rule_note: "Polite negative past of ある is ありませんでした.".into(),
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
            ConjugationForm::Desiderative
            | ConjugationForm::TeNegative
            | ConjugationForm::Passive
            | ConjugationForm::Causative
            | ConjugationForm::CausativePassive => {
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
        ConjugationForm::PolitePast => (
            format!("{}ました", row.i),
            None,
            format!("Godan {end_r} → {} + ました.", row.i),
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
        ConjugationForm::NegativePast => (
            format!("{}なかった", row.a),
            None,
            if end_r == 'う' {
                "Godan う shifts to わ before なかった.".into()
            } else {
                format!("Godan {end_r} → {} + なかった.", row.a)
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
        ConjugationForm::PoliteNegativePast => (
            format!("{}ませんでした", row.i),
            None,
            format!("Godan {end_r} → {} + ませんでした.", row.i),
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
        ConjugationForm::Desiderative => (
            format!("{}たい", row.i),
            None,
            format!("Godan desiderative: {end_r} → {} + たい.", row.i),
        ),
        ConjugationForm::TeNegative => (
            format!("{}ないで", row.a),
            None,
            if end_r == 'う' {
                "Godan う shifts to わ before ないで.".into()
            } else {
                format!("Godan negative te-form: {end_r} → {} + ないで.", row.a)
            },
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
        ConjugationForm::PolitePast => ("ました", "Ichidan: drop る, add ました."),
        ConjugationForm::Negative => ("ない", "Ichidan: drop る, add ない."),
        ConjugationForm::NegativePast => ("なかった", "Ichidan: drop る, add なかった."),
        ConjugationForm::Past => ("た", "Ichidan: drop る, add た."),
        ConjugationForm::TeForm => ("て", "Ichidan: drop る, add て."),
        ConjugationForm::PoliteNegative => ("ません", "Ichidan: drop る, add ません."),
        ConjugationForm::PoliteNegativePast => ("ませんでした", "Ichidan: drop る, add ませんでした."),
        ConjugationForm::Potential => ("られる", "Ichidan standard potential: drop る, add られる."),
        ConjugationForm::Volitional => ("よう", "Ichidan volitional: drop る, add よう."),
        ConjugationForm::ConditionalBa => ("れば", "Ichidan conditional: drop る, add れば."),
        ConjugationForm::ConditionalTara => ("たら", "Ichidan past conditional: drop る, add たら."),
        ConjugationForm::Imperative => ("ろ", "Ichidan imperative: drop る, add ろ."),
        ConjugationForm::Desiderative => ("たい", "Ichidan desiderative: drop る, add たい."),
        ConjugationForm::TeNegative => ("ないで", "Ichidan negative te-form: drop る, add ないで."),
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
        ConjugationForm::PolitePast => ("しました", None, "Irregular: する → しました."),
        ConjugationForm::Negative => ("しない", None, "Irregular: する → しない."),
        ConjugationForm::NegativePast => ("しなかった", None, "Irregular: する → しなかった."),
        ConjugationForm::Past => ("した", None, "Irregular: する → した."),
        ConjugationForm::TeForm => ("して", None, "Irregular: する → して."),
        ConjugationForm::PoliteNegative => ("しません", None, "Irregular: する → しません."),
        ConjugationForm::PoliteNegativePast => ("しませんでした", None, "Irregular: する → しませんでした."),
        ConjugationForm::Potential => ("できる", None, "Irregular: potential of する is できる."),
        ConjugationForm::Volitional => ("しよう", None, "Irregular: する → しよう."),
        ConjugationForm::ConditionalBa => ("すれば", None, "Irregular: する → すれば."),
        ConjugationForm::ConditionalTara => ("したら", None, "Irregular: する → したら."),
        ConjugationForm::Imperative => ("しろ", Some("せよ"), "Irregular: する → しろ (literary: せよ)."),
        ConjugationForm::Desiderative => ("したい", None, "Irregular: する → したい."),
        ConjugationForm::TeNegative => ("しないで", None, "Irregular: する → しないで."),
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
        ConjugationForm::PolitePast => ("来ました", "きました", "Irregular: 来る → き-ました."),
        ConjugationForm::Negative => ("来ない", "こない", "Irregular: 来る → こ-ない."),
        ConjugationForm::NegativePast => ("来なかった", "こなかった", "Irregular: 来る → こ-なかった."),
        ConjugationForm::Past => ("来た", "きた", "Irregular: 来る → き-た."),
        ConjugationForm::TeForm => ("来て", "きて", "Irregular: 来る → き-て."),
        ConjugationForm::PoliteNegative => ("来ません", "きません", "Irregular: 来る → き-ません."),
        ConjugationForm::PoliteNegativePast => ("来ませんでした", "きませんでした", "Irregular: 来る → き-ませんでした."),
        ConjugationForm::Potential => ("来られる", "こられる", "Irregular: 来る → こ-られる."),
        ConjugationForm::Volitional => ("来よう", "こよう", "Irregular: 来る → こ-よう."),
        ConjugationForm::ConditionalBa => ("来れば", "くれば", "Irregular: 来る → く-れば."),
        ConjugationForm::ConditionalTara => ("来たら", "きたら", "Irregular: 来る → き-たら."),
        ConjugationForm::Imperative => ("来い", "こい", "Irregular: 来る → こい."),
        ConjugationForm::Desiderative => ("来たい", "きたい", "Irregular: 来る → き-たい."),
        ConjugationForm::TeNegative => ("来ないで", "こないで", "Irregular: 来る → こ-ないで."),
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
            ConjugationForm::PolitePast => ("よかったです", "よかったです", None, "Irregular: いい inflects on stem よ- → よかったです."),
            ConjugationForm::Negative => ("よくない", "よくない", None, "Irregular: いい inflects on stem よ- → よくない."),
            ConjugationForm::NegativePast => ("よくなかった", "よくなかった", None, "Irregular: いい inflects on stem よ- → よくなかった."),
            ConjugationForm::Past => ("よかった", "よかった", None, "Irregular: いい inflects on stem よ- → よかった."),
            ConjugationForm::TeForm => ("よくて", "よくて", None, "Irregular: いい inflects on stem よ- → よくて."),
            ConjugationForm::PoliteNegative => ("よくないです", "よくないです", Some("よくありません"), "Irregular stem よ- + くないです / くありません."),
            ConjugationForm::PoliteNegativePast => ("よくなかったです", "よくなかったです", Some("よくありませんでした"), "Irregular stem よ- + くなかったです / くありませんでした."),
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
        ConjugationForm::PolitePast => ("かったです", None, "い-adjective polite past: replace い with かったです."),
        ConjugationForm::Negative => ("くない", None, "い-adjective negative: replace い with くない."),
        ConjugationForm::NegativePast => ("くなかった", None, "い-adjective negative past: replace い with くなかった."),
        ConjugationForm::Past => ("かった", None, "い-adjective past: replace い with かった."),
        ConjugationForm::TeForm => ("くて", None, "い-adjective te-form: replace い with くて."),
        ConjugationForm::PoliteNegative => (
            "くないです",
            Some("くありません"),
            "い-adjective polite negative: くないです or くありません.",
        ),
        ConjugationForm::PoliteNegativePast => (
            "くなかったです",
            Some("くありませんでした"),
            "い-adjective polite negative past: くなかったです or くありませんでした.",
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
        ConjugationForm::PolitePast => ("でした", None, "な-adjective polite past: stem + でした."),
        ConjugationForm::Negative => ("じゃない", Some("ではない"), "な-adjective negative: じゃない (formal: ではない)."),
        ConjugationForm::NegativePast => ("じゃなかった", Some("ではなかった"), "な-adjective negative past: じゃなかった (formal: ではなかった)."),
        ConjugationForm::Past => ("だった", None, "な-adjective past: stem + だった."),
        ConjugationForm::TeForm => ("で", None, "な-adjective te-form: stem + で."),
        ConjugationForm::PoliteNegative => (
            "じゃありません",
            Some("ではありません"),
            "な-adjective polite negative: じゃありません / ではありません.",
        ),
        ConjugationForm::PoliteNegativePast => (
            "じゃありませんでした",
            Some("ではありませんでした"),
            "な-adjective polite negative past: じゃありませんでした / ではありませんでした.",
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

/// Deterministically builds an offline conjugation drill scoped strictly up to `max_level`,
/// repeating forms with recorded weakness `1 + w.min(4)` times before shuffling and deduplicating
/// `(dict_kanji, form)` so weak forms surface more frequently without duplicate cards in one set.
pub fn build_conjugation_drill_adaptive(
    max_level: JlptLevel,
    seed: u64,
    count: usize,
    weakness: &BTreeMap<String, u32>,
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
                let weight = 1 + weakness.get(form.code()).copied().unwrap_or(0).min(4) as usize;
                for _ in 0..weight {
                    pool.push((lexeme, form, res.clone()));
                }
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

    let mut seen: HashSet<(&'static str, ConjugationForm)> = HashSet::new();
    let mut out = Vec::with_capacity(count);
    for (lexeme, form, res) in pool {
        if out.len() >= count {
            break;
        }
        if !seen.insert((lexeme.dict_kanji, form)) {
            continue;
        }
        out.push(ConjugationPrompt {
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
        });
    }
    out
}

/// Deterministically builds an offline conjugation drill scoped strictly up to `max_level`.
/// Uses splitmix64 so it works identically on WASM, Android, iOS, and desktop with no OS entropy.
pub fn build_conjugation_drill(
    max_level: JlptLevel,
    seed: u64,
    count: usize,
) -> Vec<ConjugationPrompt> {
    build_conjugation_drill_adaptive(max_level, seed, count, &BTreeMap::new())
}

// ---------------------------------------------------------------------------
// Transitive / Intransitive verb pair drills (自動詞・他動詞)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TransitivityPair {
    pub level: JlptLevel,
    pub intransitive_kanji: &'static str,
    pub intransitive_kana: &'static str,
    pub intransitive_meaning: &'static str,
    pub transitive_kanji: &'static str,
    pub transitive_kana: &'static str,
    pub transitive_meaning: &'static str,
    pub cloze_jp: &'static str,
    pub cloze_en: &'static str,
    pub answer_is_transitive: bool,
    pub note: &'static str,
    pub alt_cloze: Option<(&'static str, &'static str, bool, &'static str)>,
}

impl TransitivityPair {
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

#[allow(clippy::too_many_arguments)]
const fn tpair(
    level: JlptLevel,
    intransitive_kanji: &'static str,
    intransitive_kana: &'static str,
    intransitive_meaning: &'static str,
    transitive_kanji: &'static str,
    transitive_kana: &'static str,
    transitive_meaning: &'static str,
    cloze_jp: &'static str,
    cloze_en: &'static str,
    answer_is_transitive: bool,
    note: &'static str,
) -> TransitivityPair {
    TransitivityPair {
        level,
        intransitive_kanji,
        intransitive_kana,
        intransitive_meaning,
        transitive_kanji,
        transitive_kana,
        transitive_meaning,
        cloze_jp,
        cloze_en,
        answer_is_transitive,
        note,
        alt_cloze: None,
    }
}

#[allow(clippy::too_many_arguments)]
const fn tpair_alt(
    level: JlptLevel,
    intransitive_kanji: &'static str,
    intransitive_kana: &'static str,
    intransitive_meaning: &'static str,
    transitive_kanji: &'static str,
    transitive_kana: &'static str,
    transitive_meaning: &'static str,
    cloze_jp: &'static str,
    cloze_en: &'static str,
    answer_is_transitive: bool,
    note: &'static str,
    alt_jp: &'static str,
    alt_en: &'static str,
    alt_trans: bool,
    alt_note: &'static str,
) -> TransitivityPair {
    TransitivityPair {
        level,
        intransitive_kanji,
        intransitive_kana,
        intransitive_meaning,
        transitive_kanji,
        transitive_kana,
        transitive_meaning,
        cloze_jp,
        cloze_en,
        answer_is_transitive,
        note,
        alt_cloze: Some((alt_jp, alt_en, alt_trans, alt_note)),
    }
}

/// 76 authentic JLPT N5-N1 intransitive/transitive (`自動詞・他動詞`) verb pairs
/// (with opposite-polarity alternate cloze sentences on key pairs).
pub const TRANSITIVITY_PAIRS: &[TransitivityPair] = &[
    // N5 (10)
    tpair_alt(JlptLevel::N5, "開く", "あく", "to open (by itself)", "開ける", "あける", "to open (something)", "毎朝八時に店を＿＿。", "Every morning, we open the shop at eight.", true, "Particle を marks the direct object → transitive 開ける.", "八時になると自動ドアが＿＿。", "At eight, the automatic door opens.", false, "Particle が marks the door opening on its own → intransitive 開く."),
    tpair_alt(JlptLevel::N5, "閉まる", "しまる", "to close (by itself)", "閉める", "しめる", "to close (something)", "夜になると図書館が＿＿。", "When night comes, the library closes.", false, "Particle が marks the subject changing on its own → intransitive 閉まる.", "寒いので窓を＿＿。", "Because it is cold, I close the window.", true, "Particle を marks the window closed → transitive 閉める."),
    tpair_alt(JlptLevel::N5, "入る", "はいる", "to go in", "入れる", "いれる", "to put in", "かばんに本を＿＿。", "I put a book into my bag.", true, "Particle を marks the item moved → transitive 入れる.", "暑い日、子どもがプールに＿＿。", "On hot days, children go into the pool.", false, "No direct object; subject enters → intransitive 入る."),
    tpair_alt(JlptLevel::N5, "出る", "でる", "to come out / appear", "出す", "だす", "to take out / submit", "春になると花がたくさん＿＿。", "When spring comes, many flowers come out.", false, "Particle が marks what appears by itself → intransitive 出る.", "金曜日までに宿題を＿＿。", "I submit the homework by Friday.", true, "Particle を marks the item submitted → transitive 出す."),
    tpair_alt(JlptLevel::N5, "始まる", "はじまる", "to begin", "始める", "はじめる", "to start (something)", "九時に会議が＿＿。", "The meeting begins at nine.", false, "Particle が marks the event starting → intransitive 始まる.", "そろそろ勉強を＿＿。", "I will start studying soon.", true, "Particle を marks the activity started → transitive 始める."),
    tpair_alt(JlptLevel::N5, "終わる", "おわる", "to end", "終える", "おえる", "to finish (something)", "今日中に仕事を＿＿。", "I will finish the work by the end of today.", true, "Particle を marks the task completed → transitive 終える.", "五時に今日の授業が＿＿。", "Today's class ends at five.", false, "Particle が marks the class ending → intransitive 終わる."),
    tpair_alt(JlptLevel::N5, "消える", "きえる", "to go out / disappear", "消す", "けす", "to turn off / erase", "寝る前に電気を＿＿。", "I turn off the light before going to bed.", true, "Particle を marks the light turned off → transitive 消す.", "停電で部屋の明かりが＿＿。", "Because of a blackout, the room lights go out.", false, "Particle が marks the light going out → intransitive 消える."),
    tpair_alt(JlptLevel::N5, "点く", "つく", "to turn on (by itself)", "点ける", "つける", "to turn on (something)", "ボタンを押すと電気が＿＿。", "When you press the button, the light comes on.", false, "Particle が marks the light coming on → intransitive 点く.", "暗くなったのでランプを＿＿。", "Since it got dark, I turn on the lamp.", true, "Particle を marks the lamp turned on → transitive 点ける."),
    tpair_alt(JlptLevel::N5, "並ぶ", "ならぶ", "to line up", "並べる", "ならべる", "to arrange / line up", "机の上に皿を＿＿。", "I arrange the plates on the table.", true, "Particle を marks the items arranged → transitive 並べる.", "店の前に長い列が＿＿。", "A long line forms in front of the shop.", false, "Particle が marks what lines up → intransitive 並ぶ."),
    tpair_alt(JlptLevel::N5, "帰る", "かえる", "to return home", "返す", "かえす", "to return (something)", "図書館に借りた本を＿＿。", "I return the borrowed book to the library.", true, "Particle を marks the object given back → transitive 返す.", "夕方、みんな家に＿＿。", "In the evening, everyone goes back home.", false, "No direct object; people return home → intransitive 帰る."),
    // N4 (14)
    tpair(JlptLevel::N4, "止まる", "とまる", "to come to a stop", "止める", "とめる", "to stop (something)", "赤い信号で車が＿＿。", "Cars stop at the red light.", false, "Particle が marks the vehicle stopping → intransitive 止まる."),
    tpair(JlptLevel::N4, "決まる", "きまる", "to be decided", "決める", "きめる", "to decide (something)", "次の旅行の日程を＿＿。", "We will decide the schedule for the next trip.", true, "Particle を marks the decision made → transitive 決める."),
    tpair(JlptLevel::N4, "集まる", "あつまる", "to gather", "集める", "あつめる", "to collect / gather", "広場に多くの人が＿＿。", "Many people gather in the plaza.", false, "Particle が marks the people gathering → intransitive 集まる."),
    tpair(JlptLevel::N4, "見つかる", "みつかる", "to be found", "見つける", "みつける", "to find", "きっと鍵が＿＿。", "I am sure the key will turn up.", false, "Particle が marks what turns up → intransitive 見つかる."),
    tpair(JlptLevel::N4, "変わる", "かわる", "to change", "変える", "かえる", "to change (something)", "季節が秋に＿＿。", "The season changes to autumn.", false, "Particle が marks what shifts naturally → intransitive 変わる."),
    tpair(JlptLevel::N4, "折れる", "おれる", "to snap / break", "折る", "おる", "to break / fold", "強い風で枝が＿＿。", "Branches snap in the strong wind.", false, "Particle が marks the branch breaking → intransitive 折れる."),
    tpair(JlptLevel::N4, "割れる", "われる", "to crack / shatter", "割る", "わる", "to crack / break", "うっかり卵を床に＿＿。", "I accidentally break an egg on the floor.", true, "Particle を marks the egg broken → transitive 割る."),
    tpair(JlptLevel::N4, "壊れる", "こわれる", "to break down", "壊す", "こわす", "to break (something)", "乱暴に扱うと時計が＿＿。", "If you handle it roughly, the watch will break.", false, "Particle が marks the object breaking down → intransitive 壊れる."),
    tpair(JlptLevel::N4, "落ちる", "おちる", "to fall", "落とす", "おとす", "to drop (something)", "ポケットから財布を＿＿。", "I drop my wallet from my pocket.", true, "Particle を marks the item dropped → transitive 落とす."),
    tpair(JlptLevel::N4, "直る", "なおる", "to get fixed / heal", "直す", "なおす", "to fix / correct", "壊れた自転車を自分で＿＿。", "I fix the broken bicycle myself.", true, "Particle を marks the bicycle repaired → transitive 直す."),
    tpair(JlptLevel::N4, "増える", "ふえる", "to increase", "増やす", "ふやす", "to increase (something)", "来月から生産量を＿＿。", "We will increase production starting next month.", true, "Particle を marks the amount raised → transitive 増やす."),
    tpair(JlptLevel::N4, "減る", "へる", "to decrease", "減らす", "へらす", "to reduce", "人口が少しずつ＿＿。", "The population gradually decreases.", false, "Particle が marks what declines → intransitive 減る."),
    tpair(JlptLevel::N4, "上がる", "あがる", "to rise", "上げる", "あげる", "to raise", "気温が徐々に＿＿。", "The temperature gradually rises.", false, "Particle が marks what rises → intransitive 上がる."),
    tpair(JlptLevel::N4, "下がる", "さがる", "to go down", "下げる", "さげる", "to lower", "冷房の温度を少し＿＿。", "I lower the air-conditioner temperature a little.", true, "Particle を marks the setting lowered → transitive 下げる."),
    // N3 (7)
    tpair(JlptLevel::N3, "届く", "とどく", "to arrive / reach", "届ける", "とどける", "to deliver", "明日、荷物が家に＿＿。", "The package arrives at home tomorrow.", false, "Particle が marks the package arriving → intransitive 届く."),
    tpair(JlptLevel::N3, "残る", "のこる", "to remain", "残す", "のこす", "to leave behind", "大切な記録をノートに＿＿。", "I keep important records in a notebook.", true, "Particle を marks what is kept/left → transitive 残す."),
    tpair(JlptLevel::N3, "育つ", "そだつ", "to grow up", "育てる", "そだてる", "to raise / grow", "ベランダで野菜を＿＿。", "I grow vegetables on the balcony.", true, "Particle を marks what is cultivated → transitive 育てる."),
    tpair(JlptLevel::N3, "伝わる", "つたわる", "to be conveyed / spread", "伝える", "つたえる", "to convey / tell", "正しい情報がすぐに＿＿。", "Accurate information spreads quickly.", false, "Particle が marks what spreads → intransitive 伝わる."),
    tpair(JlptLevel::N3, "広がる", "ひろがる", "to spread / widen", "広げる", "ひろげる", "to spread out / expand", "机の上に地図を＿＿。", "I spread the map out on the desk.", true, "Particle を marks the map opened out → transitive 広げる."),
    tpair(JlptLevel::N3, "助かる", "たすかる", "to be saved / helped", "助ける", "たすける", "to save / help", "困っている友達を＿＿。", "I help a friend in trouble.", true, "Particle を marks the person helped → transitive 助ける."),
    tpair(JlptLevel::N3, "続く", "つづく", "to continue (on its own)", "続ける", "つづける", "to continue (something)", "来年も同じ研究を＿＿。", "I will continue the same research next year.", true, "Particle を marks the ongoing action → transitive 続ける."),
    // N2 (11)
    tpair_alt(JlptLevel::N2, "改まる", "あらたまる", "to be revised / improved", "改める", "あらためる", "to revise / reform", "古い規則がようやく＿＿。", "The old rule is finally revised.", false, "Particle が marks what undergoes revision → intransitive 改まる.", "現状に合わせて方針を＿＿。", "We revise the policy to match current conditions.", true, "Particle を marks the policy revised → transitive 改める."),
    tpair_alt(JlptLevel::N2, "外れる", "はずれる", "to come off / miss", "外す", "はずす", "to remove / detach", "部屋に入ってから眼鏡を＿＿。", "I take off my glasses after entering the room.", true, "Particle を marks what is removed → transitive 外す.", "強い衝撃でカバーが＿＿。", "The cover comes off from a strong impact.", false, "Particle が marks what detaches → intransitive 外れる."),
    tpair(JlptLevel::N2, "離れる", "はなれる", "to separate / move away", "離す", "はなす", "to release / separate", "手を＿＿と風船が飛んでいく。", "If you let go of your hand, the balloon flies away.", true, "Particle を marks the hand released → transitive 離す."),
    tpair(JlptLevel::N2, "曲がる", "まがる", "to bend / turn", "曲げる", "まげる", "to bend (something)", "次の角で道が右に＿＿。", "The road curves right at the next corner.", false, "Particle が marks the road curving → intransitive 曲がる."),
    tpair(JlptLevel::N2, "混ざる", "まざる", "to get mixed", "混ぜる", "まぜる", "to mix / stir", "小麦粉に水を少しずつ＿＿。", "Gradually mix water into the flour.", true, "Particle を marks the water mixed in → transitive 混ぜる."),
    tpair(JlptLevel::N2, "沈む", "しずむ", "to sink / set", "沈める", "しずめる", "to sink / calm", "夕方になると太陽が海に＿＿。", "In the evening, the sun sinks into the sea.", false, "Particle が marks the sun setting → intransitive 沈む."),
    tpair(JlptLevel::N2, "浮かぶ", "うかぶ", "to float / come to mind", "浮かべる", "うかべる", "to float / show on face", "良い考えが急に頭に＿＿。", "A good idea suddenly comes to mind.", false, "Particle が marks the idea surfacing → intransitive 浮かぶ."),
    tpair_alt(JlptLevel::N2, "整う", "ととのう", "to be ready / in order", "整える", "ととのえる", "to prepare / put in order", "出発前に必要な書類を＿＿。", "I prepare the necessary documents before leaving.", true, "Particle を marks documents arranged → transitive 整える.", "ついに研究の条件が＿＿。", "The conditions for the study are finally in place.", false, "Particle が marks conditions falling into place → intransitive 整う."),
    tpair(JlptLevel::N2, "傾く", "かたむく", "to tilt / lean", "傾ける", "かたむける", "to tilt / incline", "地震の後で古い塀が少し＿＿。", "After the earthquake, the old wall leans slightly.", false, "Particle が marks the wall tilting → intransitive 傾く."),
    tpair(JlptLevel::N2, "重なる", "かさなる", "to pile up / overlap", "重ねる", "かさねる", "to stack / accumulate", "机の隅に資料を丁寧に＿＿。", "I neatly stack the handouts at the corner of the desk.", true, "Particle を marks items stacked → transitive 重ねる."),
    tpair_alt(JlptLevel::N2, "深まる", "ふかまる", "to deepen (on its own)", "深める", "ふかめる", "to deepen (something)", "議論を通して互いの理解が＿＿。", "Mutual understanding deepens through discussion.", false, "Particle が marks understanding growing deeper → intransitive 深まる.", "現地調査で知識をさらに＿＿。", "We deepen our knowledge further through fieldwork.", true, "Particle を marks knowledge deepened → transitive 深める."),
    // N3 Extra (8)
    tpair_alt(JlptLevel::N3, "燃える", "もえる", "to burn", "燃やす", "もやす", "to burn (something)", "古い書類を庭で＿＿。", "I burn old papers in the yard.", true, "Particle を marks the papers burned → transitive 燃やす.", "乾いた枝がよく＿＿。", "Dry branches burn well.", false, "Particle が marks the wood burning → intransitive 燃える."),
    tpair(JlptLevel::N3, "沸く", "わく", "to boil", "沸かす", "わかす", "to boil (water)", "朝、急いで湯を＿＿。", "In the morning, I quickly boil water.", true, "Particle を marks water boiled → transitive 沸かす."),
    tpair(JlptLevel::N3, "冷える", "ひえる", "to grow cold", "冷やす", "ひやす", "to chill", "冷蔵庫でスイカを＿＿。", "I chill watermelon in the refrigerator.", true, "Particle を marks watermelon chilled → transitive 冷やす."),
    tpair(JlptLevel::N3, "温まる", "あたたまる", "to warm up", "温める", "あたためる", "to warm (something)", "スープを飲んで体が＿＿。", "Drinking soup warms the body up.", false, "Particle が marks the body warming → intransitive 温まる."),
    tpair(JlptLevel::N3, "乾く", "かわく", "to dry", "乾かす", "かわかす", "to dry (something)", "晴れた日は洗濯物がすぐ＿＿。", "On sunny days, laundry dries quickly.", false, "Particle が marks laundry drying → intransitive 乾く."),
    tpair(JlptLevel::N3, "濡れる", "ぬれる", "to get wet", "濡らす", "ぬらす", "to wet / soak", "傘を持たずに歩いて袖が＿＿。", "Walking without an umbrella makes my sleeves get wet.", false, "Particle が marks the sleeves getting wet → intransitive 濡れる."),
    tpair(JlptLevel::N3, "汚れる", "よごれる", "to get dirty", "汚す", "よごす", "to dirty / stain", "白いシャツをインクで＿＿。", "I stain a white shirt with ink.", true, "Particle を marks the shirt stained → transitive 汚す."),
    tpair(JlptLevel::N3, "倒れる", "たおれる", "to fall / collapse", "倒す", "たおす", "to knock down / defeat", "台風で大きな木が＿＿。", "A large tree falls in the typhoon.", false, "Particle が marks the tree falling → intransitive 倒れる."),
    // N1 (8)
    tpair(JlptLevel::N1, "薄まる", "うすまる", "to become diluted", "薄める", "うすめる", "to dilute / thin", "濃い塗料を水で少し＿＿。", "I thin the thick paint slightly with water.", true, "Particle を marks the paint diluted → transitive 薄める."),
    tpair(JlptLevel::N1, "静まる", "しずまる", "to quiet down", "静める", "しずめる", "to calm / quiet", "開始の合図で会場のざわめきが＿＿。", "At the starting cue, the murmur in the hall settles down.", false, "Particle が marks the noise quieting → intransitive 静まる."),
    tpair_alt(JlptLevel::N1, "高まる", "たかまる", "to rise / heighten", "高める", "たかめる", "to heighten / enhance", "継続的な訓練が判断力を＿＿。", "Steady training sharpens judgment.", true, "Particle を marks judgment improved → transitive 高める.", "防災への関心が年々＿＿。", "Interest in disaster readiness rises every year.", false, "Particle が marks interest rising → intransitive 高まる."),
    tpair(JlptLevel::N1, "弱まる", "よわまる", "to weaken", "弱める", "よわめる", "to weaken (something)", "明け方には激しい風がようやく＿＿。", "By dawn, the fierce wind finally eases.", false, "Particle が marks the wind weakening → intransitive 弱まる."),
    tpair(JlptLevel::N1, "強まる", "つよまる", "to grow stronger", "強める", "つよめる", "to strengthen", "国際協力の枠組みをさらに＿＿。", "We further strengthen the framework for international cooperation.", true, "Particle を marks the framework strengthened → transitive 強める."),
    tpair(JlptLevel::N1, "縮まる", "ちぢまる", "to shrink / narrow", "縮める", "ちぢめる", "to shorten / narrow", "二国間の距離が一段と＿＿。", "The distance between the two nations narrows even further.", false, "Particle が marks the distance shrinking → intransitive 縮まる."),
    tpair(JlptLevel::N1, "固まる", "かたまる", "to harden / solidify", "固める", "かためる", "to solidify / reinforce", "冷めると溶かしたろうが＿＿。", "When cooled, the melted wax hardens.", false, "Particle が marks the wax hardening → intransitive 固まる."),
    tpair(JlptLevel::N1, "崩れる", "くずれる", "to collapse / deteriorate", "崩す", "くずす", "to break / ruin", "無理な予定で体調を＿＿。", "An unreasonable schedule ruins one's health.", true, "Particle を marks health harmed → transitive 崩す."),
    // --- Wave 6 expansion (+18 unique N4-N1 pairs -> 76 total) ---
    tpair_alt(JlptLevel::N4, "建つ", "たつ", "to be built", "建てる", "たてる", "to build", "駅の前に新しい図書館が＿＿。", "A new library is built in front of the station.", false, "Particle が marks the library standing/built → intransitive 建つ.", "ここに小さな工房を＿＿。", "We build a small workshop here.", true, "Particle を marks the structure built → transitive 建てる."),
    tpair(JlptLevel::N4, "動く", "うごく", "to move (by itself)", "動かす", "うごかす", "to move (something)", "スイッチを入れると機械が＿＿。", "Flipping the switch makes the machine move.", false, "Particle が marks the machine moving → intransitive 動く."),
    tpair(JlptLevel::N4, "鳴る", "なる", "to ring / sound", "鳴らす", "ならす", "to ring (something)", "七時になると目覚ましが＿＿。", "At seven, the alarm goes off.", false, "Particle が marks the alarm sounding → intransitive 鳴る."),
    tpair(JlptLevel::N4, "起きる", "おきる", "to wake up / get up", "起こす", "おこす", "to wake someone up", "毎朝六時に子どもを＿＿。", "I wake the child up at six every morning.", true, "Particle を marks the person woken → transitive 起こす."),
    tpair_alt(JlptLevel::N3, "溶ける", "とける", "to melt / dissolve", "溶かす", "とかす", "to melt / dissolve (something)", "鍋でバターをゆっくり＿＿。", "I slowly melt butter in the pan.", true, "Particle を marks the butter melted → transitive 溶かす.", "春の日差しで雪が＿＿。", "Snow melts in the spring sunlight.", false, "Particle が marks snow melting → intransitive 溶ける."),
    tpair(JlptLevel::N3, "抜ける", "ぬける", "to come out / fall out", "抜く", "ぬく", "to pull out / remove", "使い終わったらコンセントを＿＿。", "I pull out the plug when finished.", true, "Particle を marks the plug unplugged → transitive 抜く."),
    tpair(JlptLevel::N3, "通る", "とおる", "to pass through", "通す", "とおす", "to pass (something) through", "針の穴に細い糸を＿＿。", "I pass a thin thread through the eye of the needle.", true, "Particle を marks the thread passed through → transitive 通す."),
    tpair(JlptLevel::N3, "向く", "むく", "to face / suit", "向ける", "むける", "to turn / direct toward", "全員の視線を黒板に＿＿。", "They direct everyone's gaze toward the board.", true, "Particle を marks attention directed → transitive 向ける."),
    tpair(JlptLevel::N3, "逃げる", "にげる", "to flee / escape", "逃がす", "にがす", "to let escape / miss", "せっかくの機会を＿＿。", "I let a rare opportunity slip away.", true, "Particle を marks the chance missed → transitive 逃がす."),
    tpair(JlptLevel::N2, "飛ぶ", "とぶ", "to fly", "飛ばす", "とばす", "to send flying / skip", "風が帽子を遠くまで＿＿。", "The wind blows the hat far away.", true, "Particle を marks the hat sent flying → transitive 飛ばす."),
    tpair_alt(JlptLevel::N2, "焦げる", "こげる", "to burn / scorch", "焦がす", "こがす", "to scorch / char", "火が強すぎて魚が＿＿。", "The flame is too high and the fish burns.", false, "Particle が marks the fish scorching → intransitive 焦げる.", "うっかりトーストを＿＿。", "I carelessly burn the toast.", true, "Particle を marks the toast scorched → transitive 焦がす."),
    tpair(JlptLevel::N2, "冷める", "さめる", "to cool down (interest/food)", "冷ます", "さます", "to let cool down", "熱いスープを少し＿＿。", "I let the hot soup cool slightly.", true, "Particle を marks soup cooled → transitive 冷ます."),
    tpair(JlptLevel::N2, "戻る", "もどる", "to return / go back", "戻す", "もどす", "to put back / return", "読んだ本を棚に＿＿。", "I put the book I read back on the shelf.", true, "Particle を marks the book returned → transitive 戻す."),
    tpair(JlptLevel::N2, "詰まる", "つまる", "to get clogged / packed", "詰める", "つめる", "to pack / stuff", "スーツケースに衣類を＿＿。", "I pack clothes into the suitcase.", true, "Particle を marks clothes packed → transitive 詰める."),
    tpair_alt(JlptLevel::N1, "緩む", "ゆるむ", "to loosen / slacken", "緩める", "ゆるめる", "to loosen / ease", "厳しい規制を段階的に＿＿。", "They gradually loosen strict regulations.", true, "Particle を marks rules eased → transitive 緩める.", "緊張がようやく＿＿。", "Tension finally eases.", false, "Particle が marks tension loosening → intransitive 緩む."),
    tpair(JlptLevel::N1, "潤う", "うるおう", "to grow moist / prosper", "潤す", "うるおす", "to moisten / enrich", "のどを温かいお茶で＿＿。", "I moisten my throat with warm tea.", true, "Particle を marks the throat moistened → transitive 潤す."),
    tpair(JlptLevel::N1, "鈍る", "にぶる", "to grow dull / blunt", "鈍らせる", "にぶらせる", "to dull / blunt (something)", "油断が危機感を＿＿。", "Complacency dulls one's sense of urgency.", true, "Particle を marks urgency dulled → transitive 鈍らせる."),
    tpair_alt(JlptLevel::N1, "澄む", "すむ", "to grow clear / pure", "澄ます", "すます", "to strain (ears) / clarify", "遠くの鐘の音に耳を＿＿。", "I strain my ears to catch the distant bell.", true, "Particle を marks ears focused → transitive 澄ます.", "秋になると空が高く＿＿。", "In autumn, the sky grows high and clear.", false, "Particle が marks the sky clearing → intransitive 澄む."),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TransitivityPrompt {
    pub level: JlptLevel,
    pub stage: CurriculumStage,
    pub cloze_jp: String,
    pub cloze_en: String,
    pub options: [String; 2],
    pub option_kana: [String; 2],
    pub expected_index: usize,
    pub expected_kanji: String,
    pub expected_kana: String,
    pub pair_summary: String,
    pub note: String,
}

impl TransitivityPrompt {
    pub fn matches_choice(&self, index: usize) -> bool {
        index == self.expected_index
    }
}

/// Deterministically builds an offline transitive/intransitive verb-pair drill up to `max_level`.
pub fn build_transitivity_drill(
    max_level: JlptLevel,
    seed: u64,
    count: usize,
) -> Vec<TransitivityPrompt> {
    let mut pool: Vec<TransitivityPair> = TRANSITIVITY_PAIRS
        .iter()
        .copied()
        .filter(|p| p.level <= max_level)
        .collect();
    if pool.is_empty() || count == 0 {
        return Vec::new();
    }

    let mut rng = seed.wrapping_add(0xC3C3_3C3C_5678_1234);
    for i in (1..pool.len()).rev() {
        let j = (splitmix64(&mut rng) as usize) % (i + 1);
        pool.swap(i, j);
    }

    pool.into_iter()
        .take(count)
        .map(|p| {
            let use_alt = p.alt_cloze.is_some() && (splitmix64(&mut rng) & 1) == 1;
            let (cloze_jp, cloze_en, answer_is_trans, note) = match (use_alt, p.alt_cloze) {
                (true, Some((aj, ae, at, an))) => (aj, ae, at, an),
                _ => (p.cloze_jp, p.cloze_en, p.answer_is_transitive, p.note),
            };
            let flip = (splitmix64(&mut rng) & 1) == 1;
            let (options, option_kana, expected_index) = if flip {
                (
                    [p.transitive_kanji.to_string(), p.intransitive_kanji.to_string()],
                    [p.transitive_kana.to_string(), p.intransitive_kana.to_string()],
                    usize::from(!answer_is_trans),
                )
            } else {
                (
                    [p.intransitive_kanji.to_string(), p.transitive_kanji.to_string()],
                    [p.intransitive_kana.to_string(), p.transitive_kana.to_string()],
                    usize::from(answer_is_trans),
                )
            };
            let (expected_kanji, expected_kana) = if answer_is_trans {
                (p.transitive_kanji.to_string(), p.transitive_kana.to_string())
            } else {
                (p.intransitive_kanji.to_string(), p.intransitive_kana.to_string())
            };
            TransitivityPrompt {
                level: p.level,
                stage: p.stage(),
                cloze_jp: cloze_jp.to_string(),
                cloze_en: cloze_en.to_string(),
                options,
                option_kana,
                expected_index,
                expected_kanji,
                expected_kana,
                pair_summary: format!(
                    "{} ({}) = {}  ·  {} ({}) = {}",
                    p.intransitive_kanji,
                    p.intransitive_kana,
                    p.intransitive_meaning,
                    p.transitive_kanji,
                    p.transitive_kana,
                    p.transitive_meaning
                ),
                note: note.to_string(),
            }
        })
        .collect()
}

// ---------------------------------------------------------------------------
// Keigo honorific / humble drills (尊敬語・謙譲語)
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum KeigoRegister {
    Honorific,
    Humble,
    Teichou,
    Bikago,
}

impl KeigoRegister {
    pub fn label(self) -> &'static str {
        match self {
            KeigoRegister::Honorific => "Honorific (尊敬語)",
            KeigoRegister::Humble => "Humble (謙譲語)",
            KeigoRegister::Teichou => "Courteous (丁重語)",
            KeigoRegister::Bikago => "Beautified (美化語)",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeigoEntry {
    pub level: JlptLevel,
    pub register: KeigoRegister,
    pub base_kanji: &'static str,
    pub base_kana: &'static str,
    pub meaning: &'static str,
    pub plain_kanji: &'static str,
    pub plain_kana: &'static str,
    pub polite_kanji: &'static str,
    pub polite_kana: &'static str,
    pub alt_forms: &'static [&'static str],
    pub note: &'static str,
}

impl KeigoEntry {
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

#[allow(clippy::too_many_arguments)]
const fn keigo(
    level: JlptLevel,
    register: KeigoRegister,
    base_kanji: &'static str,
    base_kana: &'static str,
    meaning: &'static str,
    plain_kanji: &'static str,
    plain_kana: &'static str,
    polite_kanji: &'static str,
    polite_kana: &'static str,
    alt_forms: &'static [&'static str],
    note: &'static str,
) -> KeigoEntry {
    KeigoEntry {
        level,
        register,
        base_kanji,
        base_kana,
        meaning,
        plain_kanji,
        plain_kana,
        polite_kanji,
        polite_kana,
        alt_forms,
        note,
    }
}

/// 63 honorific, humble, courteous (`丁重語`), and beautified (`美化語`) entries across N5-N1.
pub const KEIGO_BANK: &[KeigoEntry] = &[
    keigo(JlptLevel::N4, KeigoRegister::Honorific, "行く", "いく", "to go", "いらっしゃる", "いらっしゃる", "いらっしゃいます", "いらっしゃいます", &["おいでになる", "おいでになります"], "Irregular honorific shared by 行く, 来る, and いる."),
    keigo(JlptLevel::N4, KeigoRegister::Humble, "行く", "いく", "to go", "参る", "まいる", "参ります", "まいります", &["伺う", "うかがう", "伺います", "うかがいます"], "参る (go/come) or 伺う (visit someone's place)."),
    keigo(JlptLevel::N4, KeigoRegister::Honorific, "来る", "くる", "to come", "いらっしゃる", "いらっしゃる", "いらっしゃいます", "いらっしゃいます", &["おいでになる", "お越しになる", "おこしになる"], "Irregular honorific shared by 来る, 行く, and いる."),
    keigo(JlptLevel::N4, KeigoRegister::Honorific, "いる", "いる", "to be (animate)", "いらっしゃる", "いらっしゃる", "いらっしゃいます", "いらっしゃいます", &["おられる", "おられます"], "Irregular honorific for animate existence."),
    keigo(JlptLevel::N4, KeigoRegister::Humble, "いる", "いる", "to be (animate)", "おる", "おる", "おります", "おります", &[], "Humble / formal equivalent of animate いる."),
    keigo(JlptLevel::N4, KeigoRegister::Honorific, "食べる", "たべる", "to eat", "召し上がる", "めしあがる", "召し上がります", "めしあがります", &[], "Irregular honorific shared by 食べる and 飲む."),
    keigo(JlptLevel::N4, KeigoRegister::Humble, "食べる", "たべる", "to eat", "いただく", "いただく", "いただきます", "いただきます", &["頂く", "頂戴する", "ちょうだいする"], "Humble equivalent of 食べる, 飲む, and もらう."),
    keigo(JlptLevel::N4, KeigoRegister::Honorific, "飲む", "のむ", "to drink", "召し上がる", "めしあがる", "召し上がります", "めしあがります", &[], "Irregular honorific shared by 飲む and 食べる."),
    keigo(JlptLevel::N4, KeigoRegister::Honorific, "見る", "みる", "to see / look", "ご覧になる", "ごらんになる", "ご覧になります", "ごらんになります", &["ごらんになる", "ごらんになります"], "Irregular honorific for 見る."),
    keigo(JlptLevel::N4, KeigoRegister::Humble, "見る", "みる", "to see / look", "拝見する", "はいけんする", "拝見します", "はいけんします", &[], "Humble verb for looking at someone else's work or item."),
    keigo(JlptLevel::N4, KeigoRegister::Honorific, "言う", "いう", "to say", "おっしゃる", "おっしゃる", "おっしゃいます", "おっしゃいます", &[], "Irregular honorific; polite stem drops る → おっしゃいます."),
    keigo(JlptLevel::N4, KeigoRegister::Humble, "言う", "いう", "to say", "申す", "もうす", "申します", "もうします", &["申し上げる", "もうしあげる", "申し上げます", "もうしあげます"], "申す (say / be named); 申し上げる when addressing a superior."),
    keigo(JlptLevel::N4, KeigoRegister::Honorific, "する", "する", "to do", "なさる", "なさる", "なさいます", "なさいます", &[], "Irregular honorific; polite stem drops る → なさいます."),
    keigo(JlptLevel::N4, KeigoRegister::Humble, "する", "する", "to do", "いたす", "いたす", "いたします", "いたします", &["致す", "致します"], "Humble equivalent of する."),
    keigo(JlptLevel::N4, KeigoRegister::Honorific, "知る", "しる", "to know", "ご存じだ", "ごぞんじだ", "ご存じです", "ごぞんじです", &["ご存知だ", "ご存知です", "ご存じ", "ごぞんじ"], "Honorific phrase for knowing someone or something."),
    keigo(JlptLevel::N4, KeigoRegister::Humble, "知る", "しる", "to know", "存じる", "ぞんじる", "存じます", "ぞんじます", &["存じ上げる", "ぞんじあげる", "存じ上げます", "ぞんじあげます"], "存じる (know a fact); 存じ上げる (know a person)."),
    keigo(JlptLevel::N3, KeigoRegister::Humble, "聞く", "きく", "to ask / visit", "伺う", "うかがう", "伺います", "うかがいます", &["お聞きする", "おききする", "お聞きします", "おききします"], "Humble verb for asking a superior or visiting someone."),
    keigo(JlptLevel::N3, KeigoRegister::Humble, "会う", "あう", "to meet", "お目にかかる", "おめにかかる", "お目にかかります", "おめにかかります", &["お会いする", "おあいする", "お会いします", "おあいします"], "Classic humble phrase for meeting someone respected."),
    keigo(JlptLevel::N3, KeigoRegister::Honorific, "くれる", "くれる", "to give (to me)", "くださる", "くださる", "くださいます", "くださいます", &["下さる", "下さいます"], "Irregular honorific; polite stem drops る → くださいます."),
    keigo(JlptLevel::N4, KeigoRegister::Humble, "もらう", "もらう", "to receive", "いただく", "いただく", "いただきます", "いただきます", &["頂く", "頂戴する", "ちょうだいする", "頂戴します", "ちょうだいします"], "Humble equivalent of もらう (receive from a superior)."),
    keigo(JlptLevel::N3, KeigoRegister::Humble, "あげる", "あげる", "to give", "差し上げる", "さしあげる", "差し上げます", "さしあげます", &["さしあげる", "さしあげます"], "Humble verb for giving to someone respected."),
    keigo(JlptLevel::N3, KeigoRegister::Honorific, "寝る", "ねる", "to sleep", "お休みになる", "おやすみになる", "お休みになります", "おやすみになります", &[], "Polite honorific for going to sleep or resting."),
    keigo(JlptLevel::N2, KeigoRegister::Honorific, "着る", "きる", "to wear / put on", "お召しになる", "おめしになる", "お召しになります", "おめしになります", &[], "Honorific verb for wearing clothing."),
    keigo(JlptLevel::N2, KeigoRegister::Humble, "借りる", "かりる", "to borrow", "拝借する", "はいしゃくする", "拝借します", "はいしゃくします", &["お借りする", "おかりする", "お借りします", "おかりします"], "Formal humble verb for borrowing something."),
    keigo(JlptLevel::N3, KeigoRegister::Honorific, "座る", "すわる", "to sit down", "お掛けになる", "おかけになる", "お掛けになります", "おかけになります", &["おかけになる", "おかけになります"], "Honorific phrase for taking a seat."),
    // N2-N1 Business Honorific & Humble
    keigo(JlptLevel::N2, KeigoRegister::Honorific, "読む", "よむ", "to read", "お読みになる", "およみになる", "お読みになります", "およみになります", &["およみになる", "およみになります"], "Regular お + ます-stem + になる honorific."),
    keigo(JlptLevel::N2, KeigoRegister::Humble, "読む", "よむ", "to read", "拝読する", "はいどくする", "拝読します", "はいどくします", &["お読みする", "およみする", "お読みします"], "Formal humble verb for reading a superior's writing."),
    keigo(JlptLevel::N2, KeigoRegister::Honorific, "思う", "おもう", "to think", "お思いになる", "おおもいになる", "お思いになります", "おおもいになります", &["おぼしめす", "思し召す"], "Respectful verb for a superior's thoughts or wishes."),
    keigo(JlptLevel::N2, KeigoRegister::Humble, "思う", "おもう", "to think / consider", "存じる", "ぞんじる", "存じます", "ぞんじます", &["愚考する", "ぐこうする"], "Humble equivalent of 思う in formal correspondence."),
    keigo(JlptLevel::N2, KeigoRegister::Humble, "送る", "おくる", "to send", "お送りする", "おおくりする", "お送りします", "おおくりします", &["ご送付する", "送付する", "そうふする"], "Standard business humble form for sending documents or parcels."),
    keigo(JlptLevel::N2, KeigoRegister::Honorific, "教える", "おしえる", "to teach / inform", "ご教授くださる", "ごきょうじゅくださる", "ご教授くださいます", "ごきょうじゅくださいます", &["お教えになる", "おおしえになる", "ご教示くださる", "ごきょうじくださる"], "ご教授 (deep instruction) / ご教示 (brief guidance or info)."),
    keigo(JlptLevel::N2, KeigoRegister::Humble, "訪ねる", "たずねる", "to visit", "お伺いする", "おうかがいする", "お伺いします", "おうかがいします", &["参上する", "さんじょうする", "お尋ねする"], "Humble verb for visiting a client or respected person."),
    keigo(JlptLevel::N1, KeigoRegister::Humble, "頼む", "たのむ", "to ask / request", "お願い申し上げる", "おねがいもうしあげる", "お願い申し上げます", "おねがいもうしあげます", &["ご依頼する", "ごいらいする", "お願いする"], "Very formal business humble phrasing for requests."),
    keigo(JlptLevel::N1, KeigoRegister::Humble, "祝う", "いわう", "to congratulate", "お祝い申し上げる", "おいわいもうしあげる", "お祝い申し上げます", "おいわいもうしあげます", &[], "Ceremonial humble expression for offering congratulations."),
    keigo(JlptLevel::N1, KeigoRegister::Humble, "詫びる", "わびる", "to apologize", "お詫び申し上げる", "おわびもうしあげる", "お詫び申し上げます", "おわびもうしあげます", &["深謝する", "しんしゃする", "お詫びする"], "Formal written apology in business and public statements."),
    keigo(JlptLevel::N1, KeigoRegister::Honorific, "亡くなる", "なくなる", "to pass away", "お亡くなりになる", "おなくなりになる", "お亡くなりになります", "おなくなりになります", &["逝去される", "せいきょされる"], "Respectful phrasing for someone's passing."),
    // Courteous speech (丁重語)
    keigo(JlptLevel::N3, KeigoRegister::Teichou, "来る", "くる", "to come (courteous)", "参る", "まいる", "参ります", "まいります", &["まいります"], "丁重語: lowers the speaker's own coming politely toward the listener."),
    keigo(JlptLevel::N3, KeigoRegister::Teichou, "ある", "ある", "to exist (courteous)", "ござる", "ござる", "ございます", "ございます", &["ございます"], "丁重語: courteous equivalent of ある/です (as in ありがとうございます)."),
    keigo(JlptLevel::N2, KeigoRegister::Teichou, "名乗る", "なのる", "to be named (courteous)", "申す", "もうす", "申します", "もうします", &["もうします"], "丁重語: polite self-introduction (〜と申します)."),
    // Beautified speech (美化語)
    keigo(JlptLevel::N5, KeigoRegister::Bikago, "酒", "さけ", "alcohol / sake", "お酒", "おさけ", "お酒", "おさけ", &["おさけ"], "美化語: polite prefix お adds refinement to everyday nouns."),
    keigo(JlptLevel::N5, KeigoRegister::Bikago, "金", "かね", "money", "お金", "おかね", "お金", "おかね", &["おかね"], "美化語: standard polite word for money in everyday speech."),
    keigo(JlptLevel::N4, KeigoRegister::Bikago, "飯", "めし", "meal / rice", "ご飯", "ごはん", "ご飯", "ごはん", &["ごはん", "御飯"], "美化語: polite prefix ご softens plain 飯."),
    keigo(JlptLevel::N4, KeigoRegister::Bikago, "茶", "ちゃ", "tea", "お茶", "おちゃ", "お茶", "おちゃ", &["おちゃ"], "美化語: polite prefix お used routinely for tea."),
    // Wave 7 expansion (+20 -> 63 total across all 4 registers)
    keigo(JlptLevel::N3, KeigoRegister::Honorific, "待つ", "まつ", "to wait", "お待ちになる", "おまちになる", "お待ちになります", "おまちになります", &["おまちになる", "おまちになります"], "Regular お + ます-stem + になる honorific for waiting."),
    keigo(JlptLevel::N3, KeigoRegister::Honorific, "書く", "かく", "to write", "お書きになる", "おかきになる", "お書きになります", "おかきになります", &["おかきになる", "おかきになります"], "Regular honorific for writing."),
    keigo(JlptLevel::N3, KeigoRegister::Honorific, "話す", "はなす", "to speak", "お話しになる", "おはなしになる", "お話しになります", "おはなしになります", &["おはなしになる", "おはなしになります"], "Regular honorific for speaking."),
    keigo(JlptLevel::N3, KeigoRegister::Honorific, "帰る", "かえる", "to return home", "お帰りになる", "おかえりになる", "お帰りになります", "おかえりになります", &["おかえりになる", "おかえりになります"], "Polite honorific for returning home or leaving."),
    keigo(JlptLevel::N3, KeigoRegister::Honorific, "使う", "つかう", "to use", "お使いになる", "おつかいになる", "お使いになります", "おつかいになります", &["おつかいになる", "おつかいになります"], "Regular honorific for using something."),
    keigo(JlptLevel::N2, KeigoRegister::Honorific, "買う", "かう", "to buy / purchase", "お買い求めになる", "おかいもとめになる", "お買い求めになります", "おかいもとめになります", &["お買いになる", "おかいになる", "おかいもとめになる"], "Retail/business honorific frequently seen in shops."),
    keigo(JlptLevel::N2, KeigoRegister::Honorific, "喜ぶ", "よろこぶ", "to be glad / rejoice", "お喜びになる", "およろこびになる", "お喜びになります", "およろこびになります", &["およろこびになる", "およろこびになります"], "Honorific expressing a superior's delight."),
    keigo(JlptLevel::N3, KeigoRegister::Humble, "待つ", "まつ", "to wait", "お待ちする", "おまちする", "お待ちします", "おまちします", &["お待ちいたす", "お待ちいたします", "おまちいたします"], "Standard humble form when waiting for a superior or guest."),
    keigo(JlptLevel::N3, KeigoRegister::Humble, "伝える", "つたえる", "to convey / tell", "お伝えする", "おつたえする", "お伝えします", "おつたえします", &["申し伝える", "もうしつたえる", "申し伝えます"], "Humble verb for passing along a message."),
    keigo(JlptLevel::N3, KeigoRegister::Humble, "届ける", "とどける", "to deliver", "お届けする", "おとどけする", "お届けします", "おとどけします", &["おとどけする", "おとどけします"], "Polite humble phrasing for delivering an item."),
    keigo(JlptLevel::N3, KeigoRegister::Humble, "話す", "はなす", "to speak", "お話しする", "おはなしする", "お話しします", "おはなしします", &["おはなしする", "おはなしします"], "Humble verb for speaking to a superior or client."),
    keigo(JlptLevel::N3, KeigoRegister::Humble, "持つ", "もつ", "to hold / carry", "お持ちする", "おもちする", "お持ちします", "おもちします", &["おもちする", "おもちします"], "Standard humble form when carrying something for someone."),
    keigo(JlptLevel::N2, KeigoRegister::Humble, "受け取る", "うけとる", "to receive", "拝受する", "はいじゅする", "拝受します", "はいじゅします", &["お受け取りする", "おうけとりする", "お受け取りします", "頂戴する"], "Formal written humble verb acknowledging receipt."),
    keigo(JlptLevel::N1, KeigoRegister::Humble, "聴く", "きく", "to listen carefully", "拝聴する", "はいちょうする", "拝聴します", "はいちょうします", &["拝聴いたす", "はいちょうする", "はいちょうします"], "Formal humble verb for attending a lecture or speech."),
    keigo(JlptLevel::N4, KeigoRegister::Teichou, "です", "です", "to be (courteous)", "でござる", "でござる", "でございます", "でございます", &["でございます"], "丁重語: courteous copula widely used in service and formal speech."),
    keigo(JlptLevel::N3, KeigoRegister::Teichou, "知っている", "しっている", "to know (courteous)", "存じている", "ぞんじている", "存じております", "ぞんじております", &["ぞんじております", "存じておる"], "丁重語: courteous expression for holding knowledge of a fact."),
    keigo(JlptLevel::N2, KeigoRegister::Teichou, "住む", "すむ", "to live / reside (courteous)", "住んでおる", "すんでおる", "住んでおります", "すんでおります", &["すんでおります"], "丁重語: courteous description of one's own residence."),
    keigo(JlptLevel::N5, KeigoRegister::Bikago, "水", "みず", "water", "お水", "おみず", "お水", "おみず", &["おみず"], "美化語: polite prefix お adds softness in everyday conversation."),
    keigo(JlptLevel::N5, KeigoRegister::Bikago, "料理", "りょうり", "cooking / dish", "お料理", "おりょうり", "お料理", "おりょうり", &["おりょうり"], "美化語: refined everyday term for food or cooking."),
    keigo(JlptLevel::N5, KeigoRegister::Bikago, "花", "はな", "flower", "お花", "おはな", "お花", "おはな", &["おはな"], "美化語: polite prefix お commonly attached to flowers."),
];

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct KeigoPrompt {
    pub level: JlptLevel,
    pub stage: CurriculumStage,
    pub register: KeigoRegister,
    pub base_kanji: String,
    pub base_kana: String,
    pub meaning: String,
    pub expected_plain_kanji: String,
    pub expected_plain_kana: String,
    pub expected_polite_kanji: String,
    pub expected_polite_kana: String,
    pub alt_forms: Vec<String>,
    pub note: String,
}

impl KeigoPrompt {
    pub fn matches_input(&self, input: &str) -> bool {
        let trimmed = input.trim();
        if trimmed.is_empty() {
            return false;
        }
        trimmed == self.expected_plain_kanji
            || trimmed == self.expected_polite_kanji
            || reading_matches(trimmed, &self.expected_plain_kana)
            || reading_matches(trimmed, &self.expected_polite_kana)
            || self
                .alt_forms
                .iter()
                .any(|alt| trimmed == alt || reading_matches(trimmed, alt))
    }
}

/// Deterministically builds an offline keigo drill.
/// Always includes N5/N4 core keigo basics even when `max_level == JlptLevel::N5`.
pub fn build_keigo_drill(
    max_level: JlptLevel,
    seed: u64,
    count: usize,
) -> Vec<KeigoPrompt> {
    let effective_max = max_level.max(JlptLevel::N4);
    let mut pool: Vec<KeigoEntry> = KEIGO_BANK
        .iter()
        .copied()
        .filter(|e| e.level <= effective_max)
        .collect();
    if pool.is_empty() || count == 0 {
        return Vec::new();
    }

    let mut rng = seed.wrapping_add(0x7E7E_E7E7_9012_3456);
    for i in (1..pool.len()).rev() {
        let j = (splitmix64(&mut rng) as usize) % (i + 1);
        pool.swap(i, j);
    }

    pool.into_iter()
        .take(count)
        .map(|e| KeigoPrompt {
            level: e.level,
            stage: e.stage(),
            register: e.register,
            base_kanji: e.base_kanji.to_string(),
            base_kana: e.base_kana.to_string(),
            meaning: e.meaning.to_string(),
            expected_plain_kanji: e.plain_kanji.to_string(),
            expected_plain_kana: e.plain_kana.to_string(),
            expected_polite_kanji: e.polite_kanji.to_string(),
            expected_polite_kana: e.polite_kana.to_string(),
            alt_forms: e.alt_forms.iter().map(|s| (*s).to_string()).collect(),
            note: e.note.to_string(),
        })
        .collect()
}
