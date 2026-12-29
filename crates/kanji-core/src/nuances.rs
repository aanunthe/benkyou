//! Pure-Rust offline JLPT N5–N1 homophone kanji (`同訓異字`) and near-synonym
//! nuance (`類義語`) contextual cloze drills. Originally authored under Apache-2.0.

use crate::model::{CurriculumStage, JlptLevel};
use std::collections::BTreeMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum NuanceKind {
    /// Same-reading kanji carrying distinct meanings (`同訓異字`).
    Homophone,
    /// Near-synonymous expressions differing in register or nuance (`類義語`).
    Synonym,
}

impl NuanceKind {
    pub fn label(self) -> &'static str {
        match self {
            NuanceKind::Homophone => "同訓異字",
            NuanceKind::Synonym => "類義語",
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            NuanceKind::Homophone => "nuance_homophone",
            NuanceKind::Synonym => "nuance_synonym",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NuanceEntry {
    pub id: &'static str,
    pub kind: NuanceKind,
    pub level: JlptLevel,
    pub cue: &'static str,
    pub cloze_jp: &'static str,
    pub cloze_en: &'static str,
    pub correct: &'static str,
    pub distractor: &'static str,
    pub note: &'static str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NuancePrompt {
    pub id: &'static str,
    pub kind: NuanceKind,
    pub level: JlptLevel,
    pub stage: CurriculumStage,
    pub cue: &'static str,
    pub cloze_jp: &'static str,
    pub cloze_en: &'static str,
    pub options: [String; 2],
    pub expected_index: usize,
    pub expected: &'static str,
    pub distractor: &'static str,
    pub note: &'static str,
}

impl NuancePrompt {
    pub fn matches_choice(&self, index: usize) -> bool {
        index == self.expected_index
    }
}

#[allow(clippy::too_many_arguments)]
const fn entry(
    id: &'static str,
    kind: NuanceKind,
    level: JlptLevel,
    cue: &'static str,
    cloze_jp: &'static str,
    cloze_en: &'static str,
    correct: &'static str,
    distractor: &'static str,
    note: &'static str,
) -> NuanceEntry {
    NuanceEntry {
        id,
        kind,
        level,
        cue,
        cloze_jp,
        cloze_en,
        correct,
        distractor,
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

/// Originally authored Apache-2.0 bank of 112 JLPT N5–N1 homophone & near-synonym cloze items.
pub const NUANCE_BANK: &[NuanceEntry] = &[
    // --- N5 Homophones (8) ---
    entry("hom_01", NuanceKind::Homophone, JlptLevel::N5, "あう", "えきのまえでともだちに＿＿。", "I meet my friend in front of the station.", "会う", "合う", "会う = meet a person; 合う = match, fit, or suit."),
    entry("hom_02", NuanceKind::Homophone, JlptLevel::N5, "あう", "このくつはサイズが＿＿。", "These shoes fit my size.", "合う", "会う", "合う = match or fit; 会う = meet a person."),
    entry("hom_03", NuanceKind::Homophone, JlptLevel::N5, "はやい", "あさ＿＿おきてさんぽします。", "I wake up early in the morning and take a walk.", "早く", "速く", "早い = early in time; 速い = fast in speed."),
    entry("hom_04", NuanceKind::Homophone, JlptLevel::N5, "はやい", "しんかんせんはとても＿＿はしります。", "The bullet train runs very fast.", "速く", "早く", "速い = fast speed; 早い = early time."),
    entry("hom_05", NuanceKind::Homophone, JlptLevel::N5, "あつい", "なつはまいにちとても＿＿です。", "Every day is very hot in summer.", "暑い", "熱い", "暑い = hot weather; 熱い = hot to the touch."),
    entry("hom_06", NuanceKind::Homophone, JlptLevel::N5, "あつい", "＿＿お茶をのんでください。", "Please drink the hot tea.", "熱い", "暑い", "熱い = hot objects or liquids; 暑い = hot climate."),
    entry("hom_07", NuanceKind::Homophone, JlptLevel::N5, "かえす・かえる", "夜おそくいえに＿＿ました。", "I returned home late at night.", "帰り", "返り", "帰る = go back home; 返る = be returned (objects)."),
    entry("hom_08", NuanceKind::Homophone, JlptLevel::N5, "なく", "とりがあさからきれいに＿＿ています。", "The birds have been singing beautifully since morning.", "鳴い", "泣い", "鳴く = animals/birds cry or sing; 泣く = people weep."),

    // --- N5 Synonyms (6) ---
    entry("syn_01", NuanceKind::Synonym, JlptLevel::N5, "coldness", "この水は＿＿ておいしいです。", "This water is cold and delicious.", "冷たく", "寒く", "冷たい describes cold objects/drinks; 寒い describes cold weather."),
    entry("syn_02", NuanceKind::Synonym, JlptLevel::N5, "removing", "へやにはいる前にくつを＿＿ます。", "I take off my shoes before entering the room.", "ぬぎ", "とめ", "ぬぐ removes clothes/shoes; とめる stops something."),
    entry("syn_03", NuanceKind::Synonym, JlptLevel::N5, "duration", "にほんごを＿＿べんきょうしたいです。", "I want to keep studying Japanese for a long time.", "ずっと", "かならず", "ずっと = continuously / the whole time; かならず = without fail."),
    entry("syn_04", NuanceKind::Synonym, JlptLevel::N5, "time cue", "＿＿でんしゃがきます。", "The train is coming soon.", "もうすぐ", "いつも", "もうすぐ = very soon; いつも = always."),
    entry("syn_05", NuanceKind::Synonym, JlptLevel::N5, "quantity", "テストは＿＿できました。", "I was able to do most of the test.", "だいたい", "あまり", "だいたい = mostly/roughly; あまり pairs with negatives ('not much')."),
    entry("syn_06", NuanceKind::Synonym, JlptLevel::N5, "invitation", "あした＿＿遊びに来てください。", "Please do come visit tomorrow.", "ぜひ", "まったく", "ぜひ = by all means / warmly urged; まったく pairs with negatives."),

    // --- N4 Homophones (8) ---
    entry("hom_09", NuanceKind::Homophone, JlptLevel::N4, "とる", "りょこうのしゃしんをたくさん＿＿ました。", "I took many photos on the trip.", "撮り", "取り", "撮る = take a photo/video; 取る = grab, pick up, or obtain."),
    entry("hom_10", NuanceKind::Homophone, JlptLevel::N4, "きく", "ヘッドホンでおんがくを＿＿います。", "I am listening to music with headphones.", "聴いて", "効いて", "聴く = listen attentively; 効く = be effective (medicine)."),
    entry("hom_11", NuanceKind::Homophone, JlptLevel::N4, "なおす", "びょうきが＿＿ようにやすみます。", "I rest so my illness gets cured.", "治る", "直る", "治る = recover from illness/injury; 直る = be repaired/fixed."),
    entry("hom_12", NuanceKind::Homophone, JlptLevel::N4, "なおす", "こわれたパソコンを＿＿てもらいました。", "I had my broken PC repaired.", "直し", "治し", "直す = fix/repair objects or mistakes; 治す = cure sickness."),
    entry("hom_13", NuanceKind::Homophone, JlptLevel::N4, "のる", "しんぶんにしゃしんが＿＿ました。", "The photo appeared in the newspaper.", "載り", "乗り", "載る = be published/placed on; 乗る = ride a vehicle."),
    entry("hom_14", NuanceKind::Homophone, JlptLevel::N4, "うつる", "かがみにわたしの顔が＿＿ています。", "My face is reflected in the mirror.", "映っ", "写っ", "映る = reflect/project on screen or mirror; 写る = be photographed/copied."),
    entry("hom_15", NuanceKind::Homophone, JlptLevel::N4, "あつい", "このほんはページが多くて＿＿です。", "This book has many pages and is thick.", "厚い", "暑い", "厚い = thick (books, walls); 暑い = hot weather."),
    entry("hom_16", NuanceKind::Homophone, JlptLevel::N4, "さがす・たずねる", "むかしすんでいたまちを＿＿ました。", "I visited the town where I used to live.", "訪ね", "尋ね", "訪ねる = visit a place/person; 尋ねる = ask a question."),

    // --- N4 Synonyms (8) ---
    entry("syn_07", NuanceKind::Synonym, JlptLevel::N4, "warmth", "きょうは＿＿ていい天気ですね。", "Today is warm and nice weather.", "暖かく", "温かく", "暖かい = warm air/weather/clothing; 温かい = warm soup/heart/touch."),
    entry("syn_08", NuanceKind::Synonym, JlptLevel::N4, "warmth", "＿＿スープをのんで元気になりました。", "I drank warm soup and felt better.", "温かい", "暖かい", "温かい = warm liquids/food/feelings; 暖かい = warm climate."),
    entry("syn_09", NuanceKind::Synonym, JlptLevel::N4, "certainty", "かれは＿＿しけんに合格すると思います。", "I think he will definitely pass the exam.", "きっと", "たぶん", "きっと = strong conviction; たぶん = moderate probability (~60–70%)."),
    entry("syn_10", NuanceKind::Synonym, JlptLevel::N4, "finally", "三年べんきょうして＿＿かんじが読めるようになった。", "After studying three years, I can finally read kanji.", "やっと", "さっそく", "やっと = finally after hard effort; さっそく = promptly/right away."),
    entry("syn_11", NuanceKind::Synonym, JlptLevel::N4, "promptly", "きょうから＿＿使ってみます。", "I will try using it right away starting today.", "さっそく", "やっと", "さっそく = immediately upon opportunity; やっと = after long struggle."),
    entry("syn_12", NuanceKind::Synonym, JlptLevel::N4, "deliberate", "＿＿遠まわりをしてパン屋によってくれた。", "They went out of their way to stop by the bakery.", "わざわざ", "わざと", "わざわざ = kindly/intentionally go out of one's way; わざと = on purpose (often mischief)."),
    entry("syn_13", NuanceKind::Synonym, JlptLevel::N4, "deliberate", "かれは＿＿おとしたのではない。まちがえただけだ。", "He did not drop it on purpose; it was just a mistake.", "わざと", "わざわざ", "わざと = deliberately/on purpose; わざわざ = taking extra trouble."),
    entry("syn_14", NuanceKind::Synonym, JlptLevel::N4, "negation", "テストのことが＿＿わかりませんでした。", "I did not understand the test at all.", "まったく", "だいたい", "まったく + negative = not at all; だいたい = mostly/roughly."),

    // --- N3 Homophones (8) ---
    entry("hom_17", NuanceKind::Homophone, JlptLevel::N3, "かわる", "せんせいが病気なので、きょうはほかの先生が＿＿ます。", "Because the teacher is sick, another teacher will substitute today.", "代わり", "変わり", "代わる = substitute for someone; 変わる = change state/form."),
    entry("hom_18", NuanceKind::Homophone, JlptLevel::N3, "かわる", "ふるいでんちを新しいものに＿＿た。", "I replaced the old battery with a new one.", "換え", "変わっ", "換える/替える = exchange or replace one item for another; 変わる = change."),
    entry("hom_19", NuanceKind::Homophone, JlptLevel::N3, "きく", "このくすりはすぐによく＿＿。", "This medicine takes effect quickly.", "効く", "聴く", "効く = medicine/policy works; 聴く = listen carefully."),
    entry("hom_20", NuanceKind::Homophone, JlptLevel::N3, "つくる", "会社が新しい工場を＿＿ことにした。", "The company decided to construct a new factory.", "造る", "創る", "造る = build large structures or brew sake; 創る = invent/create original works."),
    entry("hom_21", NuanceKind::Homophone, JlptLevel::N3, "はかる", "へやの広さをまきじゃくで＿＿。", "I measure the room's size with a tape measure.", "測る", "量る", "測る = length/area/time/speed; 量る = weight or volume."),
    entry("hom_22", NuanceKind::Homophone, JlptLevel::N3, "はかる", "さとうの重さをはかりで＿＿。", "I weigh the sugar on a scale.", "量る", "図る", "量る = weight/volume; 図る = plan/attempt/promote."),
    entry("hom_23", NuanceKind::Homophone, JlptLevel::N3, "すすめる", "先生にこのほんを読むように＿＿られた。", "The teacher recommended that I read this book.", "薦め", "進め", "薦める = recommend a book/person; 進める = advance a plan/move forward."),
    entry("hom_24", NuanceKind::Homophone, JlptLevel::N3, "つとめる", "けいさつは市民の安全を守るように＿＿ている。", "Police make efforts to protect citizen safety.", "努め", "勤め", "努める = strive/make an effort; 勤める = work at a company."),

    // --- N3 Synonyms (8) ---
    entry("syn_15", NuanceKind::Synonym, JlptLevel::N3, "as expected", "＿＿雨の日はでんしゃがこんでいます。", "As expected, trains are crowded on rainy days.", "やはり", "かえって", "やはり = as expected / after all; かえって = on the contrary (worse/unexpected)."),
    entry("syn_16", NuanceKind::Synonym, JlptLevel::N3, "contrary", "急いだのに＿＿おくれてしまった。", "I hurried, yet on the contrary ended up late.", "かえって", "やはり", "かえって = opposite/worse result; やはり = as expected."),
    entry("syn_17", NuanceKind::Synonym, JlptLevel::N3, "rather", "バスより＿＿あるいたほうが早い。", "Rather than taking the bus, walking is faster.", "むしろ", "けっして", "むしろ = rather/instead (better choice); けっして pairs with negatives."),
    entry("syn_18", NuanceKind::Synonym, JlptLevel::N3, "eventually", "ながい間病気だったが、きのう＿＿亡くなった。", "After a long illness, he sadly passed away yesterday.", "とうとう", "きっと", "とうとう = finally reached an inevitable outcome (often somber); きっと = confident guess."),
    entry("syn_19", NuanceKind::Synonym, JlptLevel::N3, "firmly", "そのやくそくは＿＿わすれません。", "I will never forget that promise.", "けっして", "たぶん", "けっして + negative = never / by no means; たぶん = probably."),
    entry("syn_20", NuanceKind::Synonym, JlptLevel::N3, "memory", "むかしの友達の名前をやっと＿＿した。", "I finally recalled my old friend's name.", "思い出", "覚え", "思い出す = recall a forgotten memory; 覚える = memorize/learn."),
    entry("syn_21", NuanceKind::Synonym, JlptLevel::N3, "prevent", "じこを＿＿ために安全かくにんをする。", "We run safety checks to prevent accidents.", "防ぐ", "守る", "防ぐ = prevent/ward off harm before it occurs; 守る = protect/obey rules."),
    entry("syn_22", NuanceKind::Synonym, JlptLevel::N3, "inquire", "分からないことは先生に＿＿てください。", "Please ask the teacher about anything unclear.", "尋ね", "訪ね", "尋ねる = ask/inquire; 訪ねる = visit."),

    // --- N2 Homophones (8) ---
    entry("hom_25", NuanceKind::Homophone, JlptLevel::N2, "おさめる", "大学で経済学を＿＿て卒業した。", "I completed my study of economics and graduated.", "修め", "納め", "修める = master a discipline/study; 納める = pay taxes or put away."),
    entry("hom_26", NuanceKind::Homophone, JlptLevel::N2, "おさめる", "毎月きげんまでに税金を＿＿る。", "I pay taxes before the deadline every month.", "納め", "収め", "納める = pay/deliver/store neatly; 収める = achieve success or gather in."),
    entry("hom_27", NuanceKind::Homophone, JlptLevel::N2, "おさめる", "チームはみごとな成功を＿＿た。", "The team achieved splendid success.", "収め", "治め", "収める = obtain results/gain victory; 治める = govern/calm unrest."),
    entry("hom_28", NuanceKind::Homophone, JlptLevel::N2, "あらわす", "きもちをことばで＿＿のはむずかしい。", "It is hard to express feelings in words.", "表す", "現す", "表す = express/represent ideas or symbols; 現す = reveal/become visible."),
    entry("hom_29", NuanceKind::Homophone, JlptLevel::N2, "あらわす", "森のむこうに古いお寺が姿を＿＿た。", "An old temple revealed itself beyond the forest.", "現し", "著し", "現す = make visible/appear; 著す = author/publish a book."),
    entry("hom_30", NuanceKind::Homophone, JlptLevel::N2, "あがる", "会議で新しい問題点が＿＿った。", "A new issue was raised at the meeting.", "挙が", "揚が", "挙がる = be raised/nominated/cited; 揚がる = be deep-fried or hoisted."),
    entry("hom_31", NuanceKind::Homophone, JlptLevel::N2, "かたい", "このせんべいは＿＿て歯がおれそうだ。", "This rice cracker is so hard it might break a tooth.", "硬く", "堅く", "硬い = physically rigid/stiff; 堅い = reliable, conservative, or firm (promise)."),
    entry("hom_32", NuanceKind::Homophone, JlptLevel::N2, "とる", "自然のなかできちょうなデータを＿＿。", "We collect valuable data in nature.", "採る", "捕る", "採る = gather samples/hire/adopt; 捕る = catch animals/criminals."),

    // --- N2 Synonyms (7) ---
    entry("syn_23", NuanceKind::Synonym, JlptLevel::N2, "especially", "くだもの、＿＿りんごがすきです。", "I like fruit, especially apples.", "とりわけ", "ほとんど", "とりわけ = above all / particularly (formal); ほとんど = almost all."),
    entry("syn_24", NuanceKind::Synonym, JlptLevel::N2, "admiration", "＿＿ベテランのしごとは早くて正確だ。", "As you'd expect of a veteran, the work is fast and accurate.", "さすがに", "おそらく", "さすがに = true to reputation / even so; おそらく = probably (formal)."),
    entry("syn_25", NuanceKind::Synonym, JlptLevel::N2, "handle", "この機械はこわれやすいのでていねいに＿＿。", "This machine breaks easily, so handle it carefully.", "扱う", "保つ", "扱う = handle/operate/deal with; 保つ = maintain a state."),
    entry("syn_26", NuanceKind::Synonym, JlptLevel::N2, "maintain", "健康を＿＿ために毎日運動している。", "I exercise every day to maintain my health.", "保つ", "扱う", "保つ = keep/maintain over time; 扱う = handle/treat."),
    entry("syn_27", NuanceKind::Synonym, JlptLevel::N2, "lack", "彼はチームへの配慮が＿＿ている。", "He is lacking consideration for the team.", "欠け", "欠き", "欠ける = intransitive (～が欠ける, something is missing); 欠く = transitive (～を欠く)."),
    entry("syn_28", NuanceKind::Synonym, JlptLevel::N2, "include", "送料を＿＿と全部で五千円になります。", "Including shipping, the total comes to 5,000 yen.", "含める", "含む", "含める = intentionally include in a total; 含む = naturally contain."),
    entry("syn_29", NuanceKind::Synonym, JlptLevel::N2, "refuse", "時間がなくて、その依頼をていねいに＿＿た。", "Having no time, I politely declined the request.", "断っ", "避け", "断る = decline/turn down an offer; 避ける = avoid/steer clear of."),

    // --- N1 Homophones (8) ---
    entry("hom_33", NuanceKind::Homophone, JlptLevel::N1, "はかる", "国際会議で関係改善を＿＿。", "They seek to improve relations at an international summit.", "図る", "測る", "図る = plan/strive to bring about an abstract aim; 測る = physically measure."),
    entry("hom_34", NuanceKind::Homophone, JlptLevel::N1, "あらわす", "教授は日本語史にかんする名著を＿＿た。", "The professor authored a classic book on Japanese history.", "著し", "表し", "著す = write and publish a book; 表す = express/represent."),
    entry("hom_35", NuanceKind::Homophone, JlptLevel::N1, "うつ", "敵の陣地を夜のうちに＿＿。", "They attacked the enemy outpost under cover of night.", "討つ", "打つ", "討つ = strike down an enemy/avenge; 打つ = hit/type/strike."),
    entry("hom_36", NuanceKind::Homophone, JlptLevel::N1, "かたい", "彼女は＿＿仕事ぶりで信用が厚い。", "She is known for steady, dependable work and earns trust.", "堅い", "硬い", "堅い = trustworthy/solid/strict; 硬い = physically hard/stiff."),
    entry("hom_37", NuanceKind::Homophone, JlptLevel::N1, "つぐ", "祖父の伝統工芸の仕事を＿＿ことにした。", "I decided to inherit my grandfather's traditional craft.", "継ぐ", "次ぐ", "継ぐ = succeed/inherit a role or craft; 次ぐ = rank second after."),
    entry("hom_38", NuanceKind::Homophone, JlptLevel::N1, "かえりみる", "自分のこれまでの判断を静かに＿＿。", "I quietly reflect on my past decisions.", "省みる", "顧みる", "省みる = introspect/self-examine; 顧みる = look back on history or care for others."),
    entry("hom_39", NuanceKind::Homophone, JlptLevel::N1, "きわめる", "茶道の道を一生かけて＿＿つもりだ。", "I intend to spend my life mastering the way of tea.", "極める", "決める", "極める = take to the ultimate extreme/master; 決める = decide."),
    entry("hom_40", NuanceKind::Homophone, JlptLevel::N1, "つくる", "ゼロからまったく新しい表現を＿＿出す。", "They create a wholly new form of expression from scratch.", "創り", "造り", "創る = invent/originate creatively; 造る = construct physically or brew."),

    // --- N1 Synonyms (7) ---
    entry("syn_30", NuanceKind::Synonym, JlptLevel::N1, "attempt", "学者たちは新しい仮説の検証を＿＿た。", "Scholars attempted to verify the new hypothesis.", "試み", "試し", "試みる = formally attempt (abstract/academic); 試す = try out practically."),
    entry("syn_31", NuanceKind::Synonym, JlptLevel::N1, "state", "報告書の中で改善案を簡潔に＿＿た。", "They concisely stated the improvement plan in the report.", "述べ", "語っ", "述べる = state views/facts formally; 語る = recount a story or talk earnestly."),
    entry("syn_32", NuanceKind::Synonym, JlptLevel::N1, "approve", "委員会は計画の修正を正式に＿＿た。", "The committee formally approved the plan revision.", "認め", "許し", "認める = recognize/approve formally; 許す = forgive or grant permission."),
    entry("syn_33", NuanceKind::Synonym, JlptLevel::N1, "occur", "設計上の欠陥により重大な障害が＿＿た。", "A critical failure arose due to a design flaw.", "生じ", "起き", "生じる = formal/causal verb for problems/effects arising; 起きる = everyday happen."),
    entry("syn_34", NuanceKind::Synonym, JlptLevel::N1, "escape", "かれはかろうじて重い処分を＿＿た。", "He narrowly escaped a severe penalty.", "免れ", "避け", "免れる = be spared/exempted from punishment or disaster; 避ける = deliberately avoid."),
    entry("syn_35", NuanceKind::Synonym, JlptLevel::N1, "prepare", "非常時に＿＿て食料をたくわえる。", "We stockpile food in preparation for emergencies.", "備え", "準備し", "備える = prepare/equip against contingencies (～に備える); 準備する = general preparation (～を準備する)."),
    entry("syn_36", NuanceKind::Synonym, JlptLevel::N1, "likelihood", "この勢いでは、＿＿目標を上回るだろう。", "At this pace, it will likely exceed the target.", "おそらく", "さすがに", "おそらく = formal high-likelihood conjecture; さすがに = admiration for living up to expectation."),
    // --- Wave 8 Homophones (+20 -> 60 total) ---
    entry("hom_41", NuanceKind::Homophone, JlptLevel::N5, "あく", "このせきは＿＿ていますか。", "Is this seat free?", "空い", "開い", "空く = become empty/unoccupied; 開く = physically open."),
    entry("hom_42", NuanceKind::Homophone, JlptLevel::N5, "きる", "きょうはさむいので、あついコートを＿＿ます。", "It is cold today, so I put on a thick coat.", "着", "切", "着る = wear clothing on the upper body; 切る = cut."),
    entry("hom_43", NuanceKind::Homophone, JlptLevel::N5, "かく", "ノートに山のえを＿＿ました。", "I drew a picture of a mountain in my notebook.", "描き", "書き", "描く = draw or paint a picture; 書く = write letters/text."),
    entry("hom_44", NuanceKind::Homophone, JlptLevel::N5, "すむ", "しゅくだいはもう＿＿ました。", "My homework is already finished.", "済み", "住み", "済む = be finished/settled; 住む = live/reside."),
    entry("hom_45", NuanceKind::Homophone, JlptLevel::N4, "あがる", "てんぷらがおいしそうに＿＿った。", "The tempura finished frying deliciously.", "揚が", "上が", "揚がる = be deep-fried or hoisted; 上がる = go up/rise."),
    entry("hom_46", NuanceKind::Homophone, JlptLevel::N4, "さがす", "まよごの子どもをまちじゅうで＿＿ている。", "They are searching all over town for the lost child.", "捜し", "探し", "捜す = search for something missing/lost; 探す = look for something desired."),
    entry("hom_47", NuanceKind::Homophone, JlptLevel::N4, "おりる", "エレベーターがこわれたので、かいだんを＿＿た。", "The elevator was broken, so I walked down the stairs.", "下り", "降り", "下りる = descend slopes or stairs; 降りる = step off a vehicle."),
    entry("hom_48", NuanceKind::Homophone, JlptLevel::N4, "かえる", "円をドルに＿＿てもらった。", "I had yen exchanged into dollars.", "替え", "変え", "替える/換える = swap/exchange one item for another; 変える = alter state/nature."),
    entry("hom_49", NuanceKind::Homophone, JlptLevel::N3, "あげる", "わかりやすいれいをひとつ＿＿てください。", "Please give one clear example.", "挙げ", "上げ", "挙げる = cite/list examples or nominate; 上げる = raise/give."),
    entry("hom_50", NuanceKind::Homophone, JlptLevel::N3, "うつす", "ほんしゃをとしんに＿＿ことになった。", "It was decided to relocate headquarters to the city center.", "移す", "写す", "移す = transfer/move position; 写す = copy or photograph."),
    entry("hom_51", NuanceKind::Homophone, JlptLevel::N3, "さす", "つよいひざしなので、ひがさを＿＿て歩いた。", "Because the sunlight was strong, I walked carrying a parasol.", "差し", "指し", "差す = hold up an umbrella / shine light; 指す = point at."),
    entry("hom_52", NuanceKind::Homophone, JlptLevel::N3, "つく", "かのじょはあたらしいやくしょくに＿＿た。", "She assumed a new managerial post.", "就い", "着い", "就く = take office/employment; 着く = arrive at a place."),
    entry("hom_53", NuanceKind::Homophone, JlptLevel::N2, "たつ", "そつぎょうしてからもう十年が＿＿った。", "Ten years have already passed since graduation.", "経", "立", "経つ = time elapses; 立つ = stand upright."),
    entry("hom_54", NuanceKind::Homophone, JlptLevel::N2, "のびる", "台風のため、ていしゅつきげんが来週まで＿＿た。", "Because of the typhoon, the deadline was postponed to next week.", "延び", "伸び", "延びる = schedule/deadline is extended or delayed; 伸びる = physically grow/stretch."),
    entry("hom_55", NuanceKind::Homophone, JlptLevel::N2, "やめる", "あたらしいしごとをするため、かいしゃを＿＿た。", "I resigned from the company to take a new job.", "辞め", "止め", "辞める = quit/resign from a post or school; 止める = stop/cease an action or habit."),
    entry("hom_56", NuanceKind::Homophone, JlptLevel::N2, "とける", "むずかしいすうがくのもんだいがやっと＿＿た。", "The hard math problem was finally solved.", "解け", "溶け", "解ける = be solved/untied; 溶ける = melt or dissolve."),
    entry("hom_57", NuanceKind::Homophone, JlptLevel::N1, "さめる", "スープが＿＿ないうちにお召し上がりください。", "Please enjoy the soup before it gets cold.", "冷め", "覚め", "冷める = food/enthusiasm cools down; 覚める = awaken from sleep or illusion."),
    entry("hom_58", NuanceKind::Homophone, JlptLevel::N1, "かえる", "ふゆがすぎれば、はなはつちに＿＿。", "Once winter passes, petals return to the earth.", "還る", "帰る", "還る = revert to origin/nature/cycle; 帰る = go back home."),
    entry("hom_59", NuanceKind::Homophone, JlptLevel::N1, "おかす", "他人のプライバシーを＿＿ことはゆるされない。", "Infringing on another's privacy is unacceptable.", "侵す", "犯す", "侵す = violate territory, rights, or bodies; 犯す = commit a crime or error."),
    entry("hom_60", NuanceKind::Homophone, JlptLevel::N1, "たえる", "かれはながいきびしいしれんに＿＿ぬいた。", "He endured through long, harsh trials.", "堪え", "絶え", "堪える = withstand hardship/be worthy of; 絶える = die out or cease."),
    // --- Wave 8 Synonyms (+16 -> 52 total) ---
    entry("syn_37", NuanceKind::Synonym, JlptLevel::N5, "knowing", "わたしはやまださんを＿＿います。", "I know Mr. Yamada.", "知って", "分かって", "知る = be acquainted with someone/fact; 分かる = comprehend/understand."),
    entry("syn_38", NuanceKind::Synonym, JlptLevel::N5, "returning", "おてあらいからせきに＿＿ました。", "I returned to my seat from the restroom.", "戻り", "帰り", "戻る = go back to a previous spot/seat; 帰る = return home/to one's base."),
    entry("syn_39", NuanceKind::Synonym, JlptLevel::N4, "deciding", "らいげつりょこうにいくと＿＿ました。", "I decided to go on a trip next month.", "決め", "決まり", "決める = transitive (person decides); 決まる = intransitive (something is decided)."),
    entry("syn_40", NuanceKind::Synonym, JlptLevel::N4, "learning", "せんせいにピアノを＿＿ています。", "I am taking piano lessons from a teacher.", "習っ", "学ん", "習う = learn a skill hands-on from a teacher; 学ぶ = study broadly/academically."),
    entry("syn_41", NuanceKind::Synonym, JlptLevel::N4, "continuing", "毎日十分ずつれんしゅうを＿＿ます。", "I keep up ten minutes of practice every day.", "続け", "続き", "続ける = transitive (～を続ける, keep doing); 続く = intransitive (～が続く)."),
    entry("syn_42", NuanceKind::Synonym, JlptLevel::N3, "practice", "よそうと＿＿はだいぶちがっていた。", "What actually happened differed quite a bit from the forecast.", "実際", "現実", "実際 = actual outcome in practice; 現実 = objective reality vs ideals/dreams."),
    entry("syn_43", NuanceKind::Synonym, JlptLevel::N3, "certainty", "このへやにはいるときは、＿＿くつをぬいでください。", "Always take off your shoes when entering this room.", "必ず", "きっと", "必ず = strict rule / without exception; きっと = confident personal guess."),
    entry("syn_44", NuanceKind::Synonym, JlptLevel::N3, "natural", "まちがいをしたらあやまるのは＿＿だ。", "It is only natural to apologize when you make a mistake.", "当たり前", "普通", "当たり前 = morally/logically expected; 普通 = statistically average/ordinary."),
    entry("syn_45", NuanceKind::Synonym, JlptLevel::N3, "memory cue", "＿＿あしたのじゅぎょうはやすみだったはずです。", "If I recall right, tomorrow's class should be canceled.", "確か", "多分", "確か = checking one's own recollection; 多分 = estimating future likelihood."),
    entry("syn_46", NuanceKind::Synonym, JlptLevel::N2, "suddenly", "＿＿おおきな音がして、みんなおどろいた。", "An unexpected loud bang sounded, startling everyone.", "突然", "急に", "突然 = abrupt, unforeseen event; 急に = rapid steep shift in state/slope."),
    entry("syn_47", NuanceKind::Synonym, JlptLevel::N2, "before", "この店は＿＿、ほんやだったらしい。", "I hear this shop used to be a bookstore before.", "以前", "過去", "以前 = formerly / prior to now; 過去 = the past as a broad era or record."),
    entry("syn_48", NuanceKind::Synonym, JlptLevel::N2, "cause", "きかいのこしょうの＿＿をちょうさしている。", "They are investigating the root cause of the machine failure.", "原因", "理由", "原因 = physical/root cause of an issue; 理由 = conscious reason or justification."),
    entry("syn_49", NuanceKind::Synonym, JlptLevel::N2, "showing around", "しんにゅうしゃいんにしゃないを＿＿する。", "I show the new hire around the office.", "案内", "紹介", "案内 = guide/escort through a place; 紹介 = introduce a person or item."),
    entry("syn_50", NuanceKind::Synonym, JlptLevel::N1, "promoting", "せいふがしんエネルギーのどうにゅうを＿＿する。", "The government drives forward the adoption of new energy.", "推進", "促進", "推進 = propel a policy/plan actively; 促進 = accelerate growth/reaction."),
    entry("syn_51", NuanceKind::Synonym, JlptLevel::N1, "preserving", "じゅうようなでんしデータをあんぜんに＿＿する。", "We safely preserve critical electronic data.", "保存", "維持", "保存 = store/preserve records or food intact; 維持 = keep a state/level running."),
    entry("syn_52", NuanceKind::Synonym, JlptLevel::N1, "resolving", "ひとでぶそくを＿＿するため、じどうかをすすめた。", "To eliminate the labor shortage, they advanced automation.", "解消", "解決", "解消 = dissolve a shortage, stress, or mismatch; 解決 = solve a dispute/puzzle."),
];

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Builds a deterministic, JLPT-scoped homophone & synonym nuance drill set,
/// silently prioritizing whichever nuance kind (`nuance_homophone` / `nuance_synonym`)
/// has higher accumulated weakness in `AdaptiveProfile`.
pub fn build_nuance_drill_adaptive(
    max_level: JlptLevel,
    seed: u64,
    count: usize,
    weakness: &BTreeMap<String, u32>,
) -> Vec<NuancePrompt> {
    if count == 0 {
        return Vec::new();
    }
    let mut rng = seed ^ 0x5A17_9C21_D408_33B1;
    let pool: Vec<&NuanceEntry> = NUANCE_BANK
        .iter()
        .filter(|e| e.level <= max_level)
        .collect();
    if pool.is_empty() {
        return Vec::new();
    }

    let mut ranked: Vec<(u32, u64, &NuanceEntry)> = pool
        .into_iter()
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
        .take(count.min(NUANCE_BANK.len()))
        .map(|(_, _, e)| {
            let flip = (splitmix64(&mut rng) & 1) == 1;
            let (options, expected_index) = if flip {
                ([e.distractor.to_string(), e.correct.to_string()], 1)
            } else {
                ([e.correct.to_string(), e.distractor.to_string()], 0)
            };
            NuancePrompt {
                id: e.id,
                kind: e.kind,
                level: e.level,
                stage: level_to_stage(e.level),
                cue: e.cue,
                cloze_jp: e.cloze_jp,
                cloze_en: e.cloze_en,
                options,
                expected_index,
                expected: e.correct,
                distractor: e.distractor,
                note: e.note,
            }
        })
        .collect()
}
