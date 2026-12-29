//! Pure-Rust offline JLPT N5–N1 Japanese adverb drills (`陳述副詞`, `程度・頻度`,
//! and `様態・評価`) in 4-choice contextual cloze format.
//! Originally authored under Apache-2.0.

use crate::model::{CurriculumStage, JlptLevel};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AdverbKind {
    /// Correlative / mood-governing adverbs (`陳述副詞`: 決して〜ない, まるで〜ようだ, もし〜たら).
    Correlative,
    /// Degree and frequency adverbs (`程度・頻度`: とても, めったに〜ない, きわめて, ほぼ).
    DegreeFrequency,
    /// Stance, evaluation, and manner adverbs (`様態・評価`: わざわざ, つい, あいにく, まんまと).
    StanceManner,
}

impl AdverbKind {
    pub fn label(self) -> &'static str {
        match self {
            AdverbKind::Correlative => "陳述副詞",
            AdverbKind::DegreeFrequency => "程度・頻度",
            AdverbKind::StanceManner => "様態・評価",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            AdverbKind::Correlative => "adverb_correlative",
            AdverbKind::DegreeFrequency => "adverb_degree",
            AdverbKind::StanceManner => "adverb_stance",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AdverbEntry {
    pub id: &'static str,
    pub kind: AdverbKind,
    pub level: JlptLevel,
    pub expected: &'static str,
    pub distractors: [&'static str; 3],
    pub reading: &'static str,
    pub meaning: &'static str,
    pub cloze_jp: &'static str,
    pub cloze_en: &'static str,
    pub note: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AdverbPrompt {
    pub id: &'static str,
    pub kind: AdverbKind,
    pub level: JlptLevel,
    pub stage: CurriculumStage,
    pub cloze_jp: &'static str,
    pub cloze_en: &'static str,
    pub choices: [String; 4],
    pub correct_index: usize,
    pub expected: &'static str,
    pub reading: &'static str,
    pub meaning: &'static str,
    pub note: &'static str,
}

impl AdverbPrompt {
    pub fn matches_choice(&self, index: usize) -> bool {
        index == self.correct_index
    }
}

#[allow(clippy::too_many_arguments)]
const fn adv(
    id: &'static str,
    kind: AdverbKind,
    level: JlptLevel,
    expected: &'static str,
    distractors: [&'static str; 3],
    reading: &'static str,
    meaning: &'static str,
    cloze_jp: &'static str,
    cloze_en: &'static str,
    note: &'static str,
) -> AdverbEntry {
    AdverbEntry {
        id,
        kind,
        level,
        expected,
        distractors,
        reading,
        meaning,
        cloze_jp,
        cloze_en,
        note,
    }
}

fn level_to_stage(level: JlptLevel) -> CurriculumStage {
    match level {
        JlptLevel::N5 => CurriculumStage::N5Kanji,
        JlptLevel::N4 => CurriculumStage::N4Kanji,
        JlptLevel::N3 => CurriculumStage::N3Kanji,
        JlptLevel::N2 => CurriculumStage::N2Kanji,
        JlptLevel::N1 => CurriculumStage::N1Kanji,
    }
}

/// Originally authored Apache-2.0 bank of 90 JLPT N5–N1 adverb drills (18 per tier).
pub const ADVERB_BANK: &[AdverbEntry] = &[
    // --- N5 (18: 6 Correlative, 8 DegreeFrequency, 4 StanceManner) ---
    adv("adv_01", AdverbKind::Correlative, JlptLevel::N5, "あまり", ["とても", "いつも", "すぐ"], "あまり", "not very (+ negative)", "このケーキは＿＿甘くありません。", "This cake is not very sweet.", "あまり pairs with negative predicates to soften negation ('not very')."),
    adv("adv_02", AdverbKind::Correlative, JlptLevel::N5, "ぜんぜん", ["よく", "ときどき", "たくさん"], "ぜんぜん", "not at all (+ negative)", "きのうは＿＿寝られませんでした。", "I couldn't sleep at all yesterday.", "ぜんぜん + negative expresses complete absence ('not at all')."),
    adv("adv_03", AdverbKind::Correlative, JlptLevel::N5, "たぶん", ["すぐ", "よく", "ちょうど"], "たぶん", "probably (+ でしょう)", "あしたは＿＿雨が降るでしょう。", "It will probably rain tomorrow.", "たぶん pairs naturally with conjectural endings like でしょう or と思います."),
    adv("adv_04", AdverbKind::Correlative, JlptLevel::N5, "ぜひ", ["まだ", "あまり", "ぜんぜん"], "ぜひ", "by all means (+ ください/たい)", "今度、京都へ＿＿来てください。", "Please be sure to visit Kyoto sometime.", "ぜひ pairs with strong invitations, wishes, or requests (〜たい・〜てください)."),
    adv("adv_05", AdverbKind::Correlative, JlptLevel::N5, "もう", ["まだ", "あまり", "よく"], "もう", "already (+ affirmative past)", "宿題は＿＿終わりました。", "I have already finished my homework.", "もう + affirmative past means 'already'; もう + negative means 'no longer'."),
    adv("adv_06", AdverbKind::Correlative, JlptLevel::N5, "まだ", ["もう", "ぜひ", "きっと"], "まだ", "not yet / still (+ ていません)", "お昼ごはんは＿＿食べていません。", "I have not eaten lunch yet.", "まだ + 〜ていません indicates an expected action has not happened yet."),
    adv("adv_07", AdverbKind::DegreeFrequency, JlptLevel::N5, "とても", ["あまり", "ぜんぜん", "たぶん"], "とても", "very", "日本の夏は＿＿暑いです。", "Summer in Japan is very hot.", "とても modifies positive adjectives and adverbs ('very')."),
    adv("adv_08", AdverbKind::DegreeFrequency, JlptLevel::N5, "すこし", ["たくさん", "いつも", "ぜひ"], "すこし", "a little", "英語が＿＿だけ話せます。", "I can speak just a little English.", "すこし expresses a small amount or degree."),
    adv("adv_09", AdverbKind::DegreeFrequency, JlptLevel::N5, "たくさん", ["すこし", "あまり", "ゆっくり"], "たくさん", "a lot / many", "今日は写真を＿＿撮りました。", "I took lots of photos today.", "たくさん modifies verbs or nouns to express large quantity."),
    adv("adv_10", AdverbKind::DegreeFrequency, JlptLevel::N5, "いつも", ["ぜんぜん", "まだ", "たぶん"], "いつも", "always", "母は＿＿朝六時に起きます。", "My mother always wakes up at six in the morning.", "いつも indicates consistent, habitual action."),
    adv("adv_11", AdverbKind::DegreeFrequency, JlptLevel::N5, "ときどき", ["いつも", "ぜんぜん", "もう"], "ときどき", "sometimes", "週末は＿＿映画を見ます。", "On weekends I sometimes watch movies.", "ときどき indicates occasional frequency."),
    adv("adv_12", AdverbKind::DegreeFrequency, JlptLevel::N5, "たいてい", ["ぜんぜん", "すこし", "ちょうど"], "たいてい", "usually / mostly", "日曜日は＿＿家で休みます。", "On Sundays I usually rest at home.", "たいてい expresses 'most of the time' (~80%)."),
    adv("adv_13", AdverbKind::DegreeFrequency, JlptLevel::N5, "よく", ["あまり", "まだ", "ゆっくり"], "よく", "often / well", "この喫茶店へ＿＿来ます。", "I come to this coffee shop often.", "よく means 'frequently' with action verbs or 'well' with skill verbs."),
    adv("adv_14", AdverbKind::DegreeFrequency, JlptLevel::N5, "すぐ", ["ときどき", "たいてい", "あまり"], "すぐ", "right away / soon", "呼ばれたら＿＿行きます。", "I will come right away when called.", "すぐ denotes immediate action or short distance."),
    adv("adv_15", AdverbKind::StanceManner, JlptLevel::N5, "ゆっくり", ["たくさん", "たぶん", "まだ"], "ゆっくり", "slowly / leisurely", "もう少し＿＿話してください。", "Please speak a little more slowly.", "ゆっくり describes relaxed speed or unhurried rest."),
    adv("adv_16", AdverbKind::StanceManner, JlptLevel::N5, "まっすぐ", ["いっしょに", "ちょうど", "あまり"], "まっすぐ", "straight ahead", "この道を＿＿行ってください。", "Please go straight along this road.", "まっすぐ describes direct direction or alignment."),
    adv("adv_17", AdverbKind::StanceManner, JlptLevel::N5, "ちょうど", ["よく", "ぜひ", "ぜんぜん"], "ちょうど", "exactly / just", "今＿＿十二時になりました。", "It has just turned exactly twelve o'clock.", "ちょうど marks exact timing, fit, or amount."),
    adv("adv_18", AdverbKind::StanceManner, JlptLevel::N5, "いっしょに", ["ゆっくり", "まっすぐ", "あまり"], "いっしょに", "together", "あした＿＿図書館へ行きましょう。", "Let's go to the library together tomorrow.", "いっしょに marks joint action with others."),

    // --- N4 (18: 7 Correlative, 7 DegreeFrequency, 4 StanceManner) ---
    adv("adv_19", AdverbKind::Correlative, JlptLevel::N4, "きっと", ["めったに", "なかなか", "さっき"], "きっと", "surely (+ でしょう/はず)", "努力したから、＿＿合格できますよ。", "Because you worked hard, you will surely pass.", "きっと voices confident belief about a future or inferred outcome."),
    adv("adv_20", AdverbKind::Correlative, JlptLevel::N4, "もし", ["やっと", "すっかり", "ずいぶん"], "もし", "if (+ たら/ば/なら)", "＿＿雨が降ったら、家にいましょう。", "If it rains, let's stay home.", "もし flags a hypothetical condition paired with たら, ば, or なら."),
    adv("adv_21", AdverbKind::Correlative, JlptLevel::N4, "かならず", ["だんだん", "さっき", "たぶん"], "かならず", "without fail", "明日の会議に＿＿出席してください。", "Please attend tomorrow's meeting without fail.", "かならず expresses certainty or strict obligation ('always / no matter what')."),
    adv("adv_22", AdverbKind::Correlative, JlptLevel::N4, "ぜったいに", ["だんだん", "しばらく", "さっき"], "ぜったいに", "absolutely (never)", "この秘密は＿＿言わないでください。", "Please absolutely never tell this secret.", "ぜったいに intensifies vows, prohibitions, or unwavering refusal."),
    adv("adv_23", AdverbKind::Correlative, JlptLevel::N4, "なかなか", ["すっかり", "もうすぐ", "きちんと"], "なかなか", "not easily (+ negative)", "バスが＿＿来なくて遅刻しそうです。", "The bus won't come easily, so I might be late.", "なかなか + negative expresses frustration that something takes longer than hoped."),
    adv("adv_24", AdverbKind::Correlative, JlptLevel::N4, "そんなに", ["きっと", "もうすぐ", "わざと"], "そんなに", "not that much (+ negative)", "テストは＿＿難しくなかったです。", "The test was not that difficult.", "そんなに + negative rejects an assumed high degree ('not so/that')."),
    adv("adv_25", AdverbKind::Correlative, JlptLevel::N4, "めったに", ["すっかり", "かならず", "やっと"], "めったに", "rarely (+ negative)", "私は＿＿風邪をひきません。", "I rarely catch a cold.", "めったに always pairs with negative predicates to express rare frequency."),
    adv("adv_26", AdverbKind::DegreeFrequency, JlptLevel::N4, "だんだん", ["さっき", "わざと", "きっと"], "だんだん", "gradually", "秋になって、＿＿涼しくなりました。", "Autumn arrived, and it gradually grew cooler.", "だんだん describes steady step-by-step change over time."),
    adv("adv_27", AdverbKind::DegreeFrequency, JlptLevel::N4, "すっかり", ["もし", "めったに", "さっき"], "すっかり", "completely / utterly", "約束の時間を＿＿忘れていました。", "I completely forgot our appointment time.", "すっかり conveys total completion or transformation to a new state."),
    adv("adv_28", AdverbKind::DegreeFrequency, JlptLevel::N4, "ずいぶん", ["めったに", "さっき", "もし"], "ずいぶん", "considerably / awfully", "ここは＿＿静かになりましたね。", "It has become remarkably quiet here.", "ずいぶん highlights a noticeable degree beyond what the speaker expected."),
    adv("adv_29", AdverbKind::DegreeFrequency, JlptLevel::N4, "かなり", ["なかなか", "さっき", "わざと"], "かなり", "fairly / quite", "日本語が＿＿上手になりましたね。", "Your Japanese has become quite good.", "かなり signals a substantial positive degree, stronger than ちょっと."),
    adv("adv_30", AdverbKind::DegreeFrequency, JlptLevel::N4, "ほとんど", ["わざと", "きちんと", "もし"], "ほとんど", "almost all / hardly", "宿題は＿＿終わりました。", "I have finished almost all of my homework.", "ほとんど means 'nearly all' (affirmative) or 'scarcely any' (negative)."),
    adv("adv_31", AdverbKind::DegreeFrequency, JlptLevel::N4, "しばらく", ["もうすぐ", "さっき", "めったに"], "しばらく", "for a while", "ここで＿＿お待ちください。", "Please wait here for a while.", "しばらく denotes a modest, unspecified stretch of time."),
    adv("adv_32", AdverbKind::DegreeFrequency, JlptLevel::N4, "もうすぐ", ["さっき", "めったに", "ずっと"], "もうすぐ", "very soon", "＿＿電車が到着します。", "The train will arrive very soon.", "もうすぐ marks an imminent upcoming event."),
    adv("adv_33", AdverbKind::StanceManner, JlptLevel::N4, "やっと", ["もうすぐ", "めったに", "だんだん"], "やっと", "at long last / barely", "三時間歩いて、＿＿頂上に着きました。", "After walking three hours, we finally reached the summit.", "やっと expresses relief upon achieving something after long effort."),
    adv("adv_34", AdverbKind::StanceManner, JlptLevel::N4, "さっき", ["もうすぐ", "きっと", "もし"], "さっき", "a short while ago", "田中さんは＿＿出掛けました。", "Mr. Tanaka stepped out just a moment ago.", "さっき refers strictly to the recent past within the same day."),
    adv("adv_35", AdverbKind::StanceManner, JlptLevel::N4, "きちんと", ["わざと", "ほとんど", "たぶん"], "きちんと", "neatly / properly", "靴を玄関に＿＿並べてください。", "Please line up your shoes neatly at the entryway.", "きちんと praises orderly, thorough execution without sloppiness."),
    adv("adv_36", AdverbKind::StanceManner, JlptLevel::N4, "わざと", ["やっと", "きちんと", "しばらく"], "わざと", "on purpose / intentionally", "彼は＿＿負けたふりをした。", "He pretended to lose on purpose.", "わざと marks deliberate intent, often with a slightly mischievous or critical tone."),

    // --- N3 (18: 7 Correlative, 3 DegreeFrequency, 8 StanceManner) ---
    adv("adv_37", AdverbKind::Correlative, JlptLevel::N3, "まるで", ["せめて", "案外", "わざわざ"], "まるで", "just like (+ ようだ)", "あの池は＿＿鏡のように静かだ。", "That pond is as still as a mirror.", "まるで pairs with ようだ / みたいだ to form a vivid simile."),
    adv("adv_38", AdverbKind::Correlative, JlptLevel::N3, "せっかく", ["まるで", "ますます", "ほぼ"], "せっかく", "with special effort (+ のに)", "＿＿予約したのに、店が臨時休業だった。", "Even though I took the trouble to reserve, the shop was unexpectedly closed.", "せっかく honors a rare chance or effort, often paired with のに or から."),
    adv("adv_39", AdverbKind::Correlative, JlptLevel::N3, "まさか", ["ほぼ", "ようやく", "ますます"], "まさか", "surely not (+ negative/とは)", "＿＿彼が試験に落ちるとは思わなかった。", "I never imagined he of all people would fail the exam.", "まさか voices disbelief at an improbable or shocking outcome."),
    adv("adv_40", AdverbKind::Correlative, JlptLevel::N3, "けっして", ["たまたま", "あいにく", "案外"], "けっして", "never / by no means (+ neg.)", "この恩は＿＿忘れません。", "I will never forget this kindness.", "けっして + negative conveys solemn, resolute denial or promise."),
    adv("adv_41", AdverbKind::Correlative, JlptLevel::N3, "おそらく", ["あいにく", "つい", "たまたま"], "おそらく", "in all likelihood (+ だろう)", "台風の影響で、＿＿便は欠航するだろう。", "Due to the typhoon, flights will likely be canceled.", "おそらく is the formal written/spoken counterpart of たぶん."),
    adv("adv_42", AdverbKind::Correlative, JlptLevel::N3, "せめて", ["まるで", "けっして", "ますます"], "せめて", "at least (+ だけでも/たい)", "忙しくても、＿＿週末くらいは休みたい。", "Even if busy, I want to rest at least on weekends.", "せめて sets the minimum acceptable wish when full satisfaction is hard."),
    adv("adv_43", AdverbKind::Correlative, JlptLevel::N3, "さすがに", ["わざわざ", "あいにく", "たまたま"], "さすがに", "as expected / admittedly", "十時間も働き続けたら、＿＿疲れる。", "After working ten straight hours, naturally one gets tired.", "さすがに concedes an unavoidable truth fitting the circumstances."),
    adv("adv_44", AdverbKind::DegreeFrequency, JlptLevel::N3, "ますます", ["せめて", "あいにく", "つい"], "ますます", "increasingly / more and more", "練習を重ねて、＿＿上達してきた。", "With repeated practice, they improved more and more.", "ますます highlights accelerating growth of an existing trend."),
    adv("adv_45", AdverbKind::DegreeFrequency, JlptLevel::N3, "ほぼ", ["まさか", "思わず", "あいにく"], "ほぼ", "nearly / roughly", "新工場の建設は＿＿完了している。", "Construction of the new plant is nearly complete.", "ほぼ is a concise, neutral indicator of near-totality."),
    adv("adv_46", AdverbKind::DegreeFrequency, JlptLevel::N3, "いつのまにか", ["わざわざ", "けっして", "せめて"], "いつのまにか", "before one knew it", "＿＿外が真っ暗になっていた。", "Before I knew it, it had turned pitch dark outside.", "いつのまにか describes a gradual shift noticed only after it finished."),
    adv("adv_47", AdverbKind::StanceManner, JlptLevel::N3, "わざわざ", ["たまたま", "あいにく", "思わず"], "わざわざ", "taking the trouble to", "遠いところを＿＿お越しいただきありがとうございます。", "Thank you for going out of your way to come from so far.", "わざわざ emphasizes extra effort spent specifically for someone's sake."),
    adv("adv_48", AdverbKind::StanceManner, JlptLevel::N3, "ようやく", ["あいにく", "まさか", "まるで"], "ようやく", "finally (after long delay)", "長い交渉が＿＿合意に達した。", "The long negotiations finally reached an agreement.", "ようやく is the slightly more formal written counterpart of やっと."),
    adv("adv_49", AdverbKind::StanceManner, JlptLevel::N3, "つい", ["ぜひ", "せめて", "おそらく"], "つい", "unintentionally / before thinking", "安いセール品を見ると、＿＿買ってしまう。", "When I see cheap sale items, I end up buying them without thinking.", "つい admits slipping into an action despite knowing better."),
    adv("adv_50", AdverbKind::StanceManner, JlptLevel::N3, "たまたま", ["わざわざ", "けっして", "ますます"], "たまたま", "by chance / coincidentally", "駅で＿＿高校の同級生に出会った。", "I ran into a high school classmate by chance at the station.", "たまたま denotes pure coincidence with no prior plan."),
    adv("adv_51", AdverbKind::StanceManner, JlptLevel::N3, "あいにく", ["せっかく", "さすが", "たまたま"], "あいにく", "unfortunately (bad timing)", "＿＿担当者は本日外出しております。", "Unfortunately, the person in charge is out today.", "あいにく politely cushions disappointing news or bad luck."),
    adv("adv_52", AdverbKind::StanceManner, JlptLevel::N3, "案外", ["けっして", "あいにく", "わざわざ"], "あんがい", "surprisingly / more than expected", "難しそうに見えたが、＿＿簡単に解けた。", "It looked hard, yet surprisingly I solved it easily.", "案外 expresses mild surprise contrary to prior expectation."),
    adv("adv_53", AdverbKind::StanceManner, JlptLevel::N3, "思わず", ["わざわざ", "おそらく", "せめて"], "おもわず", "instinctively / reflexively", "見事な夜景に＿＿声を上げた。", "At the splendid night view, I cried out involuntarily.", "思わず describes an immediate emotional reflex before conscious control."),
    adv("adv_54", AdverbKind::StanceManner, JlptLevel::N3, "そのまま", ["ますます", "まるで", "けっして"], "そのまま", "as it is / without change", "靴を脱がずに＿＿お上がりください。", "Please come right in as you are without removing your shoes.", "そのまま preserves the current state untouched."),

    // --- N2 (18: 6 Correlative, 7 DegreeFrequency, 5 StanceManner) ---
    adv("adv_55", AdverbKind::Correlative, JlptLevel::N2, "ろくに", ["もっぱら", "かねて", "ごく"], "ろくに", "scarcely / not properly (+ neg.)", "忙しくて＿＿睡眠もとれていない。", "I am so busy I can scarcely get proper sleep.", "ろくに + negative criticizes insufficient quality or effort."),
    adv("adv_56", AdverbKind::Correlative, JlptLevel::N2, "さっぱり", ["しきりに", "あらかじめ", "もっぱら"], "さっぱり", "not at all (+ neg. / clueless)", "彼の説明は専門用語が多くて＿＿わからない。", "His explanation has so much jargon I can't follow it at all.", "さっぱり + negative means utterly lacking comprehension or progress."),
    adv("adv_57", AdverbKind::Correlative, JlptLevel::N2, "まったく", ["とっさに", "かねて", "ごく"], "まったく", "utterly / truly", "今回の結果は＿＿予想外だった。", "This result was completely unexpected.", "まったく intensifies totality in both affirmative and negative clauses."),
    adv("adv_58", AdverbKind::Correlative, JlptLevel::N2, "いったい", ["かねて", "あらかじめ", "もっぱら"], "いったい", "what/who on earth (questions)", "こんな夜中に＿＿誰が訪ねて来たのだろう。", "Who on earth could be visiting at this hour of night?", "いったい adds baffled urgency to interrogative sentences."),
    adv("adv_59", AdverbKind::Correlative, JlptLevel::N2, "万一", ["もっぱら", "ひたすら", "たちまち"], "まんいち", "in the unlikely event (+ ば/たら)", "＿＿地震が起きたら、机の下に隠れてください。", "In the unlikely event of an earthquake, hide under a desk.", "万一 frames emergency precautions for rare risks."),
    adv("adv_60", AdverbKind::Correlative, JlptLevel::N2, "仮に", ["ひたすら", "しきりに", "かねて"], "かりに", "supposing / even if (+ としても)", "＿＿予算が増えても、人手が足りなければ難しい。", "Even supposing the budget grew, without staff it remains difficult.", "仮に marks a purely hypothetical premise, often paired with としても or とすれば."),
    adv("adv_61", AdverbKind::DegreeFrequency, JlptLevel::N2, "いっそう", ["万一", "とっさに", "ろくに"], "いっそう", "even more / all the more", "対策を徹底して、＿＿安全性を高めたい。", "By enforcing measures thoroughly, we aim to raise safety even further.", "いっそう raises an already high state to a higher formal level."),
    adv("adv_62", AdverbKind::DegreeFrequency, JlptLevel::N2, "ひたすら", ["仮に", "万一", "あらかじめ"], "ひたすら", "earnestly / single-mindedly", "合格を信じて、＿＿基礎を反復した。", "Believing I'd pass, I single-mindedly drilled fundamentals.", "ひたすら describes unwavering focus on one action alone."),
    adv("adv_63", AdverbKind::DegreeFrequency, JlptLevel::N2, "きわめて", ["とっさに", "かねて", "ろくに"], "きわめて", "extremely / exceedingly", "今回の手術は＿＿難しいと説明された。", "We were told this surgery is exceedingly difficult.", "きわめて is a crisp formal adverb modifying states and evaluations."),
    adv("adv_64", AdverbKind::DegreeFrequency, JlptLevel::N2, "いちじるしく", ["かねて", "とっさに", "万一"], "いちじるしく", "markedly / remarkably", "ここ数年で気温が＿＿上昇している。", "In recent years temperatures have risen markedly.", "いちじるしく signals dramatic, objectively measurable change."),
    adv("adv_65", AdverbKind::DegreeFrequency, JlptLevel::N2, "ごく", ["しきりに", "たちまち", "あえて"], "ごく", "very / only a tiny", "その現象は＿＿限られた地域でしか見られない。", "That phenomenon is seen only in a very limited area.", "ごく attaches tightly to adjectives of smallness/scarcity (ごく一部・ごくわずか)."),
    adv("adv_66", AdverbKind::DegreeFrequency, JlptLevel::N2, "しきりに", ["あらかじめ", "仮に", "万一"], "しきりに", "repeatedly / incessantly", "観客は＿＿拍手を送り続けていた。", "The audience kept applauding incessantly.", "しきりに expresses continuous eager repetition."),
    adv("adv_67", AdverbKind::DegreeFrequency, JlptLevel::N2, "もっぱら", ["とっさに", "万一", "たちまち"], "もっぱら", "chiefly / solely", "最近は＿＿図書館で自習している。", "Lately I study almost exclusively at the library.", "もっぱら indicates spending virtually all focus on one activity."),
    adv("adv_68", AdverbKind::StanceManner, JlptLevel::N2, "あえて", ["たちまち", "かねて", "ごく"], "あえて", "deliberately / daringly", "反発を承知の上で、＿＿問題点を指摘した。", "Knowing it would draw pushback, I deliberately pointed out the flaw.", "あえて conveys making a bold choice despite resistance or easier options."),
    adv("adv_69", AdverbKind::StanceManner, JlptLevel::N2, "とっさに", ["かねて", "もっぱら", "ごく"], "とっさに", "in an instant / reflexively", "転びそうになった子供を＿＿支えた。", "I instinctively caught the child who was about to fall.", "とっさに highlights split-second instinctive reaction."),
    adv("adv_70", AdverbKind::StanceManner, JlptLevel::N2, "あらかじめ", ["たちまち", "しきりに", "ろくに"], "あらかじめ", "in advance / beforehand", "参加人数を＿＿確認しておいてください。", "Please confirm the number of participants in advance.", "あらかじめ is standard formal phrasing for preparation prior to an event."),
    adv("adv_71", AdverbKind::StanceManner, JlptLevel::N2, "かねて", ["たちまち", "とっさに", "仮に"], "かねて", "for a long time / previously", "＿＿計画していた新店舗がついに開店する。", "The new shop we had long planned is finally opening.", "かねて references an intention or plan held well before the present."),
    adv("adv_72", AdverbKind::StanceManner, JlptLevel::N2, "たちまち", ["あらかじめ", "ろくに", "もっぱら"], "たちまち", "in no time / instantaneously", "新商品は発売されると＿＿売り切れた。", "Once released, the new product sold out in no time.", "たちまち paints sudden rapid spread or transformation."),

    // --- N1 (18: 6 Correlative, 3 DegreeFrequency, 9 StanceManner) ---
    adv("adv_73", AdverbKind::Correlative, JlptLevel::N1, "あたかも", ["まんまと", "つくづく", "おのずから"], "あたかも", "as if (+ かのように)", "彼は＿＿すべてを見ていたかのように語った。", "He spoke as if he had witnessed everything.", "あたかも pairs strictly with かのように or ごとく in elevated prose."),
    adv("adv_74", AdverbKind::Correlative, JlptLevel::N1, "さぞ", ["むやみに", "まんまと", "こぞって"], "さぞ", "surely / must be (+ だろう)", "長旅のあとで、＿＿お疲れでしょう。", "After such a long journey, you must be exhausted.", "さぞ empathizes with someone's intense feeling, paired with だろう/でしょう."),
    adv("adv_75", AdverbKind::Correlative, JlptLevel::N1, "とうてい", ["こぞって", "おのずから", "つくづく"], "とうてい", "by no means / impossible (+ neg.)", "一日の準備では＿＿間に合わない。", "With a single day of prep, we cannot possibly make it in time.", "とうてい + negative emphasizes utter impossibility despite effort."),
    adv("adv_76", AdverbKind::Correlative, JlptLevel::N1, "よもや", ["つくづく", "こぞって", "ゆくゆくは"], "よもや", "surely not (+ まい/ない)", "＿＿そんな初歩的な見落としはあるまい。", "Surely there couldn't be such an elementary oversight.", "よもや + まい/ない expresses strong literary disbelief."),
    adv("adv_77", AdverbKind::Correlative, JlptLevel::N1, "かりそめにも", ["まんまと", "こぞって", "おしなべて"], "かりそめにも", "even for a moment (+ neg.)", "責任ある立場なら、＿＿軽率な発言は慎むべきだ。", "In a responsible post, one must never speak carelessly even for a moment.", "かりそめにも reinforces absolute restraint in formal prose."),
    adv("adv_78", AdverbKind::Correlative, JlptLevel::N1, "よほど", ["むやみに", "まんまと", "ことごとく"], "よほど", "exceedingly / must be", "＿＿疲れていたのか、座るなり眠ってしまった。", "He must have been terribly tired—he fell asleep the instant he sat down.", "よほど intensifies inferred causes or extreme conditions."),
    adv("adv_79", AdverbKind::DegreeFrequency, JlptLevel::N1, "いささか", ["こぞって", "まんまと", "なまじ"], "いささか", "slightly / somewhat (formal)", "その説明には＿＿疑問が残る。", "A slight doubt remains regarding that explanation.", "いささか is a restrained, diplomatic word for 'a little'."),
    adv("adv_80", AdverbKind::DegreeFrequency, JlptLevel::N1, "おしなべて", ["まんまと", "なまじ", "つくづく"], "おしなべて", "generally / on the whole", "今年の作柄は＿＿良好だと言える。", "This year's harvest can be called generally favorable.", "おしなべて summarizes an overall trend across cases."),
    adv("adv_81", AdverbKind::DegreeFrequency, JlptLevel::N1, "ことごとく", ["さぞ", "ゆくゆくは", "なまじ"], "ことごとく", "without exception / entirely", "立てた仮説は検証の結果、＿＿覆された。", "Every hypothesis we proposed was overturned upon testing.", "ことごとく underscores that ALL instances suffered the same outcome."),
    adv("adv_82", AdverbKind::StanceManner, JlptLevel::N1, "おのずから", ["むやみに", "まんまと", "やみくもに"], "おのずから", "naturally / of its own accord", "毎日積み重ねれば、道は＿＿開ける。", "If you build steadily each day, the path opens naturally.", "おのずから describes outcomes unfolding spontaneously without forcing."),
    adv("adv_83", AdverbKind::StanceManner, JlptLevel::N1, "こぞって", ["いささか", "なまじ", "さぞ"], "こぞって", "all together / unanimously", "地域の住民が＿＿清掃活動に参加した。", "Residents of the district turned out en masse for the cleanup.", "こぞって highlights collective action by everyone involved."),
    adv("adv_84", AdverbKind::StanceManner, JlptLevel::N1, "すべからく", ["まんまと", "こぞって", "やみくもに"], "すべからく", "by all means / ought to (+ べき)", "研究者たる者、＿＿一次資料に当たるべきである。", "Anyone acting as a researcher ought by all means to consult primary sources.", "すべからく pairs with べきだ to prescribe a universal duty."),
    adv("adv_85", AdverbKind::StanceManner, JlptLevel::N1, "つくづく", ["ゆくゆくは", "やみくもに", "まんまと"], "つくづく", "deeply / keenly (realize)", "健康の大切さを＿＿思い知った。", "I keenly realized how precious good health is.", "つくづく accompanies verbs of reflection like 感じる・思う・思い知る."),
    adv("adv_86", AdverbKind::StanceManner, JlptLevel::N1, "なまじ", ["おのずから", "こぞって", "ゆくゆくは"], "なまじ", "half-heartedly / unwisely", "＿＿知識があるだけに、かえって判断を誤った。", "Having just a smattering of knowledge unwisely led me to misjudge.", "なまじ regrets having partial ability/effort that backfires."),
    adv("adv_87", AdverbKind::StanceManner, JlptLevel::N1, "まんまと", ["つくづく", "すべからく", "いささか"], "まんまと", "completely / neatly (tricked)", "敵の作戦に＿＿はまってしまった。", "We fell hook, line, and sinker into the opponent's trap.", "まんまと colors successful deception or effortless pulling off of a ploy."),
    adv("adv_88", AdverbKind::StanceManner, JlptLevel::N1, "むやみに", ["おのずから", "つくづく", "こぞって"], "むやみに", "recklessly / indiscriminately", "確認もせず＿＿設定を変更しないでください。", "Do not recklessly alter settings without checking first.", "むやみに warns against careless, unreasoned action."),
    adv("adv_89", AdverbKind::StanceManner, JlptLevel::N1, "やみくもに", ["つくづく", "さぞ", "おしなべて"], "やみくもに", "blindly / haphazardly", "＿＿暗記するだけでは応用力がつかない。", "Rote memorizing blindly will not build adaptable skill.", "やみくもに criticizes charging forward without strategy or sight."),
    adv("adv_90", AdverbKind::StanceManner, JlptLevel::N1, "ゆくゆくは", ["まんまと", "なまじ", "つくづく"], "ゆくゆくは", "in the future / eventually", "＿＿海外の拠点も任せたいと考えている。", "Eventually we hope to entrust an overseas branch as well.", "ゆくゆくは looks forward to a long-term future stage."),
];

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Builds a deterministic, strictly JLPT-scoped 4-choice adverb drill set.
/// Silently prioritizes weaker categories (`adverb_correlative`, `adverb_degree`, `adverb_stance`).
pub fn build_adverb_drill_adaptive(
    max_level: JlptLevel,
    seed: u64,
    count: usize,
    weakness: &BTreeMap<String, u32>,
) -> Vec<AdverbPrompt> {
    if count == 0 {
        return Vec::new();
    }
    let mut rng = seed ^ 0x9B3E_7C15_4A2D_88F3;
    let pool: Vec<&AdverbEntry> = ADVERB_BANK
        .iter()
        .filter(|e| e.level <= max_level)
        .collect();
    if pool.is_empty() {
        return Vec::new();
    }

    let mut ranked: Vec<(u32, u64, &AdverbEntry)> = pool
        .iter()
        .copied()
        .map(|e| {
            let w = weakness.get(e.kind.code()).copied().unwrap_or(0);
            let jitter = splitmix64(&mut rng);
            let bucket = if w > 0 && (jitter % 10) < (w.min(6) as u64 + 2) {
                0
            } else {
                1
            };
            (bucket, jitter, e)
        })
        .collect();
    ranked.sort_by_key(|(bucket, jitter, _)| (*bucket, *jitter));

    ranked
        .into_iter()
        .take(count.min(pool.len()))
        .map(|(_, _, e)| {
            let opts = [
                e.expected,
                e.distractors[0],
                e.distractors[1],
                e.distractors[2],
            ];
            let mut order = [0usize, 1, 2, 3];
            for i in (1..4).rev() {
                let j = (splitmix64(&mut rng) as usize) % (i + 1);
                order.swap(i, j);
            }
            let choices = [
                opts[order[0]].to_string(),
                opts[order[1]].to_string(),
                opts[order[2]].to_string(),
                opts[order[3]].to_string(),
            ];
            let correct_index = order.iter().position(|&k| k == 0).unwrap_or(0);
            AdverbPrompt {
                id: e.id,
                kind: e.kind,
                level: e.level,
                stage: level_to_stage(e.level),
                cloze_jp: e.cloze_jp,
                cloze_en: e.cloze_en,
                choices,
                correct_index,
                expected: e.expected,
                reading: e.reading,
                meaning: e.meaning,
                note: e.note,
            }
        })
        .collect()
}
