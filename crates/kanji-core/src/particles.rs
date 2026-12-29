//! Pure-Rust offline JLPT N5–N1 particle traps (`格助詞`), clause connectors
//! (`接続助詞`), and discourse connectors (`接続詞`) 4-choice cloze drills.
//! Originally authored under Apache-2.0.

use crate::model::{CurriculumStage, JlptLevel};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum ParticleKind {
    /// Core grammatical & case particle traps (`格助詞`: は/が, に/で, を/に, まで/までに, etc.).
    CaseParticle,
    /// Clause-linking conjunctive particles (`接続助詞`: ので/のに, ために/ように, つつ, etc.).
    ClauseConnector,
    /// Sentence-initial discourse connectors (`接続詞`: しかし, ところが, したがって, etc.).
    DiscourseConnector,
}

impl ParticleKind {
    pub fn label(self) -> &'static str {
        match self {
            ParticleKind::CaseParticle => "格助詞",
            ParticleKind::ClauseConnector => "接続助詞",
            ParticleKind::DiscourseConnector => "接続詞",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            ParticleKind::CaseParticle => "particle_case",
            ParticleKind::ClauseConnector => "particle_clause",
            ParticleKind::DiscourseConnector => "particle_discourse",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ParticleEntry {
    pub id: &'static str,
    pub kind: ParticleKind,
    pub level: JlptLevel,
    pub expected: &'static str,
    pub distractors: [&'static str; 3],
    pub meaning: &'static str,
    pub cloze_jp: &'static str,
    pub cloze_en: &'static str,
    pub note: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParticlePrompt {
    pub id: &'static str,
    pub kind: ParticleKind,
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

impl ParticlePrompt {
    pub fn matches_choice(&self, index: usize) -> bool {
        index == self.correct_index
    }
}

#[allow(clippy::too_many_arguments)]
const fn ptc(
    id: &'static str,
    kind: ParticleKind,
    level: JlptLevel,
    expected: &'static str,
    distractors: [&'static str; 3],
    meaning: &'static str,
    cloze_jp: &'static str,
    cloze_en: &'static str,
    note: &'static str,
) -> ParticleEntry {
    ParticleEntry {
        id,
        kind,
        level,
        expected,
        distractors,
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

/// Originally authored Apache-2.0 bank of 96 JLPT N5–N1 particle traps and connectors.
pub const PARTICLE_BANK: &[ParticleEntry] = &[
    // --- N5 (20: 12 case, 4 clause, 4 discourse) ---
    ptc("ptc_01", ParticleKind::CaseParticle, JlptLevel::N5, "が", ["は", "を", "に"], "interrogative subject marker", "だれ＿＿窓を開けましたか。", "Who opened the window?", "Question words acting as subject (だれ・なに・どれ) take が, never は."),
    ptc("ptc_02", ParticleKind::CaseParticle, JlptLevel::N5, "が", ["を", "に", "で"], "object of likes/dislikes", "私は辛い料理＿＿好きです。", "I like spicy food.", "Na-adjectives of preference and ability (好き・嫌い・上手) mark their target with が."),
    ptc("ptc_03", ParticleKind::CaseParticle, JlptLevel::N5, "が", ["を", "で", "から"], "subject of existence", "部屋のすみに猫＿＿います。", "There is a cat in the corner of the room.", "With いる and ある, the existing thing introduced as new information takes が."),
    ptc("ptc_04", ParticleKind::CaseParticle, JlptLevel::N5, "は", ["が", "に", "で"], "contrastive topic", "コーヒー＿＿飲みますが、紅茶は飲みません。", "I drink coffee, but I do not drink black tea.", "Paired clauses comparing two items mark the contrasted pair with は."),
    ptc("ptc_05", ParticleKind::CaseParticle, JlptLevel::N5, "で", ["に", "を", "へ"], "location of action", "毎日図書館＿＿勉強します。", "I study at the library every day.", "The place where an active verb takes place uses で; に marks static existence."),
    ptc("ptc_06", ParticleKind::CaseParticle, JlptLevel::N5, "に", ["で", "を", "へ"], "location of existence", "机の上＿＿本が三冊あります。", "There are three books on the desk.", "Static existence verbs (ある・いる) mark location with に, not で."),
    ptc("ptc_07", ParticleKind::CaseParticle, JlptLevel::N5, "で", ["に", "と", "を"], "instrument or means", "箸＿＿うどんを食べます。", "I eat udon with chopsticks.", "Tools, utensils, languages, and transport means are marked with で."),
    ptc("ptc_08", ParticleKind::CaseParticle, JlptLevel::N5, "に", ["で", "を", "から"], "specific point in time", "七時＿＿起きて朝ごはんを食べます。", "I wake up at seven and eat breakfast.", "Clock times and calendar dates take に (relative words like 今日・明日 do not)."),
    ptc("ptc_09", ParticleKind::CaseParticle, JlptLevel::N5, "を", ["に", "で", "へ"], "path of motion", "公園の道＿＿まっすぐ歩いてください。", "Please walk straight along the park path.", "Motion verbs traveling along or through a space (歩く・渡る・通る) mark the route with を."),
    ptc("ptc_10", ParticleKind::CaseParticle, JlptLevel::N5, "を", ["に", "で", "へ"], "point of departure", "毎朝七時に家＿＿出て駅へ向かいます。", "I leave home at seven every morning and head to the station.", "Verbs of exiting or leaving (出る・降りる・発つ) take を for the place left behind."),
    ptc("ptc_11", ParticleKind::CaseParticle, JlptLevel::N5, "に", ["を", "で", "へ"], "target of meeting", "駅前で中学の先生＿＿会いました。", "I met my junior high teacher in front of the station.", "会う marks the person met with に, never を."),
    ptc("ptc_12", ParticleKind::CaseParticle, JlptLevel::N5, "より", ["から", "まで", "ほど"], "comparison standard (than)", "今年は去年＿＿ずっと暑いです。", "This year is much hotter than last year.", "Affirmative comparisons with ずっと use より; ほど pairs with negative predicates."),
    ptc("ptc_13", ParticleKind::ClauseConnector, JlptLevel::N5, "から", ["ので", "のに", "ても"], "because / so (with commands)", "もう遅い＿＿、早く寝なさい。", "It's already late, so go to sleep soon.", "Subjective commands, imperatives, and strong urges take から, not ので."),
    ptc("ptc_14", ParticleKind::ClauseConnector, JlptLevel::N5, "ので", ["のに", "ても", "たり"], "polite objective reason", "気分が悪い＿＿、今日は早退させていただけませんか。", "Since I feel unwell, could you let me leave early today?", "Soft, objective explanations preceding polite requests naturally take ので."),
    ptc("ptc_15", ParticleKind::ClauseConnector, JlptLevel::N5, "と", ["に", "を", "で"], "automatic result (whenever)", "春になる＿＿、桜の花が咲きます。", "When spring arrives, cherry blossoms bloom.", "Conditional と expresses invariable natural or mechanical consequences."),
    ptc("ptc_16", ParticleKind::ClauseConnector, JlptLevel::N5, "けれど", ["から", "ので", "し"], "but / although", "電話をした＿＿、だれも出ませんでした。", "I called, but nobody answered.", "けれど links two contrasting statements smoothly in polite speech."),
    ptc("ptc_17", ParticleKind::DiscourseConnector, JlptLevel::N5, "しかし", ["だから", "それから", "つまり"], "however", "昨日はよく勉強しました。＿＿、テストは難しかったです。", "I studied hard yesterday. However, the test was difficult.", "しかし introduces a direct contrast to the preceding sentence."),
    ptc("ptc_18", ParticleKind::DiscourseConnector, JlptLevel::N5, "だから", ["しかし", "でも", "それとも"], "therefore / so", "今日は雪が降っています。＿＿、電車が遅れています。", "It is snowing today. Therefore, the trains are delayed.", "だから signals a logical consequence drawn from the previous statement."),
    ptc("ptc_19", ParticleKind::DiscourseConnector, JlptLevel::N5, "それから", ["ところが", "もっとも", "それでも"], "after that / and then", "まず宿題をします。＿＿、シャワーを浴びます。", "First I do my homework. After that, I take a shower.", "それから chains sequential actions in chronological order."),
    ptc("ptc_20", ParticleKind::DiscourseConnector, JlptLevel::N5, "それとも", ["それに", "だから", "しかし"], "or (between questions)", "お茶にしますか。＿＿、コーヒーにしますか。", "Will you have tea? Or will you have coffee?", "それとも introduces an alternative question choice."),

    // --- N4 (20: 5 case, 9 clause, 6 discourse) ---
    ptc("ptc_21", ParticleKind::CaseParticle, JlptLevel::N4, "までに", ["まで", "ながら", "しか"], "by (deadline)", "レポートは金曜日＿＿提出してください。", "Please submit the report by Friday.", "までに sets a one-time deadline; まで marks an unbroken duration."),
    ptc("ptc_22", ParticleKind::CaseParticle, JlptLevel::N4, "まで", ["までに", "しか", "より"], "until (continuous state)", "図書館は夜九時＿＿開いています。", "The library stays open until 9 p.m.", "Ongoing states lasting up to a cutoff time take まで without に."),
    ptc("ptc_23", ParticleKind::CaseParticle, JlptLevel::N4, "しか", ["だけ", "ほど", "でも"], "nothing but / only (+ neg.)", "財布に百円＿＿入っていません。", "There is only 100 yen in my wallet.", "しか always pairs with a negative verb to emphasize scarcity."),
    ptc("ptc_24", ParticleKind::CaseParticle, JlptLevel::N4, "ばかり", ["しか", "まで", "より"], "nothing but (excessive)", "最近、甘いもの＿＿食べていて心配です。", "Lately you keep eating only sweets, and I'm worried.", "ばかり expresses doing one thing repeatedly or excessively in affirmative clauses."),
    ptc("ptc_25", ParticleKind::CaseParticle, JlptLevel::N4, "ずつ", ["ほど", "ばかり", "しか"], "each / at a time", "この薬は食後に二錠＿＿飲んでください。", "Please take two tablets of this medicine at a time after meals.", "ずつ attaches to quantities to express equal distribution or increments."),
    ptc("ptc_26", ParticleKind::ClauseConnector, JlptLevel::N4, "のに", ["ので", "から", "なら"], "even though (unexpected)", "目覚ましをかけた＿＿、寝坊してしまいました。", "Even though I set the alarm, I overslept.", "のに conveys surprise, regret, or frustration when reality defies expectation."),
    ptc("ptc_27", ParticleKind::ClauseConnector, JlptLevel::N4, "ために", ["のに", "しか", "ほど"], "in order to (volitional)", "家を買う＿＿、毎月貯金しています。", "I am saving money every month in order to buy a house.", "Dictionary form + ために expresses a deliberate, controllable goal."),
    ptc("ptc_28", ParticleKind::ClauseConnector, JlptLevel::N4, "ように", ["ために", "のに", "ながら"], "so that (non-volitional)", "遅れない＿＿、十分早く家を出ました。", "I left home ten minutes early so that I wouldn't be late.", "Negative or non-volitional states (遅れない・聞こえる) take ように, not ために."),
    ptc("ptc_29", ParticleKind::ClauseConnector, JlptLevel::N4, "ながら", ["のに", "ても", "なら"], "while doing simultaneously", "音楽を聴き＿＿、掃除をするのが好きです。", "I like cleaning while listening to music.", "Masu-stem + ながら expresses two simultaneous actions by the same subject."),
    ptc("ptc_30", ParticleKind::ClauseConnector, JlptLevel::N4, "ても", ["たら", "ので", "から"], "even if / even though", "雨が降っ＿＿、試合は中止になりません。", "Even if it rains, the match will not be canceled.", "Te-form + も asserts that the main outcome holds regardless of the condition."),
    ptc("ptc_31", ParticleKind::ClauseConnector, JlptLevel::N4, "なら", ["と", "ても", "のに"], "if (topic-based advice)", "京都へ行く＿＿、新幹線が便利ですよ。", "If you're going to Kyoto, the bullet train is convenient.", "なら reacts to a listener's plan or assumption and allows subjective advice."),
    ptc("ptc_32", ParticleKind::ClauseConnector, JlptLevel::N4, "たら", ["と", "ので", "のに"], "when / after (+ request)", "駅に着い＿＿、すぐ電話をください。", "When you arrive at the station, please call me right away.", "Conditional たら freely pairs with requests, commands, and intentions."),
    ptc("ptc_33", ParticleKind::ClauseConnector, JlptLevel::N4, "し", ["のに", "なら", "ても"], "and besides (listing reasons)", "このアパートは駅に近い＿＿、家賃も安いです。", "This apartment is close to the station, and the rent is cheap too.", "し lists multiple supporting qualities or reasons pointing the same way."),
    ptc("ptc_34", ParticleKind::ClauseConnector, JlptLevel::N4, "ば", ["なら", "ても", "のに"], "if (hypothetical stem)", "もう少し安けれ＿＿、このかばんを買います。", "If it were a little cheaper, I would buy this bag.", "I-adjectives drop い and add ければ to form the hypothetical conditional."),
    ptc("ptc_35", ParticleKind::DiscourseConnector, JlptLevel::N4, "ところが", ["それで", "それに", "つまり"], "however (contrary turn)", "晴れると思っていました。＿＿、午後から急に雨が降りました。", "I thought it would be sunny. However, it suddenly started raining in the afternoon.", "ところが introduces an unexpected factual twist contradicting prior assumption."),
    ptc("ptc_36", ParticleKind::DiscourseConnector, JlptLevel::N4, "それに", ["しかし", "ところが", "それでも"], "moreover / in addition", "彼は英語が上手です。＿＿、中国語も話せます。", "He is good at English. Moreover, he can speak Chinese too.", "それに stacks an additional point in the same direction."),
    ptc("ptc_37", ParticleKind::DiscourseConnector, JlptLevel::N4, "それでも", ["だから", "それに", "つまり"], "even so / nevertheless", "何度も失敗しました。＿＿、彼はあきらめませんでした。", "He failed many times. Even so, he did not give up.", "それでも acknowledges the preceding fact yet stresses persistence against it."),
    ptc("ptc_38", ParticleKind::DiscourseConnector, JlptLevel::N4, "つまり", ["なぜなら", "ところが", "それなら"], "in other words", "参加者は男性十人と女性十人、＿＿合計二十人です。", "The participants are ten men and ten women—in other words, twenty in total.", "つまり restates the previous content concisely as a conclusion or summary."),
    ptc("ptc_39", ParticleKind::DiscourseConnector, JlptLevel::N4, "なぜなら", ["ところが", "それでも", "それに"], "that is because", "昨日は欠席しました。＿＿、熱が三十九度あったからです。", "I was absent yesterday. That is because I had a 39-degree fever.", "なぜなら typically opens a reason clause ending with からです."),
    ptc("ptc_40", ParticleKind::DiscourseConnector, JlptLevel::N4, "そこで", ["もっとも", "ただし", "ところが"], "so / accordingly (action)", "会議室が狭すぎました。＿＿、急いで広い会場を借りました。", "The meeting room was too small. So we hurriedly rented a larger hall.", "そこで introduces a practical step taken to address the prior situation."),

    // --- N3 (20: 3 case, 9 clause, 8 discourse) ---
    ptc("ptc_41", ParticleKind::CaseParticle, JlptLevel::N3, "こそ", ["さえ", "しか", "ばかり"], "precisely / especially", "今年＿＿、JLPTに合格してみせます。", "This year above all, I will definitely pass the JLPT.", "こそ singles out a noun with strong emphasis or determination."),
    ptc("ptc_42", ParticleKind::CaseParticle, JlptLevel::N3, "さえ", ["こそ", "ばかり", "より"], "even (extreme minimum)", "忙しすぎて、昼ごはんを食べる時間＿＿ありません。", "I am so busy that I don't even have time to eat lunch.", "さえ highlights an extreme example ('not even X')."),
    ptc("ptc_43", ParticleKind::CaseParticle, JlptLevel::N3, "ほど", ["より", "こそ", "さえ"], "as ... as (+ negative)", "今年の冬は、去年＿＿寒くありません。", "This winter is not as cold as last year.", "In negative comparisons, 〜ほど〜ない means 'not as ... as'."),
    ptc("ptc_44", ParticleKind::ClauseConnector, JlptLevel::N3, "わりに", ["くせに", "せいで", "ついでに"], "considering / for its", "この時計は値段の＿＿、とても丈夫で正確です。", "Considering its price, this watch is very sturdy and accurate.", "わりに notes a result that differs favorably or unexpectedly from a standard."),
    ptc("ptc_45", ParticleKind::ClauseConnector, JlptLevel::N3, "くせに", ["おかげで", "ついでに", "とおりに"], "even though (critical)", "彼は自分では何もしない＿＿、文句ばかり言います。", "Even though he does nothing himself, he just keeps complaining.", "くせに expresses irritation or disapproval at someone's inconsistent behavior."),
    ptc("ptc_46", ParticleKind::ClauseConnector, JlptLevel::N3, "ものの", ["せいで", "ついでに", "かわりに"], "although (formal concession)", "免許は取った＿＿、一度も運転していません。", "Although I got my license, I haven't driven once.", "ものの concedes a factual event before stating an unfulfilled follow-through."),
    ptc("ptc_47", ParticleKind::ClauseConnector, JlptLevel::N3, "おかげで", ["せいで", "くせに", "わりに"], "thanks to (positive cause)", "先生の丁寧な指導の＿＿、無事合格できました。", "Thanks to the teacher's careful guidance, I passed safely.", "おかげで attributes a welcome outcome to someone or something."),
    ptc("ptc_48", ParticleKind::ClauseConnector, JlptLevel::N3, "せいで", ["おかげで", "ついでに", "とおりに"], "because of (blame/neg.)", "台風が近づいている＿＿、電車が止まってしまった。", "Because the typhoon is approaching, the trains stopped.", "せいで assigns blame for an undesirable consequence."),
    ptc("ptc_49", ParticleKind::ClauseConnector, JlptLevel::N3, "ついでに", ["かわりに", "おかげで", "ものの"], "while at it / on the way", "郵便局へ行く＿＿、パン屋で牛乳も買ってきてください。", "While you're heading to the post office, please buy milk at the bakery too.", "ついでに introduces a convenient secondary errand piggybacked onto a main trip."),
    ptc("ptc_50", ParticleKind::ClauseConnector, JlptLevel::N3, "かわりに", ["ついでに", "せいで", "うちに"], "instead of / in place of", "体調が悪い母の＿＿、私が夕飯を作りました。", "Instead of my unwell mother, I made dinner.", "Noun + のかわりに means substituting for someone or something."),
    ptc("ptc_51", ParticleKind::ClauseConnector, JlptLevel::N3, "うちに", ["おかげで", "ものの", "くせに"], "while / before state changes", "料理が冷めない＿＿、早く食べてください。", "Please eat quickly while the food is still warm.", "うちに marks a window of opportunity before a state shifts."),
    ptc("ptc_52", ParticleKind::ClauseConnector, JlptLevel::N3, "とおりに", ["わりに", "くせに", "せいで"], "just as / according to", "説明書の＿＿組み立てたら、うまく動きました。", "When I assembled it just as the manual instructed, it worked smoothly.", "とおりに means faithfully reproducing a model, instruction, or expectation."),
    ptc("ptc_53", ParticleKind::DiscourseConnector, JlptLevel::N3, "ただし", ["したがって", "すると", "むしろ"], "provided that / note that", "参加費は無料です。＿＿、事前申し込みが必要です。", "Participation is free. However, advance registration is required.", "ただし attaches a specific exception or mandatory condition."),
    ptc("ptc_54", ParticleKind::DiscourseConnector, JlptLevel::N3, "なお", ["かえって", "すると", "むしろ"], "furthermore (notices)", "開始時刻は十時です。＿＿、受付は九時半から行います。", "Start time is 10:00. In addition, check-in begins at 9:30.", "なお adds supplementary administrative detail in announcements and letters."),
    ptc("ptc_55", ParticleKind::DiscourseConnector, JlptLevel::N3, "むしろ", ["ただし", "したがって", "というのも"], "rather / if anything", "薬を飲んで休むより、＿＿少し歩いたほうが調子がいい。", "Rather than taking medicine and resting, walking a little actually makes me feel better.", "むしろ chooses the preferable or truer option over an expected alternative."),
    ptc("ptc_56", ParticleKind::DiscourseConnector, JlptLevel::N3, "かえって", ["なお", "ただし", "したがって"], "on the contrary / worse", "安く済ませようとしたら、＿＿修理費が高くついた。", "When I tried to do it cheaply, repair costs ended up even higher.", "かえって highlights a backfiring outcome opposite to intent."),
    ptc("ptc_57", ParticleKind::DiscourseConnector, JlptLevel::N3, "したがって", ["もっとも", "ところが", "かえって"], "accordingly / therefore", "需要が急増している。＿＿、来月から増産を開始する。", "Demand is surging rapidly. Accordingly, we will begin increasing output next month.", "したがって is a formal logical connector linking premise to policy or conclusion."),
    ptc("ptc_58", ParticleKind::DiscourseConnector, JlptLevel::N3, "すると", ["したがって", "ただし", "なぜなら"], "thereupon / just then", "ドアをノックした。＿＿、中から小さな猫が顔を出した。", "I knocked on the door. Then a small cat peeked out from inside.", "すると introduces an immediate observed reaction right after an event."),
    ptc("ptc_59", ParticleKind::DiscourseConnector, JlptLevel::N3, "それにしても", ["したがって", "なお", "つまり"], "even so / still", "夏休みだから混むとは思っていた。＿＿、すごい人だ。", "I expected crowds during summer break. Even so, what an incredible crowd.", "それにしても expresses genuine awe or dismay surpassing expectation."),
    ptc("ptc_60", ParticleKind::DiscourseConnector, JlptLevel::N3, "というのも", ["ところが", "かえって", "ただし"], "the reason being that", "彼は今月で退職する。＿＿、家業を継ぐことになったからだ。", "He is resigning at the end of this month. The reason is that he will take over the family business.", "というのも introduces an explanatory sentence typically closed with からだ."),

    // --- N2 (18: 4 case, 8 clause, 6 discourse) ---
    ptc("ptc_61", ParticleKind::CaseParticle, JlptLevel::N2, "をめぐって", ["にかけては", "にあたり", "にしては"], "concerning / revolving around", "新駅の開発計画＿＿、住民の間で意見が対立している。", "Opinions are divided among residents over the new station development plan.", "をめぐって frames a disputed issue around which debate or action swirls."),
    ptc("ptc_62", ParticleKind::CaseParticle, JlptLevel::N2, "にかけては", ["をめぐって", "にあたり", "ばかりに"], "when it comes to (skill)", "交渉力＿＿、彼女の右に出る者はいない。", "When it comes to negotiation skill, no one surpasses her.", "にかけては praises unmatched mastery within a specific domain."),
    ptc("ptc_63", ParticleKind::CaseParticle, JlptLevel::N2, "にあたり", ["をめぐって", "にかけては", "どころか"], "on the occasion of", "新事業の開始＿＿、関係者の皆様に感謝申し上げます。", "On the occasion of launching the new venture, I thank all stakeholders.", "にあたり marks a formal milestone or momentous starting point."),
    ptc("ptc_64", ParticleKind::CaseParticle, JlptLevel::N2, "にしては", ["をめぐって", "にかけては", "ばかりに"], "for a ... (surprising)", "初めて作った料理＿＿、驚くほどおいしい。", "For a dish made for the first time, it is surprisingly delicious.", "にしては evaluates something relative to a specific category or attribute."),
    ptc("ptc_65", ParticleKind::ClauseConnector, JlptLevel::N2, "ばかりに", ["だけに", "つつ", "ながらに"], "just because (regret)", "一言余計なことを言った＿＿、信用を失ってしまった。", "Simply because I said one unnecessary thing, I lost trust.", "ばかりに expresses bitter regret over a single trigger causing a bad result."),
    ptc("ptc_66", ParticleKind::ClauseConnector, JlptLevel::N2, "だけに", ["どころか", "とはいえ", "ながらに"], "precisely because", "期待が大きかった＿＿、敗戦のショックも大きかった。", "Precisely because expectations were high, the shock of defeat was also great.", "だけに underscores a proportional outcome directly justified by the premise."),
    ptc("ptc_67", ParticleKind::ClauseConnector, JlptLevel::N2, "どころか", ["だけに", "ばかりに", "つつ"], "far from / let alone", "給料が上がる＿＿、逆に減らされてしまった。", "Far from getting a raise, my salary was actually cut.", "どころか dramatically rejects the baseline and substitutes an opposite extreme."),
    ptc("ptc_68", ParticleKind::ClauseConnector, JlptLevel::N2, "にもかかわらず", ["ばかりに", "どころか", "つつ"], "despite / in spite of", "激しい雨＿＿、大勢の観客が会場に詰めかけた。", "Despite the heavy rain, a huge crowd packed the venue.", "にもかかわらず formally contrasts a strong obstacle with an unstopped outcome."),
    ptc("ptc_69", ParticleKind::ClauseConnector, JlptLevel::N2, "とはいえ", ["ばかりに", "だけに", "つつ"], "even though / admittedly", "春になった＿＿、朝晩はまだ冷え込む。", "Even though spring has arrived, mornings and evenings are still chilly.", "とはいえ grants a factual concession before adding a qualifying reality."),
    ptc("ptc_70", ParticleKind::ClauseConnector, JlptLevel::N2, "つつ", ["とはいえ", "どころか", "ばかりに"], "while (written/formal)", "環境への影響を考え＿＿、経済成長を進めるべきだ。", "We should pursue economic growth while considering environmental impact.", "つつ is the literary counterpart of ながら for simultaneous or ongoing actions."),
    ptc("ptc_71", ParticleKind::ClauseConnector, JlptLevel::N2, "ながらに", ["とはいえ", "どころか", "だけに"], "since / in that very state", "彼は生まれた＿＿、豊かな音楽の才能を持っていた。", "He possessed rich musical talent from birth.", "ながらに appears in set expressions like 生まれながらに ('from birth')."),
    ptc("ptc_72", ParticleKind::ClauseConnector, JlptLevel::N2, "のみならず", ["ばかりに", "とはいえ", "ながらに"], "not only ... but also", "その対策はコスト削減＿＿、安全性の向上にも役立つ。", "That measure helps not only cut costs, but also improve safety.", "のみならず is a formal written equivalent of だけでなく."),
    ptc("ptc_73", ParticleKind::DiscourseConnector, JlptLevel::N2, "それどころか", ["すなわち", "ちなみに", "もっとも"], "far from it", "彼は謝らなかった。＿＿、責任を私に押し付けてきた。", "He didn't apologize. Far from it—he pushed the blame onto me.", "それどころか negates expectation and introduces a far more extreme reality."),
    ptc("ptc_74", ParticleKind::DiscourseConnector, JlptLevel::N2, "すなわち", ["それどころか", "もっとも", "よって"], "that is / namely", "合議制、＿＿全員の合意によって決める方式を採用した。", "We adopted consensus decision-making—that is, deciding by unanimous agreement.", "すなわち gives an exact formal definition or equivalence."),
    ptc("ptc_75", ParticleKind::DiscourseConnector, JlptLevel::N2, "ひいては", ["ちなみに", "もっとも", "それどころか"], "and in turn / ultimately", "小さな油断が事故を招き、＿＿会社全体の信頼を損なう。", "A small lapse invites accidents, and in turn damages the entire company's trust.", "ひいては traces a chain reaction outward to a broader consequence."),
    ptc("ptc_76", ParticleKind::DiscourseConnector, JlptLevel::N2, "ちなみに", ["ひいては", "よって", "すなわち"], "by the way / incidentally", "会議は三時からです。＿＿、資料はもう配布済みです。", "The meeting starts at 3:00. By the way, the handouts have already been distributed.", "ちなみに adds an optional tangential note."),
    ptc("ptc_77", ParticleKind::DiscourseConnector, JlptLevel::N2, "もっとも", ["すなわち", "ひいては", "それどころか"], "mind you / though", "彼の案は合理的だ。＿＿、予算が足りるかどうかは別問題だが。", "His proposal is rational. Mind you, whether the budget suffices is another matter.", "もっとも adds a reasonable caveat after acknowledging a valid point."),
    ptc("ptc_78", ParticleKind::DiscourseConnector, JlptLevel::N2, "よって", ["ちなみに", "もっとも", "それどころか"], "therefore (official)", "定足数を満たしていない。＿＿、本日の採決は延期とする。", "Quorum has not been met. Therefore, today's vote is postponed.", "よって states an authoritative ruling or official consequence."),

    // --- N1 (18: 3 case, 9 clause, 6 discourse) ---
    ptc("ptc_79", ParticleKind::CaseParticle, JlptLevel::N1, "をよそに", ["を皮切りに", "をもって", "いかんにかかわらず"], "ignoring / indifferent to", "周囲の心配＿＿、彼は単独で海外へ旅立った。", "Indifferent to the worries around him, he departed overseas alone.", "をよそに describes acting aloof from surrounding expectations or concern."),
    ptc("ptc_80", ParticleKind::CaseParticle, JlptLevel::N1, "を皮切りに", ["をよそに", "をもって", "ゆえに"], "starting with / kicking off", "東京公演＿＿、全国十都市でツアーが開催される。", "Starting with the Tokyo performance, the tour will visit ten cities nationwide.", "を皮切りに marks the opening event that launches a series."),
    ptc("ptc_81", ParticleKind::CaseParticle, JlptLevel::N1, "をもって", ["をよそに", "を皮切りに", "そばから"], "as of / by means of", "本日の式典＿＿、今年度の全行事を終了いたします。", "With today's ceremony, we conclude all events for this fiscal year.", "をもって formally marks a cutoff date, final event, or instrument."),
    ptc("ptc_82", ParticleKind::ClauseConnector, JlptLevel::N1, "ゆえに", ["や否や", "そばから", "であれ"], "because / therefore (literary)", "希少な資料である＿＿、厳重な管理が求められる。", "Precisely because it is a rare document, strict management is required.", "ゆえに gives a solemn literary ground for a necessary conclusion."),
    ptc("ptc_83", ParticleKind::ClauseConnector, JlptLevel::N1, "とあって", ["そばから", "や否や", "ならいざしらず"], "given the special fact", "名店の新装開店＿＿、朝から長い行列ができた。", "Because it was the grand reopening of a famed shop, a long line formed from morning.", "とあって cites a noteworthy situation explaining an understandable crowd or reaction."),
    ptc("ptc_84", ParticleKind::ClauseConnector, JlptLevel::N1, "とあれば", ["とあって", "や否や", "そばから"], "if it's the case that", "地域の子どもたちの安全のため＿＿、喜んで協力します。", "If it is for the safety of local children, I will gladly cooperate.", "とあれば expresses wholehearted willingness given an important condition."),
    ptc("ptc_85", ParticleKind::ClauseConnector, JlptLevel::N1, "や否や", ["ゆえに", "であれ", "とあれば"], "no sooner ... than", "ベルが鳴る＿＿、生徒たちは一斉に教室を飛び出した。", "No sooner had the bell rung than the students rushed out of the room together.", "や否や highlights an instantaneous sequence of two literary events."),
    ptc("ptc_86", ParticleKind::ClauseConnector, JlptLevel::N1, "が早いか", ["そばから", "ゆえに", "ならいざしらず"], "the very instant", "結果を見る＿＿、彼は飛び上がって喜んだ。", "The instant he saw the results, he jumped up in joy.", "が早いか stresses split-second reaction immediately following an action."),
    ptc("ptc_87", ParticleKind::ClauseConnector, JlptLevel::N1, "そばから", ["とあれば", "ゆえに", "とあって"], "no sooner ... than (repeated)", "片付ける＿＿、子どもがまたおもちゃを散らかす。", "No sooner do I tidy up than the child scatters toys again.", "そばから conveys exasperation when an effort is repeatedly undone right away."),
    ptc("ptc_88", ParticleKind::ClauseConnector, JlptLevel::N1, "であれ", ["や否や", "そばから", "とあって"], "no matter what/who", "いかなる理由＿＿、無断欠勤は認められない。", "No matter what the reason may be, unexcused absence is not permitted.", "であれ attaches to nouns or interrogatives for formal universal concession."),
    ptc("ptc_89", ParticleKind::ClauseConnector, JlptLevel::N1, "ならいざしらず", ["や否や", "そばから", "ゆえに"], "maybe if ... but not", "昔＿＿、今の時代は手紙だけで連絡する人は少ない。", "Perhaps in the past, but nowadays few people stay in touch only by letter.", "ならいざしらず sets aside an exceptional case before stating the current norm."),
    ptc("ptc_90", ParticleKind::ClauseConnector, JlptLevel::N1, "いかんにかかわらず", ["を皮切りに", "や否や", "そばから"], "regardless of", "合否の＿＿、受験票は必ず保管してください。", "Regardless of whether you pass or fail, be sure to keep your exam ticket.", "いかんにかかわらず expresses independence from any outcome or circumstance."),
    ptc("ptc_91", ParticleKind::DiscourseConnector, JlptLevel::N1, "しかるに", ["それゆえ", "ならびに", "および"], "yet / nevertheless (formal)", "事前通告は十分に行った。＿＿、相手方は一切応じなかった。", "We gave ample prior notice. Yet even so, the other party refused to respond at all.", "しかるに is a stiff legal/editorial adversative equivalent to しかしながら."),
    ptc("ptc_92", ParticleKind::DiscourseConnector, JlptLevel::N1, "それゆえ", ["しかるに", "しかしながら", "かといって"], "therefore / for that reason", "証言に矛盾が多い。＿＿、証拠能力を認めることはできない。", "The testimony contains many contradictions. Therefore, we cannot admit it as evidence.", "それゆえ marks a rigorous logical deduction in formal prose."),
    ptc("ptc_93", ParticleKind::DiscourseConnector, JlptLevel::N1, "しかしながら", ["それゆえ", "ならびに", "および"], "nevertheless / however", "計画は理想的に見える。＿＿、実行には膨大な費用がかかる。", "The plan looks ideal. Nevertheless, execution requires enormous expense.", "しかしながら is the elevated formal register of しかし."),
    ptc("ptc_94", ParticleKind::DiscourseConnector, JlptLevel::N1, "ならびに", ["しかるに", "それゆえ", "かといって"], "as well as (major group)", "市長および副市長、＿＿市議会議員各位が出席した。", "The mayor and deputy mayor, as well as the city council members, attended.", "In statutory drafting, および joins sub-items and ならびに joins the larger group."),
    ptc("ptc_95", ParticleKind::DiscourseConnector, JlptLevel::N1, "および", ["しかるに", "かといって", "それゆえ"], "and (formal list)", "氏名、住所、＿＿連絡先を記入してください。", "Please fill in your name, address, and contact information.", "および formally connects parallel nouns inside lists and regulations."),
    ptc("ptc_96", ParticleKind::DiscourseConnector, JlptLevel::N1, "かといって", ["それゆえ", "ならびに", "および"], "even so / that doesn't mean", "今の仕事は厳しい。＿＿、すぐに辞める決心もつかない。", "My current job is tough. Still, that doesn't mean I can bring myself to quit right away.", "かといって resists jumping to the opposite extreme suggested by the first sentence."),
];

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Builds a deterministic, strictly JLPT-scoped 4-choice particle & connector drill set.
/// Silently prioritizes weaker categories (`particle_case`, `particle_clause`, `particle_discourse`).
pub fn build_particle_drill_adaptive(
    max_level: JlptLevel,
    seed: u64,
    count: usize,
    weakness: &BTreeMap<String, u32>,
) -> Vec<ParticlePrompt> {
    if count == 0 {
        return Vec::new();
    }
    let mut rng = seed ^ 0x51A9_C3D7_2B4E_8F01;
    let pool: Vec<&ParticleEntry> = PARTICLE_BANK
        .iter()
        .filter(|e| e.level <= max_level)
        .collect();
    if pool.is_empty() {
        return Vec::new();
    }

    let mut ranked: Vec<(u32, u64, &ParticleEntry)> = pool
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
            ParticlePrompt {
                id: e.id,
                kind: e.kind,
                level: e.level,
                stage: level_to_stage(e.level),
                cloze_jp: e.cloze_jp,
                cloze_en: e.cloze_en,
                choices,
                correct_index,
                expected: e.expected,
                meaning: e.meaning,
                note: e.note,
            }
        })
        .collect()
}
