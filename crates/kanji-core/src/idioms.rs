//! Pure-Rust offline JLPT N4–N1 Japanese idioms (`慣用句`) and four-character
//! compounds (`四字熟語`) contextual cloze drills. Originally authored under Apache-2.0.

use crate::model::{CurriculumStage, JlptLevel};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum IdiomKind {
    /// Body-part and figurative set expressions (`慣用句`).
    Kanyouku,
    /// Four-character idiomatic compounds (`四字熟語`).
    Yojijukugo,
}

impl IdiomKind {
    pub fn label(self) -> &'static str {
        match self {
            IdiomKind::Kanyouku => "慣用句",
            IdiomKind::Yojijukugo => "四字熟語",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            IdiomKind::Kanyouku => "idiom_kanyouku",
            IdiomKind::Yojijukugo => "idiom_yojijukugo",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IdiomEntry {
    pub id: &'static str,
    pub kind: IdiomKind,
    pub level: JlptLevel,
    pub expression: &'static str,
    pub reading: &'static str,
    pub meaning: &'static str,
    pub cloze_jp: &'static str,
    pub cloze_en: &'static str,
    pub near_miss: &'static str,
    pub note: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct IdiomPrompt {
    pub id: &'static str,
    pub kind: IdiomKind,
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

impl IdiomPrompt {
    pub fn matches_choice(&self, index: usize) -> bool {
        index == self.correct_index
    }
}

#[allow(clippy::too_many_arguments)]
const fn idm(
    id: &'static str,
    kind: IdiomKind,
    level: JlptLevel,
    expression: &'static str,
    reading: &'static str,
    meaning: &'static str,
    cloze_jp: &'static str,
    cloze_en: &'static str,
    near_miss: &'static str,
    note: &'static str,
) -> IdiomEntry {
    IdiomEntry {
        id,
        kind,
        level,
        expression,
        reading,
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

/// Originally authored Apache-2.0 bank of 112 JLPT N4–N1 idioms (66 慣用句 + 46 四字熟語).
pub const IDIOM_BANK: &[IdiomEntry] = &[
    // --- N4 Kanyouku (12) ---
    idm("kan_01", IdiomKind::Kanyouku, JlptLevel::N4, "気がつく", "きがつく", "notice, realize", "落とし物にすぐ＿＿。", "I immediately noticed the dropped item.", "気が合う", "気がつく = notice or become aware; 気が合う = get along well."),
    idm("kan_02", IdiomKind::Kanyouku, JlptLevel::N4, "気が合う", "きがあう", "get along well, click", "あの二人とはとても＿＿。", "Those two get along really well.", "気がつく", "気が合う = share compatible temperaments."),
    idm("kan_03", IdiomKind::Kanyouku, JlptLevel::N4, "気にする", "きにする", "worry about, mind", "小さなミスをあまり＿＿な。", "Don't worry too much about small mistakes.", "気になる", "気にする = actively fret (transitive attitude); 気になる = weigh on one's mind."),
    idm("kan_04", IdiomKind::Kanyouku, JlptLevel::N4, "気になる", "きになる", "weigh on one's mind, feel curious", "あしたの天気が＿＿。", "Tomorrow's weather is on my mind.", "気にする", "気になる = spontaneously catches attention or worries you."),
    idm("kan_05", IdiomKind::Kanyouku, JlptLevel::N4, "目が回る", "めがまわる", "be dizzy / overwhelmingly busy", "年末は仕事が多くて＿＿。", "Year-end has so much work my head is spinning.", "目が覚める", "目が回る = feel dizzy or frantic with busyness."),
    idm("kan_06", IdiomKind::Kanyouku, JlptLevel::N4, "手が離せない", "てがはなせない", "be too tied up to step away", "今料理中で＿＿。", "I am cooking right now and can't spare a hand.", "手が届く", "手が離せない = unable to interrupt the task in hand."),
    idm("kan_07", IdiomKind::Kanyouku, JlptLevel::N4, "顔が広い", "かおがひろい", "well-connected, knows many people", "部長はどの業界にも＿＿。", "The manager is well-connected across every industry.", "顔が立つ", "顔が広い = wide social network."),
    idm("kan_08", IdiomKind::Kanyouku, JlptLevel::N4, "口が堅い", "くちがかたい", "tight-lipped, keeps secrets", "彼女は＿＿から相談しやすい。", "She keeps secrets well, so it's easy to confide in her.", "口が軽い", "口が堅い = discreet; 口が軽い = gossipy/indiscreet."),
    idm("kan_09", IdiomKind::Kanyouku, JlptLevel::N4, "口が軽い", "くちがかるい", "talkative, bad at keeping secrets", "彼は＿＿から秘密は話さないほうがいい。", "He blabs easily, so better not tell him secrets.", "口が堅い", "口が軽い = prone to spilling secrets."),
    idm("kan_10", IdiomKind::Kanyouku, JlptLevel::N4, "腹が立つ", "はらがたつ", "get angry, be irritated", "約束を破られて＿＿。", "I got angry when the promise was broken.", "腹が減る", "腹が立つ = literally stomach rises -> anger."),
    idm("kan_11", IdiomKind::Kanyouku, JlptLevel::N4, "頭がいい", "あたまがいい", "smart, sharp-minded", "姉は計算が早くて＿＿。", "My older sister calculates fast and is sharp.", "頭が固い", "頭がいい = quick, intelligent."),
    idm("kan_12", IdiomKind::Kanyouku, JlptLevel::N4, "頭が固い", "あたまがかたい", "inflexible, stubborn-minded", "彼は考え方が＿＿から説得しにくい。", "His thinking is rigid, so he's hard to persuade.", "頭がいい", "頭が固い = unwilling to adapt ideas."),

    // --- N3 Kanyouku (12) ---
    idm("kan_13", IdiomKind::Kanyouku, JlptLevel::N3, "目を通す", "めをとおす", "skim / glance through", "会議前に資料に＿＿おいてください。", "Please look over the handout before the meeting.", "目が高い", "目を通す = read through lightly to grasp content."),
    idm("kan_14", IdiomKind::Kanyouku, JlptLevel::N3, "耳が痛い", "みみがいたい", "hate to hear (painful truth)", "先生の注意は正論だけに＿＿。", "The teacher's warning hits home because it's true.", "耳にする", "耳が痛い = uncomfortable to hear because it exposes one's flaw."),
    idm("kan_15", IdiomKind::Kanyouku, JlptLevel::N3, "手を入れる", "てをいれる", "revise, touch up, fix", "原稿にもう少し＿＿必要がある。", "We need to polish the draft a bit more.", "手を引く", "手を入れる = make adjustments or repairs."),
    idm("kan_16", IdiomKind::Kanyouku, JlptLevel::N3, "手を引く", "てをひく", "withdraw from, wash one's hands of", "採算が合わず、その事業から＿＿ことにした。", "Unprofitable, we decided to pull out of that venture.", "手を入れる", "手を引く = exit involvement in a project or affair."),
    idm("kan_17", IdiomKind::Kanyouku, JlptLevel::N3, "首を長くする", "くびをながくする", "eagerly await", "夏休みが来るのを＿＿待っている。", "I am eagerly awaiting summer vacation.", "首をひねる", "首を長くする = crane one's neck in anticipation."),
    idm("kan_18", IdiomKind::Kanyouku, JlptLevel::N3, "首をひねる", "くびをひねる", "tilt one's head in doubt", "妙な数字を見て担当者は＿＿。", "Seeing the odd figure, the staff member puzzled over it.", "首を長くする", "首をひねる = express confusion or skepticism."),
    idm("kan_19", IdiomKind::Kanyouku, JlptLevel::N3, "足を運ぶ", "あしをはこぶ", "make the trip to visit", "遠いところまで＿＿いただき感謝します。", "Thank you for making the trip from so far.", "足を引っ張る", "足を運ぶ = politely describe going somewhere in person."),
    idm("kan_20", IdiomKind::Kanyouku, JlptLevel::N3, "足を引っ張る", "あしをひっぱる", "hold someone back, hinder", "準備不足でみんなの＿＿わけにはいかない。", "I can't drag everyone down through poor prep.", "足を運ぶ", "足を引っ張る = obstruct a group's or teammate's progress."),
    idm("kan_21", IdiomKind::Kanyouku, JlptLevel::N3, "鼻が高い", "はながたかい", "proud (in a good way)", "後輩の受賞を聞いて私まで＿＿。", "Hearing my junior won an award made me proud too.", "鼻につく", "鼻が高い = feel honored/proud; 鼻につく = irritatingly showy."),
    idm("kan_22", IdiomKind::Kanyouku, JlptLevel::N3, "腰が重い", "こしがおもい", "slow/reluctant to get started", "彼は＿＿が、始めれば丁寧だ。", "He's slow to start, though thorough once begun.", "腰が低い", "腰が重い = reluctant to act; 腰が低い = humble."),
    idm("kan_23", IdiomKind::Kanyouku, JlptLevel::N3, "腰が低い", "こしがひくい", "humble, unassuming, polite", "有名な監督なのにとても＿＿方だ。", "Despite being a famous director, he is very humble.", "腰が重い", "腰が低い = polite and modest toward everyone."),
    idm("kan_24", IdiomKind::Kanyouku, JlptLevel::N3, "気を遣う", "きをつかう", "be considerate / walk on eggshells", "初対面の相手に＿＿疲れてしまった。", "I got tired trying to be considerate toward new acquaintances.", "気が利く", "気を遣う = expend mental care for others' comfort."),

    // --- N3 Yojijukugo (8) ---
    idm("yoj_01", IdiomKind::Yojijukugo, JlptLevel::N3, "一石二鳥", "いっせきにちょう", "two birds with one stone", "徒歩通勤は運動にも節約にもなり＿＿だ。", "Walking to work is exercise and saves money—two birds with one stone.", "一朝一夕", "一石二鳥 = achieving two gains with one single action."),
    idm("yoj_02", IdiomKind::Yojijukugo, JlptLevel::N3, "一生懸命", "いっしょうけんめい", "with all one's might", "合格を目指して＿＿勉強した。", "I studied with all my might aiming to pass.", "一心不乱", "一生懸命 = putting full effort into a task."),
    idm("yoj_03", IdiomKind::Yojijukugo, JlptLevel::N3, "十人十色", "じゅうにんといろ", "to each their own", "音楽の好みは＿＿である。", "Tastes in music differ from person to person.", "千差万別", "十人十色 = ten people, ten colors -> varied preferences."),
    idm("yoj_04", IdiomKind::Yojijukugo, JlptLevel::N3, "一日千秋", "いちじつせんしゅう", "waiting impatiently (a day feels like ages)", "結果発表を＿＿の思いで待っている。", "I wait for the results as if each day were a thousand autumns.", "一石二鳥", "一日千秋 = intense longing while waiting."),
    idm("yoj_05", IdiomKind::Yojijukugo, JlptLevel::N3, "半信半疑", "はんしんはんぎ", "half in doubt, skeptical", "突然の吉報に最初は＿＿だった。", "At the sudden good news, I was half-believing, half-doubting.", "疑心暗鬼", "半信半疑 = torn evenly between belief and skepticism."),
    idm("yoj_06", IdiomKind::Yojijukugo, JlptLevel::N3, "試行錯誤", "しこうさくご", "trial and error", "何度も＿＿を重ねて完成させた。", "We finished it after repeating trial and error many times.", "悪戦苦闘", "試行錯誤 = iteratively testing and refining solutions."),
    idm("yoj_07", IdiomKind::Yojijukugo, JlptLevel::N3, "自業自得", "じごうじとく", "reaping what one sows", "準備を怠って落ちたのは＿＿だ。", "Failing after skipping prep is your own doing.", "因果応報", "自業自得 = facing consequences of one's own acts."),
    idm("yoj_08", IdiomKind::Yojijukugo, JlptLevel::N3, "臨機応変", "りんきおうへん", "adapting flexibly on the spot", "現場では＿＿な判断が求められる。", "On site, flexible play-it-by-ear judgment is required.", "右往左往", "臨機応変 = adjusting gracefully to shifting conditions."),

    // --- N2 Kanyouku (12) ---
    idm("kan_25", IdiomKind::Kanyouku, JlptLevel::N2, "肩を持つ", "かたをもつ", "take someone's side", "公正な審判は片方の＿＿べきではない。", "A fair referee should not take one side.", "肩を並べる", "肩を持つ = favor or defend someone; 肩を並べる = stand as equals."),
    idm("kan_26", IdiomKind::Kanyouku, JlptLevel::N2, "肩を並べる", "かたをならべる", "rank equal with", "新興企業が老舗と＿＿まで成長した。", "The startup grew to stand shoulder to shoulder with veteran firms.", "肩を持つ", "肩を並べる = match someone's level or standing."),
    idm("kan_27", IdiomKind::Kanyouku, JlptLevel::N2, "骨が折れる", "ほねがおれる", "be strenuous, take great effort", "この翻訳作業はなかなか＿＿。", "This translation task takes real effort.", "骨を折る", "骨が折れる = intransitive (the task is hard); 骨を折る = make effort."),
    idm("kan_28", IdiomKind::Kanyouku, JlptLevel::N2, "歯が立たない", "はがたたない", "be completely outmatched", "プロの速度には全く＿＿。", "Against a pro's speed, I stand no chance.", "歯を食いしばる", "歯が立たない = too tough to bite into -> totally outclassed."),
    idm("kan_29", IdiomKind::Kanyouku, JlptLevel::N2, "腹を割る", "はらをわる", "speak candidly / heart-to-heart", "今日は＿＿話しましょう。", "Let's speak completely openly today.", "腹を決める", "腹を割る = reveal honest feelings; 腹を決める = resolve firmly."),
    idm("kan_30", IdiomKind::Kanyouku, JlptLevel::N2, "腹を決める", "はらをきめる", "make up one's mind firmly", "転職するなら早く＿＿ほうがいい。", "If changing jobs, better resolve firmly soon.", "腹を割る", "腹を決める = commit decisively with no turning back."),
    idm("kan_31", IdiomKind::Kanyouku, JlptLevel::N2, "気が置けない", "きがおけない", "easy to be around (close friends)", "彼とは何でも話せる＿＿仲だ。", "We are close friends who can speak freely without awkwardness.", "気が重い", "気が置けない = NO need to be guarded (often misunderstood as the opposite!)."),
    idm("kan_32", IdiomKind::Kanyouku, JlptLevel::N2, "気が利く", "きがきく", "attentive, tactful, resourceful", "新人なのにとても＿＿対応だった。", "Even as a newcomer, their response was very thoughtful.", "気が早い", "気が利く = noticing needs before being asked."),
    idm("kan_33", IdiomKind::Kanyouku, JlptLevel::N2, "手を焼く", "てをやく", "have one's hands full with", "複雑な不具合に開発陣も＿＿いる。", "Even the dev team is struggling hard with the complex bug.", "手を打つ", "手を焼く = struggle to handle something troublesome."),
    idm("kan_34", IdiomKind::Kanyouku, JlptLevel::N2, "手を打つ", "てをうつ", "take preventive measures", "問題が大きくなる前に早く＿＿必要がある。", "We need to take action before the issue grows bigger.", "手を焼く", "手を打つ = apply a timely countermeasure."),
    idm("kan_35", IdiomKind::Kanyouku, JlptLevel::N2, "耳を貸す", "みみをかす", "lend an ear, heed advice", "周囲の助言にも少しは＿＿ほしい。", "I want you to at least listen to advice around you.", "耳を疑う", "耳を貸す = be willing to listen and consider."),
    idm("kan_36", IdiomKind::Kanyouku, JlptLevel::N2, "目が高い", "めがたかい", "have a discerning eye", "この器を選ぶとは＿＿ですね。", "Choosing this ceramic shows you have a sharp eye.", "目を引く", "目が高い = good judgment for quality or value."),

    // --- N2 Yojijukugo (12) ---
    idm("yoj_09", IdiomKind::Yojijukugo, JlptLevel::N2, "一朝一夕", "いっちょういっせき", "overnight, in a short span", "真の信頼関係は＿＿には築けない。", "True trust cannot be built overnight.", "一石二鳥", "一朝一夕 = literally one morning, one evening (used with negatives)."),
    idm("yoj_10", IdiomKind::Yojijukugo, JlptLevel::N2, "悪戦苦闘", "あくせんくとう", "desperate struggle against odds", "新しいソフトの設定に＿＿した。", "I struggled hard trying to configure the new software.", "試行錯誤", "悪戦苦闘 = fighting fiercely against hard obstacles."),
    idm("yoj_11", IdiomKind::Yojijukugo, JlptLevel::N2, "右往左往", "うおうさおう", "running around in panic", "突然の警報で人々が＿＿した。", "People milled about in confusion at the sudden alarm.", "臨機応変", "右往左往 = scurrying right and left in confusion."),
    idm("yoj_12", IdiomKind::Yojijukugo, JlptLevel::N2, "一進一退", "いっしんいったい", "two steps forward, two steps back", "交渉は＿＿の状態が続いている。", "Negotiations remain locked in back-and-forth stalemate.", "日進月歩", "一進一退 = advancing and retreating with little net change."),
    idm("yoj_13", IdiomKind::Yojijukugo, JlptLevel::N2, "日進月歩", "にっしんげっぽ", "rapid continuous progress", "医療技術は＿＿の勢いで発展している。", "Medical technology advances at a rapid, nonstop pace.", "一進一退", "日進月歩 = steady progress every day and month."),
    idm("yoj_14", IdiomKind::Yojijukugo, JlptLevel::N2, "以心伝心", "いしんでんしん", "tacit mutual understanding", "長年組んだ二人には＿＿の呼吸がある。", "The longtime duo shares unspoken understanding.", "異口同音", "以心伝心 = heart-to-heart communication without words."),
    idm("yoj_15", IdiomKind::Yojijukugo, JlptLevel::N2, "四面楚歌", "しめんそか", "surrounded by enemies / isolated", "反対派に囲まれて＿＿に陥った。", "Surrounded by opponents, they fell into complete isolation.", "孤軍奮闘", "四面楚歌 = isolated with no allies on any side."),
    idm("yoj_16", IdiomKind::Yojijukugo, JlptLevel::N2, "孤軍奮闘", "こぐんふんとう", "fighting bravely alone", "人手不足の現場で彼が＿＿した。", "At the understaffed site, he fought on bravely alone.", "四面楚歌", "孤軍奮闘 = putting up a solo heroic effort."),
    idm("yoj_17", IdiomKind::Yojijukugo, JlptLevel::N2, "千差万別", "せんさばんべつ", "endlessly diverse", "生活習慣は国によって＿＿だ。", "Lifestyle habits vary endlessly across countries.", "十人十色", "千差万別 = thousands of differences, myriad distinctions."),
    idm("yoj_18", IdiomKind::Yojijukugo, JlptLevel::N2, "適材適所", "てきざいてきしょ", "the right person in the right role", "＿＿の配置で生産性が上がった。", "Assigning the right people to the right roles raised productivity.", "画竜点睛", "適材適所 = matching talent carefully to task."),
    idm("yoj_19", IdiomKind::Yojijukugo, JlptLevel::N2, "起死回生", "きしかいせい", "miraculous comeback", "最後の攻めで＿＿の逆転を果たした。", "With a final push, they pulled off a dramatic comeback.", "満身創痍", "起死回生 = reviving from near-defeat."),
    idm("yoj_20", IdiomKind::Yojijukugo, JlptLevel::N2, "危機一髪", "ききいっぱつ", "close call, hair's breadth", "＿＿のところで事故を避けられた。", "I avoided the accident by a hair's breadth.", "油断大敵", "危機一髪 = a single hair away from disaster."),

    // --- N1 Kanyouku (12) ---
    idm("kan_37", IdiomKind::Kanyouku, JlptLevel::N1, "目がない", "めがない", "be crazy about, have a weakness for", "彼は甘い和菓子に＿＿。", "He has a total weakness for sweet Japanese confections.", "目が高い", "目がない = love something so much you lose objectivity."),
    idm("kan_38", IdiomKind::Kanyouku, JlptLevel::N1, "舌を巻く", "したをまく", "be amazed, marvel at", "若手の見事な演奏に観客が＿＿。", "The audience marveled at the young performer's mastery.", "舌打ちする", "舌を巻く = speechless admiration; 舌打ち = tutting annoyance."),
    idm("kan_39", IdiomKind::Kanyouku, JlptLevel::N1, "肝に銘じる", "きもにめいじる", "engrave on one's heart", "今回の教訓を深く＿＿。", "I will carve this lesson deeply into my memory.", "肝を冷やす", "肝に銘じる = take solemnly to heart; 肝を冷やす = get a huge fright."),
    idm("kan_40", IdiomKind::Kanyouku, JlptLevel::N1, "肝を冷やす", "きもをひやす", "get a terrible scare", "車が急に飛び出して＿＿。", "A car suddenly darted out and chilled my blood.", "肝に銘じる", "肝を冷やす = shiver with sudden fright."),
    idm("kan_41", IdiomKind::Kanyouku, JlptLevel::N1, "眉をひそめる", "まゆをひそめる", "frown in disapproval", "非常識な発言に周囲が＿＿。", "Those around frowned in disapproval at the tactless remark.", "目を細める", "眉をひそめる = knit brows critically; 目を細める = smile fondly."),
    idm("kan_42", IdiomKind::Kanyouku, JlptLevel::N1, "目を細める", "めをほそめる", "squint fondly / beam with affection", "孫の成長を見て祖父は＿＿。", "Seeing his grandchild grow, grandfather beamed fondly.", "眉をひそめる", "目を細める = look upon gently with joy."),
    idm("kan_43", IdiomKind::Kanyouku, JlptLevel::N1, "胸がすく", "むねがすく", "feel deeply satisfied/vindicated", "鋭い反論が決まって＿＿思いだ。", "The sharp rebuttal landed cleanly—such a satisfying feeling.", "胸が痛む", "胸がすく = refreshing relief or triumph."),
    idm("kan_44", IdiomKind::Kanyouku, JlptLevel::N1, "爪を隠す", "つめをかくす", "hide one's true ability", "普段は静かだが能ある鷹は＿＿。", "Quiet normally, a skilled hawk hides its talons.", "尻尾を出す", "爪を隠す = conceal strength until needed."),
    idm("kan_45", IdiomKind::Kanyouku, JlptLevel::N1, "足元を見る", "あしもとをみる", "exploit someone's weak spot", "急いでいる客の＿＿高値をふっかける。", "They exploit hurried customers' desperation to overcharge.", "足並みを揃える", "足元を見る = take advantage of vulnerability."),
    idm("kan_46", IdiomKind::Kanyouku, JlptLevel::N1, "釘を刺す", "くぎをさす", "give a firm warning in advance", "遅刻しないよう事前に＿＿おいた。", "I gave a firm reminder beforehand not to be late.", "油を売る", "釘を刺す = nail down a commitment or caution early."),
    idm("kan_47", IdiomKind::Kanyouku, JlptLevel::N1, "油を売る", "あぶらをうる", "slacking off, chatting idly", "業務中に廊下で＿＿のはまずい。", "Idling and chatting in the hall during work is unwise.", "釘を刺す", "油を売る = waste work time socializing."),
    idm("kan_48", IdiomKind::Kanyouku, JlptLevel::N1, "白羽の矢が立つ", "しらはのやがたつ", "be singled out / chosen", "新しい責任者として彼女に＿＿。", "She was singled out to serve as the new lead.", "白紙に戻す", "白羽の矢が立つ = selected from many candidates."),

    // --- N1 Yojijukugo (12) ---
    idm("yoj_21", IdiomKind::Yojijukugo, JlptLevel::N1, "画竜点睛", "がりょうてんせい", "the crucial finishing touch", "最後の演出がまさに＿＿となった。", "The final staging became the crucial finishing touch.", "蛇足", "画竜点睛 = painting the dragon's eyes to bring it to life."),
    idm("yoj_22", IdiomKind::Yojijukugo, JlptLevel::N1, "朝令暮改", "ちょうれいぼかい", "constantly flipping orders/policies", "＿＿の対応では現場が混乱する。", "Constantly reversing directives confuses the front lines.", "首尾一貫", "朝令暮改 = issue at dawn, amend at dusk."),
    idm("yoj_23", IdiomKind::Yojijukugo, JlptLevel::N1, "首尾一貫", "しゅびいっかん", "consistent from start to finish", "彼の主張は＿＿して説得力がある。", "His argument stays consistent from beginning to end.", "朝令暮改", "首尾一貫 = head to tail unbroken logic."),
    idm("yoj_24", IdiomKind::Yojijukugo, JlptLevel::N1, "臥薪嘗胆", "がしんしょうたん", "enduring hardship for eventual triumph", "＿＿の末に悲願の優勝を遂げた。", "After years of endurance, they claimed the longed-for title.", "満身創痍", "臥薪嘗胆 = bearing bitter trials to attain a distant goal."),
    idm("yoj_25", IdiomKind::Yojijukugo, JlptLevel::N1, "付和雷同", "ふわらいどう", "blindly following the crowd", "自分の意見を持たず＿＿してはいけない。", "You should not blindly chime in with the majority.", "独立独歩", "付和雷同 = echoing others without independent thought."),
    idm("yoj_26", IdiomKind::Yojijukugo, JlptLevel::N1, "自画自賛", "じがじさん", "blowing one's own horn", "少し＿＿になるが会心の出来だ。", "At risk of self-praise, it turned out splendidly.", "謙虚謹慎", "自画自賛 = praising one's own work."),
    idm("yoj_27", IdiomKind::Yojijukugo, JlptLevel::N1, "温故知新", "おんこちしん", "learning new truths from the past", "古典から現代の課題を照らすのが＿＿だ。", "Illuminating modern issues through classics is learning from the past.", "一朝一夕", "温故知新 = revisiting old wisdom to forge fresh insight."),
    idm("yoj_28", IdiomKind::Yojijukugo, JlptLevel::N1, "疑心暗鬼", "ぎしんあんき", "paranoia breeding imaginary fears", "一度疑うと＿＿に陥りやすい。", "Once suspicious, it's easy to fall into imagining ghosts.", "半信半疑", "疑心暗鬼 = anxious doubt turning shadows into demons."),
    idm("yoj_29", IdiomKind::Yojijukugo, JlptLevel::N1, "五里霧中", "ごりむちゅう", "utterly lost in a fog", "手掛かりがなく調査は＿＿だ。", "Without clues, the inquiry is completely in the dark.", "一目瞭然", "五里霧中 = lost in five leagues of fog."),
    idm("yoj_30", IdiomKind::Yojijukugo, JlptLevel::N1, "一目瞭然", "いちもくりょうぜん", "crystal clear at a single glance", "図にまとめると関係性が＿＿だ。", "Plotted as a diagram, the relationship is plain at a glance.", "五里霧中", "一目瞭然 = instantly unmistakable."),
    idm("yoj_31", IdiomKind::Yojijukugo, JlptLevel::N1, "弱肉強食", "じゃくにくきょうしょく", "survival of the fittest", "自然界は＿＿の厳しい世界だ。", "The natural world is a harsh realm of survival of the fittest.", "共存共栄", "弱肉強食 = the strong prey upon the weak."),
    idm("yoj_32", IdiomKind::Yojijukugo, JlptLevel::N1, "共存共栄", "きょうぞんきょうえい", "coexisting and prospering together", "地域企業との＿＿を目指す。", "We aim to coexist and prosper alongside local firms.", "弱肉強食", "共存共栄 = shared survival and mutual thriving."),
    // --- Wave 8 Kanyouku (+18 -> 66 total) ---
    idm("kan_49", IdiomKind::Kanyouku, JlptLevel::N4, "気が長い", "きがながい", "patient, easygoing", "彼は＿＿から、何度説明しても怒らない。", "He is patient, so he never gets mad even when explaining repeatedly.", "気が短い", "気が長い = tolerant and unhurried; 気が短い = short-tempered."),
    idm("kan_50", IdiomKind::Kanyouku, JlptLevel::N4, "気が短い", "きがみじかい", "short-tempered, impatient", "兄は＿＿ので、待ち時間が嫌いだ。", "My older brother is impatient and hates waiting.", "気が長い", "気が短い = quick to lose patience."),
    idm("kan_51", IdiomKind::Kanyouku, JlptLevel::N4, "頭が下がる", "あたまがさがる", "admire deeply, feel humbled", "毎日のボランティア活動には＿＿。", "I feel deep admiration for their daily volunteer work.", "頭が固い", "頭が下がる = bow one's head in genuine respect."),
    idm("kan_52", IdiomKind::Kanyouku, JlptLevel::N4, "目に入る", "めにはいる", "catch one's eye, come into view", "窓から美しい紅葉が＿＿。", "Beautiful autumn leaves came into view through the window.", "目が高い", "目に入る = enter one's field of sight naturally."),
    idm("kan_53", IdiomKind::Kanyouku, JlptLevel::N3, "手につかない", "てにつかない", "unable to focus on", "結果が気になって仕事が＿＿。", "I am so worried about the results that I can't focus on work.", "手が離せない", "手につかない = distracted and unable to settle into a task."),
    idm("kan_54", IdiomKind::Kanyouku, JlptLevel::N3, "口を挟む", "くちをはさむ", "interrupt, butt into a conversation", "人の話に横から＿＿のは失礼だ。", "It is rude to interrupt other people's conversation.", "口が堅い", "口を挟む = interject uninvited."),
    idm("kan_55", IdiomKind::Kanyouku, JlptLevel::N3, "肩の荷が下りる", "かたのにがおりる", "feel a weight lifted off one's shoulders", "発表が無事に終わり、＿＿。", "With the presentation safely done, a huge weight lifted off my shoulders.", "肩を持つ", "肩の荷が下りる = relief after finishing a heavy responsibility."),
    idm("kan_56", IdiomKind::Kanyouku, JlptLevel::N3, "胸をなでおろす", "むねをなでおろす", "breathe a sigh of relief", "無事の連絡を聞いて＿＿。", "Hearing they were safe, I breathed a sigh of relief.", "胸がすく", "胸をなでおろす = stroke one's chest in relief after worry."),
    idm("kan_57", IdiomKind::Kanyouku, JlptLevel::N3, "顔を出す", "かおをだす", "show up briefly, drop by", "忙しいが、少しだけ会議に＿＿。", "I'm busy, yet I will drop in on the meeting briefly.", "顔が広い", "顔を出す = make a brief personal appearance."),
    idm("kan_58", IdiomKind::Kanyouku, JlptLevel::N2, "足を洗う", "あしをあらう", "quit bad habits / leave a shady life", "彼は不規則な生活から＿＿ことにした。", "He decided to turn away from his unhealthy lifestyle.", "足を運ぶ", "足を洗う = break cleanly with a past wrong or bad habit."),
    idm("kan_59", IdiomKind::Kanyouku, JlptLevel::N2, "水を差す", "みずをさす", "dampen enthusiasm, throw cold water on", "盛り上がる場に＿＿ような発言はやめてほしい。", "Please stop making remarks that throw cold water on the lively mood.", "水に流す", "水を差す = spoil momentum; 水に流す = forgive and forget."),
    idm("kan_60", IdiomKind::Kanyouku, JlptLevel::N2, "根に持つ", "ねにもつ", "hold a grudge", "いつまでも昔の失敗を＿＿べきではない。", "One should not hold a grudge over old mistakes forever.", "肝に銘じる", "根に持つ = harbor lasting resentment privately."),
    idm("kan_61", IdiomKind::Kanyouku, JlptLevel::N2, "鼻にかける", "はなにかける", "boast about, be smug about", "学歴を＿＿態度は好かれない。", "Bragging about one's academic pedigree is unpopular.", "鼻が高い", "鼻にかける = boast arrogantly; 鼻が高い = feel deserved pride."),
    idm("kan_62", IdiomKind::Kanyouku, JlptLevel::N2, "目を丸くする", "めをまるくする", "be wide-eyed in astonishment", "思いがけない朗報に全員が＿＿。", "Everyone opened their eyes wide in astonishment at the good news.", "目を細める", "目を丸くする = gasp in shock/surprise."),
    idm("kan_63", IdiomKind::Kanyouku, JlptLevel::N1, "二の足を踏む", "にのあしをふむ", "hesitate to proceed", "費用の大きさに＿＿企業が多い。", "Many companies hesitate to move forward due to the huge cost.", "足元を見る", "二の足を踏む = stall before taking the next step."),
    idm("kan_64", IdiomKind::Kanyouku, JlptLevel::N1, "さじを投げる", "さじをなげる", "throw in the towel, give up hope", "度重なる失敗に、ついに担当者も＿＿。", "After repeated failures, even the lead finally gave up.", "手を打つ", "さじを投げる = like a doctor tossing the spoon when nothing more helps."),
    idm("kan_65", IdiomKind::Kanyouku, JlptLevel::N1, "拍車をかける", "はくしゃをかける", "spur on, accelerate (often neg.)", "円安が物価高にさらに＿＿いる。", "The weak yen is accelerating rising prices further.", "歯止めをかける", "拍車をかける = apply spurs to speed up a trend."),
    idm("kan_66", IdiomKind::Kanyouku, JlptLevel::N1, "歯止めをかける", "はどめをかける", "put a brake on, check/curb", "過労問題に＿＿ための新規定が導入された。", "New rules were introduced to put a brake on overwork.", "拍車をかける", "歯止めをかける = restrain an escalating problem."),
    // --- Wave 8 Yojijukugo (+14 -> 46 total) ---
    idm("yoj_33", IdiomKind::Yojijukugo, JlptLevel::N3, "油断大敵", "ゆだんたいてき", "carelessness is the greatest foe", "順調なときこそ＿＿だ。", "Precisely when things go smoothly, carelessness is your worst enemy.", "危機一髪", "油断大敵 = never let one's guard down."),
    idm("yoj_34", IdiomKind::Yojijukugo, JlptLevel::N3, "一心不乱", "いっしんふらん", "with single-minded absorption", "試験まで＿＿に机に向かった。", "I sat at my desk with total concentration until the exam.", "一生懸命", "一心不乱 = one heart, undisturbed focus."),
    idm("yoj_35", IdiomKind::Yojijukugo, JlptLevel::N3, "異口同音", "いくどうおん", "unanimously, in one voice", "生徒たちは＿＿に賛成と答えた。", "The students answered in favor with one voice.", "以心伝心", "異口同音 = different mouths, identical voice."),
    idm("yoj_36", IdiomKind::Yojijukugo, JlptLevel::N2, "単刀直入", "たんとうちょくにゅう", "straight to the point, blunt", "前置きをやめて＿＿に結論から話そう。", "Let's skip the preamble and jump straight to the conclusion.", "首尾一貫", "単刀直入 = diving directly in with a single blade."),
    idm("yoj_37", IdiomKind::Yojijukugo, JlptLevel::N2, "本末転倒", "ほんまつてんとう", "putting the cart before the horse", "手段が目的化するのは＿＿だ。", "Treating a tool as the goal itself flips priorities upside down.", "適材適所", "本末転倒 = confusing root (本) and branch (末)."),
    idm("yoj_38", IdiomKind::Yojijukugo, JlptLevel::N2, "支離滅裂", "しりめつれつ", "incoherent, disjointed", "慌てて話したため説明が＿＿になった。", "Speaking in panic turned the explanation incoherent.", "首尾一貫", "支離滅裂 = scattered and falling apart logically."),
    idm("yoj_39", IdiomKind::Yojijukugo, JlptLevel::N2, "前代未聞", "ぜんだいみもん", "unprecedented, unheard-of", "これほど大規模な停電は＿＿の出来事だ。", "A blackout on this scale is an unprecedented event.", "一目瞭然", "前代未聞 = never heard of in any prior era."),
    idm("yoj_40", IdiomKind::Yojijukugo, JlptLevel::N2, "満場一致", "まんじょういっち", "unanimous vote/agreement", "新計画は＿＿で可決された。", "The new plan passed by unanimous vote.", "異口同音", "満場一致 = full agreement across the entire hall."),
    idm("yoj_41", IdiomKind::Yojijukugo, JlptLevel::N1, "言語道断", "ごんごどうだん", "outrageous, inexcusable", "約束を無視して逃げるのは＿＿だ。", "Ignoring a promise and fleeing is utterly inexcusable.", "自業自得", "言語道断 = beyond words to defend or excuse."),
    idm("yoj_42", IdiomKind::Yojijukugo, JlptLevel::N1, "電光石火", "でんこうせっか", "lightning speed, in a flash", "救援隊が＿＿の早業で現場へ急行した。", "The rescue team rushed to the scene with lightning speed.", "日進月歩", "電光石火 = lightning flash and flint spark."),
    idm("yoj_43", IdiomKind::Yojijukugo, JlptLevel::N1, "針小棒大", "しんしょうぼうだい", "making a mountain out of a molehill", "＿＿に騒ぎ立てる必要はない。", "There is no need to exaggerate a tiny matter out of proportion.", "一目瞭然", "針小棒大 = blowing up a needle (針) into a huge club (棒)."),
    idm("yoj_44", IdiomKind::Yojijukugo, JlptLevel::N1, "切磋琢磨", "せっさたくま", "mutual sharpening through friendly rivalry", "仲間と＿＿しながら技術を磨いた。", "I honed my craft sharpening skills alongside peers.", "試行錯誤", "切磋琢磨 = polishing jade and bone together toward mastery."),
    idm("yoj_45", IdiomKind::Yojijukugo, JlptLevel::N1, "有言実行", "ゆうげんじっこう", "practicing what one preaches", "目標を公言して＿＿を貫いた。", "They voiced their goal openly and followed through faithfully.", "朝令暮改", "有言実行 = carrying out every word promised."),
    idm("yoj_46", IdiomKind::Yojijukugo, JlptLevel::N1, "公明正大", "こうめいせいだい", "fair, open, and aboveboard", "選考は＿＿な基準のもとで行う。", "Selection will be conducted under fair, transparent criteria.", "首尾一貫", "公明正大 = impartial, transparent, and upright."),
];

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Builds a deterministic, JLPT-scoped 4-choice idiom drill set (`慣用句` & `四字熟語`).
/// N5 learners safely receive foundational N4 items (`max_level.max(JlptLevel::N4)`).
/// Silently boosts weaker categories (`idiom_kanyouku` / `idiom_yojijukugo`).
pub fn build_idiom_drill_adaptive(
    max_level: JlptLevel,
    seed: u64,
    count: usize,
    weakness: &BTreeMap<String, u32>,
) -> Vec<IdiomPrompt> {
    if count == 0 {
        return Vec::new();
    }
    let effective_max = if max_level == JlptLevel::N5 {
        JlptLevel::N4
    } else {
        max_level
    };
    let mut rng = seed ^ 0xA5A5_5A5A_7F31_C903;
    let pool: Vec<&IdiomEntry> = IDIOM_BANK
        .iter()
        .filter(|e| e.level <= effective_max)
        .collect();
    if pool.is_empty() {
        return Vec::new();
    }

    let mut ranked: Vec<(u32, u64, &IdiomEntry)> = pool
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
            opts.push(e.expression.to_string());
            if e.near_miss != e.expression {
                opts.push(e.near_miss.to_string());
            }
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
                if cand.kind == e.kind && !opts.iter().any(|o| o == cand.expression) {
                    opts.push(cand.expression.to_string());
                }
            }
            for &pi in &peer_indices {
                if opts.len() >= 4 {
                    break;
                }
                let cand = pool[pi];
                if !opts.iter().any(|o| o == cand.expression) {
                    opts.push(cand.expression.to_string());
                }
            }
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
            IdiomPrompt {
                id: e.id,
                kind: e.kind,
                level: e.level,
                stage: level_to_stage(e.level),
                cloze_jp: e.cloze_jp,
                cloze_en: e.cloze_en,
                choices,
                correct_index,
                expected: e.expression,
                reading: e.reading,
                meaning: e.meaning,
                note: e.note,
            }
        })
        .collect()
}
