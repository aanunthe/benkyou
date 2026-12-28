//! Pure-Rust offline JLPT N4–N1 Japanese onomatopoeia & mimetic expressions
//! (`オノマトペ` — 擬音語 / 擬態語 / 擬情語 / 擬声語) contextual cloze drills.
//! Originally authored under Apache-2.0.

use crate::model::{CurriculumStage, JlptLevel};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MimeticKind {
    /// Sound words for inanimate phenomena (`擬音語`).
    Giongo,
    /// Voices and cries of living creatures (`擬声語`).
    Giseigo,
    /// Manner, texture, or visual/physical state (`擬態語`).
    Gitaigo,
    /// Emotional or bodily feelings (`擬情語`).
    Gijougo,
}

impl MimeticKind {
    pub fn label(self) -> &'static str {
        match self {
            MimeticKind::Giongo => "擬音語",
            MimeticKind::Giseigo => "擬声語",
            MimeticKind::Gitaigo => "擬態語",
            MimeticKind::Gijougo => "擬情語",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            MimeticKind::Giongo => "mimetic_giongo",
            MimeticKind::Giseigo => "mimetic_giseigo",
            MimeticKind::Gitaigo => "mimetic_gitaigo",
            MimeticKind::Gijougo => "mimetic_gijougo",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MimeticEntry {
    pub id: &'static str,
    pub kind: MimeticKind,
    pub level: JlptLevel,
    pub word: &'static str,
    pub meaning: &'static str,
    pub cloze_jp: &'static str,
    pub cloze_en: &'static str,
    /// Plausible lookalike/sound-alike distractor guaranteed in the 4-choice grid.
    pub near_miss: &'static str,
    pub note: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MimeticPrompt {
    pub id: &'static str,
    pub kind: MimeticKind,
    pub level: JlptLevel,
    pub stage: CurriculumStage,
    pub cloze_jp: &'static str,
    pub cloze_en: &'static str,
    pub choices: [String; 4],
    pub correct_index: usize,
    pub expected: &'static str,
    pub meaning: &'static str,
    pub note: &'static str,
}

impl MimeticPrompt {
    pub fn matches_choice(&self, index: usize) -> bool {
        index == self.correct_index
    }
}

#[allow(clippy::too_many_arguments)]
const fn m(
    id: &'static str,
    kind: MimeticKind,
    level: JlptLevel,
    word: &'static str,
    meaning: &'static str,
    cloze_jp: &'static str,
    cloze_en: &'static str,
    near_miss: &'static str,
    note: &'static str,
) -> MimeticEntry {
    MimeticEntry {
        id,
        kind,
        level,
        word,
        meaning,
        cloze_jp,
        cloze_en,
        near_miss,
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

/// Originally authored Apache-2.0 bank of 84 JLPT N4–N1 onomatopoeia & mimetic expressions.
pub const MIMETIC_BANK: &[MimeticEntry] = &[
    // --- N4 (22) ---
    m("mim_01", MimeticKind::Giongo, JlptLevel::N4, "ざあざあ", "pouring heavily (rain)", "朝から雨が＿＿降っている。", "It has been raining heavily since morning.", "しとしと", "ざあざあ = heavy downpour; しとしと = gentle drizzle."),
    m("mim_02", MimeticKind::Giongo, JlptLevel::N4, "しとしと", "falling softly (rain)", "梅雨の雨が＿＿降る。", "The rainy-season rain falls softly.", "ざあざあ", "しとしと = quiet, steady drizzle."),
    m("mim_03", MimeticKind::Giongo, JlptLevel::N4, "ぱらぱら", "pattering lightly / flipping pages", "雨が＿＿降り始めた。", "Light drops of rain started to fall.", "ざあざあ", "ぱらぱら = sparse drops or flipping pages quickly."),
    m("mim_04", MimeticKind::Giongo, JlptLevel::N4, "ごろごろ", "rumbling (thunder) / lounging", "遠くで雷が＿＿鳴っている。", "Thunder is rumbling in the distance.", "ぴかぴか", "ごろごろ = rolling thunder (also lounging around at home)."),
    m("mim_05", MimeticKind::Giongo, JlptLevel::N4, "どきどき", "heart pounding", "スピーチの前は胸が＿＿する。", "My heart pounds before a speech.", "わくわく", "どきどき = pounding heart (nerves or excitement)."),
    m("mim_06", MimeticKind::Giseigo, JlptLevel::N4, "わんわん", "barking (dog)", "犬が門の前で＿＿ほえている。", "The dog is barking at the gate.", "にゃあにゃあ", "わんわん = barking sound of a dog."),
    m("mim_07", MimeticKind::Giseigo, JlptLevel::N4, "にゃあにゃあ", "meowing (cat)", "子猫が＿＿鳴いている。", "The kitten is meowing.", "わんわん", "にゃあにゃあ = meowing sound of a cat."),
    m("mim_08", MimeticKind::Giseigo, JlptLevel::N4, "けろけろ", "croaking (frog)", "池のそばでカエルが＿＿鳴く。", "Frogs croak beside the pond.", "ぴよぴよ", "けろけろ = frog croaking."),
    m("mim_09", MimeticKind::Giseigo, JlptLevel::N4, "ぺらぺら", "speaking fluently", "彼女は日本語を＿＿話す。", "She speaks Japanese fluently.", "ぶつぶつ", "ぺらぺら = smooth, effortless fluency (also thin paper)."),
    m("mim_10", MimeticKind::Gitaigo, JlptLevel::N4, "ぴかぴか", "shiny, sparkling clean", "そうじをしてゆかが＿＿になった。", "After cleaning, the floor became sparkling clean.", "ぼろぼろ", "ぴかぴか = gleaming bright or brand new."),
    m("mim_11", MimeticKind::Gitaigo, JlptLevel::N4, "ぐっすり", "fast asleep, soundly", "疲れていたので＿＿眠れた。", "I was tired, so I slept soundly.", "うとうと", "ぐっすり = deep, uninterrupted sleep."),
    m("mim_12", MimeticKind::Gitaigo, JlptLevel::N4, "ゆっくり", "slowly, unhurriedly", "時間があるので＿＿食べましょう。", "We have time, so let's eat slowly.", "てきぱき", "ゆっくり = taking one's time calmly."),
    m("mim_13", MimeticKind::Gitaigo, JlptLevel::N4, "はっきり", "clearly, distinctly", "聞こえるように＿＿言ってください。", "Please speak clearly so I can hear.", "ぼんやり", "はっきり = sharp, clear, unmistakable."),
    m("mim_14", MimeticKind::Gitaigo, JlptLevel::N4, "たっぷり", "plenty, generously", "スープに野菜を＿＿入れた。", "I put plenty of vegetables in the soup.", "ぎりぎり", "たっぷり = abundant, overflowing amount."),
    m("mim_15", MimeticKind::Gitaigo, JlptLevel::N4, "ぎりぎり", "just barely, at the last moment", "終電に＿＿間に合った。", "I barely made the last train.", "たっぷり", "ぎりぎり = right on the edge of missing or running out."),
    m("mim_16", MimeticKind::Gitaigo, JlptLevel::N4, "しっかり", "firmly, reliably", "ひもを＿＿結んでください。", "Please tie the string firmly.", "ぐらぐら", "しっかり = solid, thorough, steady."),
    m("mim_17", MimeticKind::Gitaigo, JlptLevel::N4, "のんびり", "relaxing peacefully", "休日は家で＿＿過ごす。", "On days off, I spend time relaxing at home.", "ばたばた", "のんびり = carefree, unhurried relaxation."),
    m("mim_18", MimeticKind::Gijougo, JlptLevel::N4, "ぺこぺこ", "starving hungry", "昼ごはんを抜いたのでおなかが＿＿だ。", "I skipped lunch so my stomach is starving.", "ぱんぱん", "ぺこぺこ = empty and hungry (also bowing repeatedly)."),
    m("mim_19", MimeticKind::Gijougo, JlptLevel::N4, "わくわく", "excitedly anticipating", "あしたの旅行が＿＿して眠れない。", "I am so excited for tomorrow's trip I cannot sleep.", "いらいら", "わくわく = joyful anticipation."),
    m("mim_20", MimeticKind::Gijougo, JlptLevel::N4, "いらいら", "irritated, on edge", "電車が遅れて＿＿している。", "I am getting irritated because the train is delayed.", "にこにこ", "いらいら = impatient frustration."),
    m("mim_21", MimeticKind::Gijougo, JlptLevel::N4, "にこにこ", "smiling warmly", "店員さんはいつも＿＿笑っている。", "The clerk is always smiling warmly.", "おどおど", "にこにこ = cheerful, pleasant smile."),
    m("mim_22", MimeticKind::Gijougo, JlptLevel::N4, "へとへと", "exhausted, worn out", "一日中歩いて＿＿になった。", "I walked all day and became exhausted.", "ぴんぴん", "へとへと = completely drained of energy."),

    // --- N3 (22) ---
    m("mim_23", MimeticKind::Giongo, JlptLevel::N3, "びゅうびゅう", "howling (strong wind)", "台風で風が＿＿吹いている。", "Because of the typhoon, the wind is howling.", "そよそよ", "びゅうびゅう = fierce howling wind."),
    m("mim_24", MimeticKind::Giongo, JlptLevel::N3, "そよそよ", "blowing gently (breeze)", "春風が＿＿吹いて気持ちいい。", "A spring breeze blows gently and feels pleasant.", "びゅうびゅう", "そよそよ = soft, refreshing breeze."),
    m("mim_25", MimeticKind::Giongo, JlptLevel::N3, "がたんごとん", "clattering rhythmically (train)", "ローカル線が＿＿走る。", "The local train runs clattering along the tracks.", "すいすい", "がたんごとん = rhythmic rail-car clatter."),
    m("mim_26", MimeticKind::Giongo, JlptLevel::N3, "じゃぶじゃぶ", "splashing water vigorously", "子どもが水たまりで＿＿遊んでいる。", "The child is splashing around in the puddle.", "ぽたぽた", "じゃぶじゃぶ = loud splashing or washing in plenty of water."),
    m("mim_27", MimeticKind::Giongo, JlptLevel::N3, "ぽたぽた", "dripping steadily", "じゃぐちから水が＿＿落ちている。", "Water is dripping steadily from the faucet.", "じゃぶじゃぶ", "ぽたぽた = slow single drops falling."),
    m("mim_28", MimeticKind::Giseigo, JlptLevel::N3, "ぶつぶつ", "muttering/grumbling under breath", "彼は後ろで＿＿文句を言っている。", "He is grumbling quietly in the back.", "ぺらぺら", "ぶつぶつ = low dissatisfied muttering (also bumpy texture)."),
    m("mim_29", MimeticKind::Giseigo, JlptLevel::N3, "くすくす", "giggling softly", "秘密の話を聞いて＿＿笑った。", "Hearing the secret, they giggled softly.", "げらげら", "くすくす = stifled, quiet chuckling."),
    m("mim_30", MimeticKind::Giseigo, JlptLevel::N3, "げらげら", "laughing loudly/boisterously", "みんな冗談に＿＿笑った。", "Everyone laughed out loud at the joke.", "くすくす", "げらげら = hearty, unrestrained guffaw."),
    m("mim_31", MimeticKind::Gitaigo, JlptLevel::N3, "うとうと", "dozing off lightly", "授業中に＿＿してしまった。", "I accidentally dozed off during class.", "ぐっすり", "うとうと = nodding off between awake and asleep."),
    m("mim_32", MimeticKind::Gitaigo, JlptLevel::N3, "ばたばた", "hectic, rushing busily", "引越し前で毎日＿＿している。", "Every day is hectic right before the move.", "のんびり", "ばたばた = frantic commotion (also flapping sound)."),
    m("mim_33", MimeticKind::Gitaigo, JlptLevel::N3, "ぼんやり", "vaguely, absent-mindedly", "遠くの山が霧で＿＿見える。", "The distant mountains look faint through the fog.", "くっきり", "ぼんやり = hazy, indistinct, or spacing out."),
    m("mim_34", MimeticKind::Gitaigo, JlptLevel::N3, "つるつる", "slippery, smooth and slick", "冬道が凍って＿＿している。", "The winter road is frozen and slippery.", "ざらざら", "つるつる = smooth/slick surface (or slurping noodles)."),
    m("mim_35", MimeticKind::Gitaigo, JlptLevel::N3, "ざらざら", "rough, gritty texture", "この紙は表面が＿＿している。", "This paper has a rough surface.", "つるつる", "ざらざら = sandy, coarse feel to the touch."),
    m("mim_36", MimeticKind::Gitaigo, JlptLevel::N3, "もちもち", "chewy and soft texture", "焼きたてのパンが＿＿しておいしい。", "The freshly baked bread is soft, chewy, and delicious.", "かりかり", "もちもち = springy, mochi-like chewiness."),
    m("mim_37", MimeticKind::Gitaigo, JlptLevel::N3, "さらさら", "smooth, silky, flowing", "川の水が＿＿流れている。", "The river water flows smoothly.", "べたべた", "さらさら = silky, dry-smooth, or gently trickling."),
    m("mim_38", MimeticKind::Gitaigo, JlptLevel::N3, "べたべた", "sticky, clammy", "汗をかいて肌が＿＿する。", "I sweated and my skin feels sticky.", "さらさら", "べたべた = tacky, clingy, or overly affectionate."),
    m("mim_39", MimeticKind::Gitaigo, JlptLevel::N3, "ぐらぐら", "wobbly, unsteady", "地震でテーブルが＿＿ゆれた。", "The table wobbled during the earthquake.", "がっちり", "ぐらぐら = shaking loosely or about to topple."),
    m("mim_40", MimeticKind::Gitaigo, JlptLevel::N3, "ぼろぼろ", "tattered, falling apart", "古いスニーカーが＿＿になった。", "My old sneakers became worn to shreds.", "ぴかぴか", "ぼろぼろ = ragged, crumbling, or exhausted."),
    m("mim_41", MimeticKind::Gijougo, JlptLevel::N3, "がっかり", "disappointed, discouraged", "結果が悪くて＿＿した。", "I was disappointed by the poor result.", "ほっと", "がっかり = sharp letdown or discouragement."),
    m("mim_42", MimeticKind::Gijougo, JlptLevel::N3, "ほっと", "relieved, exhaling with relief", "荷物が届いて＿＿した。", "I felt relieved when the package arrived.", "ひやっと", "ほっと = sigh of relief after worry."),
    m("mim_43", MimeticKind::Gijougo, JlptLevel::N3, "うっかり", "carelessly, absent-mindedly", "財布を家に＿＿忘れてしまった。", "I carelessly left my wallet at home.", "ぴったり", "うっかり = accidental slip of attention."),
    m("mim_44", MimeticKind::Gijougo, JlptLevel::N3, "すっきり", "refreshed, clear-headed", "運動して気分が＿＿した。", "After exercising, I felt refreshed.", "もやもや", "すっきり = clean, uncluttered relief."),

    // --- N2 (20) ---
    m("mim_45", MimeticKind::Giongo, JlptLevel::N2, "がんがん", "pounding loudly / intensely", "工事の音が頭の中で＿＿響く。", "The construction noise pounds loudly in my head.", "しん", "がんがん = harsh banging or throbbing headache."),
    m("mim_46", MimeticKind::Giongo, JlptLevel::N2, "しん", "dead silent, hushed", "図書館の中は＿＿と静まり返っている。", "Inside the library, everything is dead silent.", "がやがや", "しんと = eerie or deep stillness."),
    m("mim_47", MimeticKind::Giongo, JlptLevel::N2, "がやがや", "noisy chatter of a crowd", "会場は開場前から＿＿騒がしかった。", "The venue buzzed noisily even before doors opened.", "しん", "がやがや = overlapping voices of a crowd."),
    m("mim_48", MimeticKind::Giseigo, JlptLevel::N2, "ぺちゃくちゃ", "chattering nonstop", "後ろの席で＿＿しゃべっている。", "They are chattering away in the seat behind.", "ぽつぽつ", "ぺちゃくちゃ = trivial, incessant talking."),
    m("mim_49", MimeticKind::Giseigo, JlptLevel::N2, "ひそひそ", "whispering secretly", "角で二人が＿＿話している。", "Two people are whispering in the corner.", "がみがみ", "ひそひそ = hushed secretive speech."),
    m("mim_50", MimeticKind::Giseigo, JlptLevel::N2, "がみがみ", "nagging/scolding harshly", "朝から上司に＿＿怒られた。", "My boss scolded me sharply since morning.", "ひそひそ", "がみがみ = loud, nagging scolding."),
    m("mim_51", MimeticKind::Gitaigo, JlptLevel::N2, "くっきり", "sharply outlined, vivid", "雪のあと、富士山が＿＿見えた。", "After the snow, Mt. Fuji stood out crisply.", "ぼんやり", "くっきり = crisp contrast and clear edges."),
    m("mim_52", MimeticKind::Gitaigo, JlptLevel::N2, "すいすい", "gliding smoothly / effortlessly", "彼は難しい問題を＿＿解いていく。", "He solves difficult problems smoothly and effortlessly.", "ぎこちなく", "すいすい = swift, unimpeded progress or swimming."),
    m("mim_53", MimeticKind::Gitaigo, JlptLevel::N2, "ぎりっと", "tightly/firmly strained", "時間と予算を＿＿まで詰めた。", "We tightened the schedule and budget to the limit.", "ゆるゆる", "ぎりっと = pulled taut or strictly minimal (compare ぎりぎり)."),
    m("mim_54", MimeticKind::Gitaigo, JlptLevel::N2, "ころっと", "suddenly reversing/forgetting", "彼の態度が急に＿＿変わった。", "His attitude suddenly flipped completely.", "じわじわ", "ころっと = abrupt effortless shift."),
    m("mim_55", MimeticKind::Gitaigo, JlptLevel::N2, "じわじわ", "gradually, steadily creeping", "対策の効果が＿＿表れてきた。", "The measure's effect is gradually showing up.", "さっと", "じわじわ = slow persistent spread or buildup."),
    m("mim_56", MimeticKind::Gitaigo, JlptLevel::N2, "さっと", "swiftly, in one quick motion", "資料に＿＿目を通しておいた。", "I quickly skimmed through the document.", "だらだら", "さっと = crisp, brisk single motion."),
    m("mim_57", MimeticKind::Gitaigo, JlptLevel::N2, "だらだら", "dragging on lazily / trickling", "会議が＿＿続いて結論が出ない。", "The meeting drags on without reaching a conclusion.", "てきぱき", "だらだら = sluggish, endless, undisciplined."),
    m("mim_58", MimeticKind::Gitaigo, JlptLevel::N2, "てきぱき", "briskly and efficiently", "担当者は注文を＿＿処理した。", "The staff member handled the orders briskly.", "だらだら", "てきぱき = crisp, capable efficiency."),
    m("mim_59", MimeticKind::Gitaigo, JlptLevel::N2, "めきめき", "improving rapidly", "留学してから会話力が＿＿伸びた。", "Since studying abroad, my speaking improved rapidly.", "じりじり", "めきめき = visibly rapid growth in ability."),
    m("mim_60", MimeticKind::Gijougo, JlptLevel::N2, "もやもや", "uneasy, unsettled haze", "言いたいことが言えず心が＿＿する。", "Unable to say what I wanted, I feel unsettled.", "すっきり", "もやもや = lingering vague frustration or doubt."),
    m("mim_61", MimeticKind::Gijougo, JlptLevel::N2, "おどおど", "timidly, nervously cowering", "初めての面接で＿＿してしまった。", "I acted timid and nervous at my first interview.", "堂々", "おどおど = fearful, hesitant body language."),
    m("mim_62", MimeticKind::Gijougo, JlptLevel::N2, "ひやっと", "sudden chill of alarm", "車が飛び出して＿＿した。", "A car darted out and gave me a sudden fright.", "ほっと", "ひやっと = brief cold spike of danger or dread."),
    m("mim_63", MimeticKind::Gijougo, JlptLevel::N2, "ずきずき", "throbbing painfully", "昨日のけががまだ＿＿痛む。", "Yesterday's injury is still throbbing with pain.", "ぴりぴり", "ずきずき = deep pulsing ache (headache, toothache, wound)."),
    m("mim_64", MimeticKind::Gijougo, JlptLevel::N2, "びくびく", "anxiously fearing", "失敗を恐れて＿＿働くのはよくない。", "Working in constant fear of mistakes is unhealthy.", "わくわく", "びくびく = jittery apprehension."),

    // --- N1 (20) ---
    m("mim_65", MimeticKind::Giongo, JlptLevel::N1, "ぎしぎし", "creaking under strain", "古い木造の階段が＿＿鳴った。", "The old wooden stairs creaked loudly.", "すーっ", "ぎしぎし = taut friction sound of wood, beds, or packed crowds."),
    m("mim_66", MimeticKind::Giongo, JlptLevel::N1, "ざわっと", "stirring with a sudden murmur", "客席が＿＿揺れ始めた。", "The audience began to stir with a murmur.", "しーん", "ざわっと = sudden stirring/murmuring of a crowd."),
    m("mim_67", MimeticKind::Giongo, JlptLevel::N1, "轟々と", "roaring thunderously", "滝の水が＿＿流れ落ちる。", "The waterfall plunges down with a thunderous roar.", "さらさら", "轟々と (ごうごうと) = booming rumble of waterfalls or turbines."),
    m("mim_68", MimeticKind::Giseigo, JlptLevel::N1, "たじたじ", "overwhelmed, backing down", "鋭い質問に大臣も＿＿となった。", "Even the minister was rattled by the sharp question.", "すらすら", "たじたじ = faltering under intense pressure or debate."),
    m("mim_69", MimeticKind::Giseigo, JlptLevel::N1, "べらべら", "rattling off recklessly/nonstop", "彼は言い訳を＿＿しゃべり続けた。", "He kept rattling off excuses nonstop.", "ぶつぶつ", "べらべら = talking incessantly or indiscreetly."),
    m("mim_70", MimeticKind::Gitaigo, JlptLevel::N1, "うやむや", "left vague, swept aside", "責任の所在が＿＿にされた。", "Where responsibility lay was left vague.", "明確", "うやむや = deliberately obscured or unresolved."),
    m("mim_71", MimeticKind::Gitaigo, JlptLevel::N1, "がっちり", "solidly built, tightly locked", "基礎を＿＿固めてから応用に進む。", "Build a rock-solid foundation before advancing.", "ぐらぐら", "がっちり = sturdy, firm, well-knit."),
    m("mim_72", MimeticKind::Gitaigo, JlptLevel::N1, "こつこつ", "steadily, diligently bit by bit", "毎日＿＿努力を積み重ねた。", "They built up steady effort day by day.", "いっきに", "こつこつ = patient, methodical persistence."),
    m("mim_73", MimeticKind::Gitaigo, JlptLevel::N1, "じりじり", "inching impatiently / scorching", "締め切りが＿＿迫っている。", "The deadline is steadily closing in.", "めきめき", "じりじり = slow relentless tension or blazing heat."),
    m("mim_74", MimeticKind::Gitaigo, JlptLevel::N1, "ちまちま", "fussy, petty, tiny-scale", "＿＿した修正に時間をかけすぎている。", "We spend too much time on tiny, nitpicking edits.", "おおらか", "ちまちま = overly small, cramped, or nitpicky."),
    m("mim_75", MimeticKind::Gitaigo, JlptLevel::N1, "のらりくらり", "evasively, dodging commitments", "彼は回答を＿＿とかわし続けた。", "He kept dodging the answer evasively.", "きっぱり", "のらりくらり = slippery, noncommittal evasion."),
    m("mim_76", MimeticKind::Gitaigo, JlptLevel::N1, "きっぱり", "flatly, decisively, firmly", "無理な提案は＿＿断るべきだ。", "Unreasonable proposals should be firmly refused.", "のらりくらり", "きっぱり = clean, resolute refusal or cutoff."),
    m("mim_77", MimeticKind::Gitaigo, JlptLevel::N1, "まざまざ", "vividly, painfully clear", "当時の光景が＿＿とよみがえる。", "The scene from that time comes back vividly.", "ぼんやり", "まざまざと = stark, unmistakable vividness."),
    m("mim_78", MimeticKind::Gitaigo, JlptLevel::N1, "しぶしぶ", "reluctantly, grudgingly", "反対していたが＿＿同意した。", "Though opposed, they reluctantly agreed.", "快く", "しぶしぶ = giving in unwillingly."),
    m("mim_79", MimeticKind::Gitaigo, JlptLevel::N1, "粛々と", "solemnly and orderly", "式典は予定どおり＿＿進められた。", "The ceremony proceeded solemnly on schedule.", "ばたばた", "粛々と (しゅくしゅくと) = dignified, disciplined calm."),
    m("mim_80", MimeticKind::Gijougo, JlptLevel::N1, "辟易", "fed up, weary of", "長い言い訳にすっかり＿＿した。", "I became thoroughly fed up with the long excuses.", "熱中", "辟易 (へきえき) = worn out by annoyance or tedium."),
    m("mim_81", MimeticKind::Gijougo, JlptLevel::N1, "しみじみ", "deeply, heartfelt, keenly", "支えのありがたさを＿＿感じた。", "I felt deeply grateful for the support.", "あっさり", "しみじみ = quiet, penetrating emotional realization."),
    m("mim_82", MimeticKind::Gijougo, JlptLevel::N1, "むしゃくしゃ", "frustrated, agitated inside", "うまくいかず一日中＿＿していた。", "Things didn't go well and I felt agitated all day.", "のんびり", "むしゃくしゃ = pent-up cranky irritability."),
    m("mim_83", MimeticKind::Gijougo, JlptLevel::N1, "やきもき", "fretting, worrying anxiously", "連絡が来ず親は＿＿していた。", "With no word back, the parents were fretting.", "ほっと", "やきもき = restless anxiety over an outcome."),
    m("mim_84", MimeticKind::Gijougo, JlptLevel::N1, "うっとり", "entranced, enchanted", "美しい演奏に＿＿聴き入った。", "I listened entranced to the gorgeous performance.", "げんなり", "うっとり = dreamily absorbed in beauty or music."),
];

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Builds a deterministic, JLPT-scoped 4-choice onomatopoeia/mimetic drill set.
/// N5 learners safely receive the foundational N4 set (`max_level.max(JlptLevel::N4)`).
/// Silently prioritizes weaker mimetic categories from `AdaptiveProfile.conjugation_weakness`.
pub fn build_mimetic_drill_adaptive(
    max_level: JlptLevel,
    seed: u64,
    count: usize,
    weakness: &BTreeMap<String, u32>,
) -> Vec<MimeticPrompt> {
    if count == 0 {
        return Vec::new();
    }
    let effective_max = if max_level == JlptLevel::N5 {
        JlptLevel::N4
    } else {
        max_level
    };
    let mut rng = seed ^ 0x3C6E_F372_FE94_F82B;
    let pool: Vec<&MimeticEntry> = MIMETIC_BANK
        .iter()
        .filter(|e| e.level <= effective_max)
        .collect();
    if pool.is_empty() {
        return Vec::new();
    }

    let mut ranked: Vec<(u32, u64, &MimeticEntry)> = pool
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
            let mut opts: Vec<String> = Vec::with_capacity(4);
            opts.push(e.word.to_string());
            if e.near_miss != e.word {
                opts.push(e.near_miss.to_string());
            }
            // Pull 2 additional distinct distractors, favoring same-kind peers first.
            let mut peer_indices: Vec<usize> = (0..pool.len()).collect();
            for i in (1..peer_indices.len()).rev() {
                let j = (splitmix64(&mut rng) as usize) % (i + 1);
                peer_indices.swap(i, j);
            }
            for &pi in &peer_indices {
                if opts.len() >= 4 {
                    break;
                }
                let cand = pool[pi];
                if cand.kind == e.kind && !opts.iter().any(|o| o == cand.word) {
                    opts.push(cand.word.to_string());
                }
            }
            for &pi in &peer_indices {
                if opts.len() >= 4 {
                    break;
                }
                let cand = pool[pi];
                if !opts.iter().any(|o| o == cand.word) {
                    opts.push(cand.word.to_string());
                }
            }
            // Shuffle 4 options and track the correct index.
            let mut order = [0usize, 1, 2, 3];
            for i in (1..4).rev() {
                let j = (splitmix64(&mut rng) as usize) % (i + 1);
                order.swap(i, j);
            }
            let choices = [
                opts[order[0]].clone(),
                opts[order[1]].clone(),
                opts[order[2]].clone(),
                opts[order[3]].clone(),
            ];
            let correct_index = order.iter().position(|&k| k == 0).unwrap_or(0);
            MimeticPrompt {
                id: e.id,
                kind: e.kind,
                level: e.level,
                stage: level_to_stage(e.level),
                cloze_jp: e.cloze_jp,
                cloze_en: e.cloze_en,
                choices,
                correct_index,
                expected: e.word,
                meaning: e.meaning,
                note: e.note,
            }
        })
        .collect()
}
