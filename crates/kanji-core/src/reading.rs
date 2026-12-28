//! Pure-Rust offline JLPT N5-N1 reading comprehension (`読解`) mini-passages.
//! All 25 passages, questions, glosses, and translations are originally authored under Apache-2.0.

use crate::model::{ContextualSentence, CurriculumStage, JlptLevel, SentenceToken};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct GlossToken {
    pub surface: &'static str,
    pub reading: &'static str,
    pub gloss: &'static str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReadingPassage {
    pub id: &'static str,
    pub level: JlptLevel,
    pub title: &'static str,
    pub jp_text: &'static str,
    pub en_summary: &'static str,
    pub question: &'static str,
    pub choices: [&'static str; 4],
    pub correct_index: usize,
    pub explanation: &'static str,
    pub vocab: &'static [GlossToken],
}

impl ReadingPassage {
    pub fn stage(self) -> CurriculumStage {
        match self.level {
            JlptLevel::N5 => CurriculumStage::N5Kanji,
            JlptLevel::N4 => CurriculumStage::N4Kanji,
            JlptLevel::N3 => CurriculumStage::N3Kanji,
            JlptLevel::N2 => CurriculumStage::N2Kanji,
            JlptLevel::N1 => CurriculumStage::N1Kanji,
        }
    }

    /// Non-whitespace scalar character count used for `ms/char` reading speed calibration.
    pub fn char_count(self) -> usize {
        self.jp_text
            .chars()
            .filter(|c| !c.is_whitespace())
            .count()
            .max(1)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReadingPrompt {
    pub id: String,
    pub level: JlptLevel,
    pub stage: CurriculumStage,
    pub title: String,
    pub jp_text: String,
    pub en_summary: String,
    pub question: String,
    pub choices: [String; 4],
    pub correct_index: usize,
    pub explanation: String,
    pub char_count: usize,
    pub tokens: Vec<SentenceToken>,
}

impl ReadingPrompt {
    pub fn matches_choice(&self, index: usize) -> bool {
        index == self.correct_index
    }

    pub fn as_sentence(&self) -> ContextualSentence {
        ContextualSentence {
            id: 0,
            jp_text: self.jp_text.clone(),
            en_text: self.en_summary.clone(),
            tokens: self.tokens.clone(),
            target_reading: String::new(),
            target_meaning: String::new(),
            is_compound_fallback: false,
        }
    }
}

const fn g(surface: &'static str, reading: &'static str, gloss: &'static str) -> GlossToken {
    GlossToken {
        surface,
        reading,
        gloss,
    }
}

#[allow(clippy::too_many_arguments)]
const fn pass(
    id: &'static str,
    level: JlptLevel,
    title: &'static str,
    jp_text: &'static str,
    en_summary: &'static str,
    question: &'static str,
    choices: [&'static str; 4],
    correct_index: usize,
    explanation: &'static str,
    vocab: &'static [GlossToken],
) -> ReadingPassage {
    ReadingPassage {
        id,
        level,
        title,
        jp_text,
        en_summary,
        question,
        choices,
        correct_index,
        explanation,
        vocab,
    }
}

/// Losslessly segments `jp_text` into plain and tappable gloss tokens via greedy longest match.
pub fn tokenize_passage(jp_text: &str, vocab: &[GlossToken]) -> Vec<SentenceToken> {
    let mut out = Vec::new();
    let mut plain_start = 0usize;
    let mut i = 0usize;

    while i < jp_text.len() {
        let rest = &jp_text[i..];
        let mut best: Option<&GlossToken> = None;
        for tok in vocab {
            if !tok.surface.is_empty()
                && rest.starts_with(tok.surface)
                && best.is_none_or(|b| tok.surface.len() > b.surface.len())
            {
                best = Some(tok);
            }
        }
        if let Some(tok) = best {
            if plain_start < i {
                out.push(SentenceToken {
                    surface: jp_text[plain_start..i].to_string(),
                    reading: None,
                    gloss: None,
                    is_target: false,
                });
            }
            out.push(SentenceToken {
                surface: tok.surface.to_string(),
                reading: Some(tok.reading.to_string()),
                gloss: Some(tok.gloss.to_string()),
                is_target: false,
            });
            i += tok.surface.len();
            plain_start = i;
        } else {
            let ch = rest.chars().next().expect("non-empty slice");
            i += ch.len_utf8();
        }
    }

    if plain_start < jp_text.len() {
        out.push(SentenceToken {
            surface: jp_text[plain_start..].to_string(),
            reading: None,
            gloss: None,
            is_target: false,
        });
    }
    out
}

/// 25 originally authored offline JLPT N5-N1 reading comprehension passages (5 per level).
pub const READING_PASSAGES: &[ReadingPassage] = &[
    // --- N5 (5) ---
    pass(
        "n5_memo_milk",
        JlptLevel::N5,
        "Fridge memo (メモ)",
        "けんたさんへ。れいぞうこに牛乳がありません。学校のかえりに、えきのまえのスーパーで一本かってください。パンはまだありますから、かわないでください。おかねはテーブルの上にあります。母より。",
        "To Kenta. There is no milk in the fridge. On your way home from school, please buy one bottle at the supermarket in front of the station. We still have bread, so do not buy any. Money is on the table. From Mom.",
        "What should Kenta buy on the way home?",
        [
            "One bottle of milk from the station supermarket.",
            "Milk and bread from the convenience store.",
            "Only bread because milk is already in the fridge.",
            "Nothing; Mom already bought groceries.",
        ],
        0,
        "牛乳がありません (no milk) and パンはまだありますから、かわないでください (do not buy bread).",
        &[
            g("れいぞうこ", "れいぞうこ", "refrigerator"),
            g("牛乳", "ぎゅうにゅう", "milk"),
            g("かえり", "かえり", "way home / return"),
            g("一本", "いっぽん", "one bottle (counter)"),
            g("かわないで", "かわないで", "do not buy"),
        ],
    ),
    pass(
        "n5_library_hours",
        JlptLevel::N5,
        "Library notice (としょかんのあんない)",
        "このとしょかんは、火よう日から日よう日まであいています。朝九じから夜六じまでです。月よう日はやすみです。本はひとり五さつまで、二しゅうかんかりることができます。",
        "This library is open from Tuesday through Sunday, from 9 a.m. to 6 p.m. It is closed on Mondays. Each person may borrow up to 5 books for two weeks.",
        "When is the library closed, and how many books can you borrow?",
        [
            "Closed Mondays; up to 5 books for two weeks.",
            "Closed Sundays; up to 2 books for five weeks.",
            "Closed Tuesdays; up to 5 books for one week.",
            "Open every day; up to 6 books for nine days.",
        ],
        0,
        "月よう日はやすみです (closed Monday) and 五さつまで、二しゅうかん (5 books, 2 weeks).",
        &[
            g("としょかん", "としょかん", "library"),
            g("火よう日", "かようび", "Tuesday"),
            g("月よう日", "げつようび", "Monday"),
            g("五さつ", "ごさつ", "five books (counter)"),
            g("二しゅうかん", "にしゅうかん", "two weeks"),
        ],
    ),
    pass(
        "n5_weekend_plan",
        JlptLevel::N5,
        "Saturday plan (しゅうまつのよてい)",
        "あしたは土曜日です。午前中は、いえでへやのそうじをします。それから、ひるごはんを食べて、午後二じからえきのちかくのカフェでともだちと会います。あめがふったら、えいがかんへ行きます。",
        "Tomorrow is Saturday. In the morning I will clean my room at home. Then I will eat lunch, and from 2 p.m. meet a friend at a cafe near the station. If it rains, we will go to the movie theater.",
        "What will they do if it rains tomorrow?",
        [
            "Go to the movie theater.",
            "Clean the room together at home.",
            "Cancel lunch and stay at the station.",
            "Meet at a park in the morning.",
        ],
        0,
        "あめがふったら、えいがかんへ行きます (If it rains, go to the movie theater).",
        &[
            g("土曜日", "どようび", "Saturday"),
            g("午前中", "ごぜんちゅう", "in the morning"),
            g("そうじ", "そうじ", "cleaning"),
            g("あめがふったら", "あめがふったら", "if it rains"),
            g("えいがかん", "えいがかん", "movie theater"),
        ],
    ),
    pass(
        "n5_cafe_menu",
        JlptLevel::N5,
        "Cafe signboard (カフェのメニュー)",
        "あたらしいカフェが、このまちの東口にできました。コーヒーは四百えんです。サンドイッチといっしょにかうと、七百えんになります。朝七じから十じまでは、あさごはんセットもあります。",
        "A new cafe opened at the east exit of this town. Coffee is 400 yen. If you buy it together with a sandwich, the total is 700 yen. From 7 to 10 a.m., a breakfast set is also available.",
        "How much do coffee and a sandwich cost together?",
        [
            "700 yen.",
            "400 yen.",
            "1,100 yen.",
            "1,000 yen.",
        ],
        0,
        "サンドイッチといっしょにかうと、七百えんになります (together with a sandwich, 700 yen).",
        &[
            g("東口", "ひがしぐち", "east exit"),
            g("四百えん", "よんひゃくえん", "400 yen"),
            g("いっしょに", "いっしょに", "together"),
            g("七百えん", "ななひゃくえん", "700 yen"),
            g("あさごはん", "あさごはん", "breakfast"),
        ],
    ),
    pass(
        "n5_bus_note",
        JlptLevel::N5,
        "Morning bus note (バスのじかん)",
        "まいにち、家のまえのバスていから七じ十五ふんのバスにのります。かいしゃまで三十分ぐらいかかります。でも、きょうはあめがたくさんふっているので、いつもより早く家を出ます。",
        "Every day I catch the 7:15 bus from the stop in front of my house. It takes about 30 minutes to reach the office. However, since it is raining hard today, I am leaving home earlier than usual.",
        "Why is the writer leaving home earlier today?",
        [
            "Because it is raining heavily.",
            "Because the bus stop moved farther away.",
            "Because the 7:15 bus was cancelled.",
            "Because they work in a different city today.",
        ],
        0,
        "きょうはあめがたくさんふっているので、いつもより早く家を出ます (raining heavily → leaving earlier).",
        &[
            g("バスてい", "バスてい", "bus stop"),
            g("三十分", "さんじゅっぷん", "30 minutes"),
            g("たくさん", "たくさん", "a lot / heavily"),
            g("いつもより", "いつもより", "more than usual"),
        ],
    ),
    // --- N4 (5) ---
    pass(
        "n4_email_reschedule",
        JlptLevel::N4,
        "Meeting reschedule (会議の日程変更)",
        "鈴木さん、お疲れさまです。来週の火曜日に予定していた打ち合わせですが、急に大阪へ出張することになったので、水曜日の午後三時に変更していただけませんか。ご都合が悪ければ、木曜日でも大丈夫です。よろしくお願いいたします。",
        "Hi Suzuki. Regarding the meeting scheduled for next Tuesday, I suddenly have to take a business trip to Osaka, so could we move it to Wednesday at 3 p.m.? If that is inconvenient, Thursday also works. Thank you.",
        "Why did the sender ask to reschedule Tuesday's meeting?",
        [
            "They have a sudden business trip to Osaka.",
            "They will be on vacation until Thursday.",
            "Suzuki asked to cancel the meeting.",
            "The office is closed on Tuesdays.",
        ],
        0,
        "急に大阪へ出張することになったので (sudden business trip to Osaka).",
        &[
            g("予定していた", "よていしていた", "had scheduled"),
            g("打ち合わせ", "うちあわせ", "meeting / briefing"),
            g("出張", "しゅっちょう", "business trip"),
            g("変更", "へんこう", "change / reschedule"),
            g("都合が悪ければ", "つごうがわるければ", "if it is inconvenient"),
        ],
    ),
    pass(
        "n4_part_time_shift",
        JlptLevel::N4,
        "Shift notice (アルバイトの連絡)",
        "今週の金曜日は、店のお客さんが多くなる予定なので、いつもより一時間長く働ける人を探しています。手伝える人は、あしたの昼までに店長に電話してください。なお、土曜日のシフトは変わりません。",
        "This Friday we expect many customers at the shop, so we are looking for staff who can work one hour longer than usual. If you can help, please call the store manager by tomorrow noon. Saturday's shift remains unchanged.",
        "What should staff do if they can help on Friday?",
        [
            "Call the store manager by tomorrow noon.",
            "Email headquarters before Friday evening.",
            "Arrive an hour earlier on Saturday instead.",
            "Sign up at the register next week.",
        ],
        0,
        "手伝える人は、あしたの昼までに店長に電話してください。",
        &[
            g("お客さん", "おきゃくさん", "customer / guest"),
            g("一時間", "いちじかん", "one hour"),
            g("探して", "さがして", "looking for"),
            g("店長", "てんちょう", "store manager"),
            g("変わりません", "かわりません", "does not change"),
        ],
    ),
    pass(
        "n4_moving_diary",
        JlptLevel::N4,
        "Moving diary (引っ越しの日記)",
        "先週、駅の近くの新しいアパートに引っ越しました。前の部屋より少し狭くなりましたが、日当たりがとてもいいし、スーパーも歩いて三分なので便利です。まだ荷物が全部片付いていないので、今週の休みに整理するつもりです。",
        "Last week I moved into a new apartment near the station. It is a little smaller than my previous room, but it gets great sunlight and a supermarket is a 3-minute walk away, which is convenient. Not all my luggage is unpacked yet, so I plan to organize it this weekend.",
        "What is one downside of the new apartment?",
        [
            "It is slightly smaller than the previous room.",
            "It is far from the train station.",
            "It gets very little sunlight.",
            "There is no supermarket nearby.",
        ],
        0,
        "前の部屋より少し狭くなりましたが (it became slightly smaller than the previous room).",
        &[
            g("引っ越しました", "ひっこしました", "moved (house)"),
            g("狭く", "せまく", "narrow / small"),
            g("日当たり", "ひあたり", "sunlight exposure"),
            g("荷物", "にもつ", "luggage / belongings"),
            g("片付いていない", "かたづいていない", "not tidied up yet"),
        ],
    ),
    pass(
        "n4_weather_trip",
        JlptLevel::N4,
        "Trip preparation (旅行の準備)",
        "来月の旅行は山に行く予定なので、天気予報をよく調べています。夜は昼より十度以上寒くなることがあるそうです。ですから、薄くて軽い上着だけでなく、暖かいセーターも持っていくことにしました。",
        "Next month's trip is to the mountains, so I am checking the weather forecast carefully. I hear nights can get over 10°C colder than daytime. Therefore I decided to bring not only a thin, light jacket, but also a warm sweater.",
        "Why is the writer packing a warm sweater?",
        [
            "Mountain nights can be over 10°C colder than daytime.",
            "They lost their light jacket earlier this month.",
            "The hotel has no heating in winter.",
            "They plan to ski every afternoon.",
        ],
        0,
        "夜は昼より十度以上寒くなることがあるそうです。",
        &[
            g("天気予報", "てんきよほう", "weather forecast"),
            g("十度以上", "じゅうどいじょう", "over 10 degrees"),
            g("薄くて", "うすくて", "thin"),
            g("上着", "うわぎ", "jacket / outerwear"),
            g("ことにしました", "ことにしました", "decided to"),
        ],
    ),
    pass(
        "n4_bike_repair",
        JlptLevel::N4,
        "Repair slip (自転車屋のお知らせ)",
        "お預かりした自転車の修理が終わりました。後ろのタイヤを交換して、ブレーキも調整しました。費用は合計で四千五百円になります。平日は夜七時まで、日曜日は夕方五時まで開いていますので、ご都合のいい時間にお越しください。",
        "Repairs on the bicycle you left with us are finished. We replaced the rear tire and also adjusted the brakes. The total cost is 4,500 yen. We are open until 7 p.m. on weekdays and 5 p.m. on Sundays, so please come by at a convenient time.",
        "What repair work was completed on the bicycle?",
        [
            "The rear tire was replaced and the brakes were adjusted.",
            "Both tires were replaced and the chain was oiled.",
            "Only the front brake was replaced.",
            "The shop painted the frame and adjusted the seat.",
        ],
        0,
        "後ろのタイヤを交換して、ブレーキも調整しました。",
        &[
            g("修理", "しゅうり", "repair"),
            g("交換", "こうかん", "replacement"),
            g("調整", "ちょうせい", "adjustment"),
            g("合計", "ごうけい", "total"),
            g("平日", "へいじつ", "weekdays"),
        ],
    ),
    // --- N3 (5) ---
    pass(
        "n3_office_paper",
        JlptLevel::N3,
        "Paperless memo (社内のお知らせ)",
        "当社では環境への配慮と経費削減のため、来月から会議の資料をできるだけ電子化することにしました。参加者は事前に共有フォルダーから資料を確認し、必要な場合だけ印刷してください。ただし、外部のお客様との打ち合わせでは、これまでどおり紙の資料を使っても構いません。",
        "To care for the environment and cut costs, our company will digitize meeting handouts as much as possible starting next month. Participants should review files in the shared folder beforehand and print only when necessary. However, paper handouts remain fine for meetings with external clients.",
        "When are paper handouts still explicitly permitted?",
        [
            "In meetings with external clients.",
            "Whenever a meeting lasts over one hour.",
            "Only for new employees during training.",
            "Paper handouts are banned in all situations.",
        ],
        0,
        "外部のお客様との打ち合わせでは、これまでどおり紙の資料を使っても構いません。",
        &[
            g("配慮", "はいりょ", "consideration"),
            g("経費削減", "けいひさくげん", "cost reduction"),
            g("電子化", "でんしか", "digitization"),
            g("事前に", "じぜんに", "in advance"),
            g("構いません", "かまいません", "does not matter / is fine"),
        ],
    ),
    pass(
        "n3_sleep_habit",
        JlptLevel::N3,
        "Evening habit (睡眠とスマホ)",
        "寝る直前までスマートフォンの画面を見ていると、目がさえてしまい、なかなか眠れなくなる人が多いと言われます。私も以前は布団の中で動画を見る癖がありましたが、寝る三十分前に画面を閉じて読書に切り替えたところ、翌朝すっきり起きられるようになりました。小さな習慣ですが、効果は大きいです。",
        "Many people say that staring at a smartphone right before bed wakes up the eyes and makes it hard to fall asleep. I also used to watch videos under the covers, but after switching off the screen 30 minutes before sleep to read instead, I started waking up refreshed. It is a small habit, yet the effect is large.",
        "What change helped the writer wake up refreshed?",
        [
            "Closing the phone 30 minutes before bed and reading instead.",
            "Watching shorter videos while lying in bed.",
            "Going to bed two hours earlier every Friday.",
            "Lowering the bedroom temperature in the morning.",
        ],
        0,
        "寝る三十分前に画面を閉じて読書に切り替えたところ、翌朝すっきり起きられるようになりました。",
        &[
            g("直前", "ちょくぜん", "right before"),
            g("目がさえて", "めがさえて", "feeling wide awake"),
            g("癖", "くせ", "habit"),
            g("切り替えた", "きりかえた", "switched over"),
            g("効果", "こうか", "effect"),
        ],
    ),
    pass(
        "n3_local_library",
        JlptLevel::N3,
        "Weekend study room (地域ニュース)",
        "市の図書館では、中高生が静かに勉強できる自習席が足りないという意見が以前から寄せられていました。これを受けて、来月から二階の会議室を週末だけ自習スペースとして開放することになりました。利用は無料ですが、受付で名前を記入する必要があります。",
        "The city library had long received feedback that quiet study seats for middle and high school students were lacking. In response, the second-floor conference room will open as a study space on weekends starting next month. Use is free, but visitors must write their name at reception.",
        "What is required to use the new weekend study room?",
        [
            "Signing in with your name at the reception desk.",
            "Paying a small hourly reservation fee.",
            "Bringing a teacher's permission letter.",
            "Booking online at least one week ahead.",
        ],
        0,
        "利用は無料ですが、受付で名前を記入する必要があります。",
        &[
            g("中高生", "ちゅうこうせい", "middle & high school students"),
            g("自習席", "じしゅうせき", "self-study seat"),
            g("開放", "かいほう", "opening to the public"),
            g("受付", "うけつけ", "reception desk"),
            g("記入", "きにゅう", "writing in / registering"),
        ],
    ),
    pass(
        "n3_secondhand_books",
        JlptLevel::N3,
        "Used bookstore (古本屋の魅力)",
        "インターネットで検索すれば、どんな本でもすぐに見つかる時代になりました。それでも私がわざわざ近所の古本屋に通うのは、探していなかった一冊に思いがけず出会えるからです。棚を眺めていると、普段なら絶対に手に取らない分野の本に興味がわくことがよくあります。",
        "Searching online lets you find almost any book instantly. Even so, I go out of my way to visit the neighborhood used bookstore because I can unexpectedly discover a book I was not looking for. Browsing the shelves often sparks interest in subjects I would normally never pick up.",
        "Why does the writer keep visiting the local used bookstore?",
        [
            "To unexpectedly discover books outside their usual interests.",
            "Because shipping fees online are always too expensive.",
            "To sell textbooks after every university exam.",
            "Because new releases arrive there before online shops.",
        ],
        0,
        "探していなかった一冊に思いがけず出会えるからです。",
        &[
            g("わざわざ", "わざわざ", "going out of one's way"),
            g("思いがけず", "おもいがけず", "unexpectedly"),
            g("眺めて", "ながめて", "gazing / browsing"),
            g("分野", "ぶんや", "field / genre"),
            g("興味がわく", "きょうみがわく", "interest arises"),
        ],
    ),
    pass(
        "n3_commute_route",
        JlptLevel::N3,
        "Rainy commute (通勤ルートの工夫)",
        "雨の日は電車が遅れやすく、駅がとても混雑します。以前はギリギリに家を出ていたので、少しの遅れでも焦っていました。最近は雨の予報が出た日だけ十五分早く出発し、別の路線を使うことも考えています。時間に余裕ができるだけで、一日の始まりがずっと楽になります。",
        "On rainy days trains are prone to delays and stations get crowded. Previously I left at the last minute, so even a slight delay made me panic. Lately, on days with a rain forecast, I leave 15 minutes early and consider taking an alternate line. Just having spare time makes the start of the day far easier.",
        "What changes when the writer leaves 15 minutes earlier on rainy days?",
        [
            "They start the day much more calmly with spare time.",
            "The train stops running late altogether.",
            "Their office allows them to finish an hour earlier.",
            "They save half the cost of their commuter pass.",
        ],
        0,
        "時間に余裕ができるだけで、一日の始まりがずっと楽になります。",
        &[
            g("混雑", "こんざつ", "congestion / crowding"),
            g("ギリギリ", "ぎりぎり", "at the very last minute"),
            g("焦って", "あせって", "panicking / rushing"),
            g("路線", "ろせん", "rail line / route"),
            g("余裕", "よゆう", "leeway / spare time"),
        ],
    ),
    // --- N2 (5) ---
    pass(
        "n2_remote_work",
        JlptLevel::N2,
        "Remote work balance (在宅勤務の課題)",
        "在宅勤務が普及したことで通勤の負担が減り、仕事と生活の両立がしやすくなったと感じる社員は多い。一方で、ちょっとした疑問をその場で相談しにくくなり、結果として小さな認識のずれが大きな手戻りにつながるケースも目立つ。効率化だけを追うのではなく、顔を合わせる対話の場を意図的に残す工夫が求められている。",
        "As remote work spread, many employees felt less commuting burden and an easier work-life balance. On the other hand, quick questions became harder to ask on the spot, causing small mismatches in understanding to snowball into major rework. Rather than chasing efficiency alone, deliberate efforts to preserve face-to-face dialogue are needed.",
        "What risk of remote work does the passage emphasize?",
        [
            "Small misunderstandings escalating into major rework without quick check-ins.",
            "Rising commuting costs for suburban employees.",
            "Employees refusing to use video conferencing software.",
            "Offices running out of meeting rooms permanently.",
        ],
        0,
        "小さな認識のずれが大きな手戻りにつながるケースも目立つ。",
        &[
            g("普及", "ふきゅう", "widespread adoption"),
            g("両立", "りょうりつ", "balancing two things"),
            g("認識のずれ", "にんしきのずれ", "mismatch in understanding"),
            g("手戻り", "てもどり", "rework"),
            g("意図的に", "いとてきに", "deliberately"),
        ],
    ),
    pass(
        "n2_food_loss",
        JlptLevel::N2,
        "Food waste (食品ロス削減)",
        "スーパーなどでは消費期限が近づいた商品を値引きして販売する動きが広がっているが、それだけでは廃棄を減らすのに限界がある。消費者自身も、すぐに食べる予定の食品なら棚の手前から取るといった小さな行動を意識すべきだ。流通側と買い手側の双方が少しずつ歩み寄ることで、初めて持続可能な仕組みになる。",
        "Discounting items nearing expiration is growing at supermarkets, yet that alone has limits for cutting waste. Consumers themselves should also make small choices like grabbing items from the front of the shelf when planning to eat them soon. Only when both retailers and shoppers meet halfway does the system become sustainable.",
        "What action does the author ask shoppers to take?",
        [
            "Take items near the front of the shelf if eating them soon.",
            "Avoid buying discounted products altogether.",
            "Shop only once per month to prevent impulse spending.",
            "Demand longer expiration dates on fresh produce.",
        ],
        0,
        "すぐに食べる予定の食品なら棚の手前から取るといった小さな行動を意識すべきだ。",
        &[
            g("消費期限", "しょうひきげん", "use-by date"),
            g("廃棄", "はいき", "disposal / waste"),
            g("手前", "てまえ", "front / nearest side"),
            g("歩み寄る", "あゆみよる", "meet halfway / compromise"),
            g("持続可能", "じぞくかのう", "sustainable"),
        ],
    ),
    pass(
        "n2_public_design",
        JlptLevel::N2,
        "Universal design (街づくりと設計)",
        "駅や公園の案内表示が見やすくなれば、高齢者や外国人旅行者だけでなく、急いでいる通勤客にも大きな助けになる。特定の利用者のためだけに特別な設備を設けるのではなく、最初から誰にとっても分かりやすい設計を心がけることが、結果的に社会全体の利便性と安全性を高めることにつながるのである。",
        "Clearer signage at stations and parks helps not only seniors and foreign travelers, but also rushing commuters. Rather than building special fixtures solely for one group, aiming from the start for designs everyone finds clear ends up raising convenience and safety across society as a whole.",
        "What is the main advantage of designing for everyone from the start?",
        [
            "It improves convenience and safety across society as a whole.",
            "It eliminates the need for any station staff.",
            "It lowers construction timelines to half.",
            "It ensures only tourists use public signage.",
        ],
        0,
        "最初から誰にとっても分かりやすい設計を心がけることが、結果的に社会全体の利便性と安全性を高める。",
        &[
            g("案内表示", "あんないひょうじ", "directional signage"),
            g("通勤客", "つうきんきゃく", "commuters"),
            g("設ける", "もうける", "to establish / install"),
            g("利便性", "りべんせい", "convenience"),
            g("安全性", "あんぜんせい", "safety"),
        ],
    ),
    pass(
        "n2_skill_learning",
        JlptLevel::N2,
        "Learning plateaus (学習の停滞期)",
        "外国語や楽器の練習を続けていると、ある時期から上達を実感できなくなる停滞期が必ず訪れる。ここで才能がないと決めつけて諦めるのは早計だ。表面上の変化が見えなくても、基礎的な処理は着実に自動化されていることが多い。むしろ評価基準を少し変え、以前より楽にこなせる部分に目を向けることで、継続の意欲を保ちやすくなる。",
        "When practicing a language or instrument, a plateau inevitably arrives where progress stops feeling tangible. Concluding you lack talent and quitting is premature. Even without visible surface change, foundational processing is often becoming steadily automated. Shifting your yardstick slightly to notice what now feels easier helps sustain motivation.",
        "How does the author advise keeping motivation during a plateau?",
        [
            "Notice foundational tasks that have quietly become easier.",
            "Assume a plateau proves you have reached peak talent.",
            "Switch to a completely new hobby every few months.",
            "Ignore basic drills and practice only rare exceptions.",
        ],
        0,
        "評価基準を少し変え、以前より楽にこなせる部分に目を向けることで、継続の意欲を保ちやすくなる。",
        &[
            g("実感", "じっかん", "tangible sense"),
            g("停滞期", "ていたいき", "plateau / stagnation period"),
            g("早計", "そうけい", "premature / hasty"),
            g("自動化", "じどうか", "automation"),
            g("評価基準", "ひょうかきじゅん", "evaluation criteria"),
        ],
    ),
    pass(
        "n2_museum_audio",
        JlptLevel::N2,
        "Audio guides (博物館の音声ガイド)",
        "展示物の解説文は限られたスペースに収める必要があるため、どうしても専門用語が多くなりがちだ。これに対して音声ガイドは、背景となる逸話を交えながら耳で理解できるため、予備知識が少ない来場者でも作品の世界に入り込みやすい。視覚と聴覚を組み合わせることで、記憶に残る体験の質は大きく向上する。",
        "Exhibit plaques must fit in tight spaces, so they tend to pack in technical terms. Audio guides, by contrast, weave in background anecdotes you can absorb by ear, making it easier for visitors with little prior knowledge to enter the work's world. Combining sight and sound greatly elevates how memorable the visit feels.",
        "Why do audio guides help visitors who lack prior knowledge?",
        [
            "They convey background stories orally rather than cramped jargon.",
            "They let visitors skip looking at the actual exhibits.",
            "They replace every museum label with quizzes.",
            "They restrict tours to specialists only.",
        ],
        0,
        "背景となる逸話を交えながら耳で理解できるため、予備知識が少ない来場者でも作品の世界に入り込みやすい。",
        &[
            g("解説文", "かいせつぶん", "explanatory plaque text"),
            g("専門用語", "せんもんようご", "technical jargon"),
            g("逸話", "いつわ", "anecdote"),
            g("予備知識", "よびちしき", "prior knowledge"),
            g("聴覚", "ちょうかく", "sense of hearing"),
        ],
    ),
    // --- N1 (5) ---
    pass(
        "n1_urban_silence",
        JlptLevel::N1,
        "Urban quietness (都市における静寂の価値)",
        "情報機器が常時つながり、視覚や聴覚への刺激が絶え間なく流れ込む現代の都市では、何もしない空白の時間がいつの間にか「無駄」と見なされがちである。しかし、思考が最も柔軟に結びつくのは、むしろ外部からの入力を意識的に遮断した静寂の中だ。利便性を追求してあらゆる隙間を埋め尽くすことは、かえって人間の創造的な余力を削ぐ結果になりかねない。",
        "In modern cities where devices stay constantly connected and sensory stimuli stream in nonstop, idle empty time easily gets labeled wasteful. Yet thoughts connect most flexibly in silence, when external input is deliberately blocked out. Filling every gap in pursuit of convenience risks eroding human creative reserve.",
        "What paradox does the author warn about in connected modern cities?",
        [
            "Eliminating every spare moment for convenience can erode creative capacity.",
            "Constant silence slows down basic information processing.",
            "Devices disconnect too frequently to sustain urban work.",
            "Visual media has completely replaced spoken language.",
        ],
        0,
        "利便性を追求してあらゆる隙間を埋め尽くすことは、かえって人間の創造的な余力を削ぐ結果になりかねない。",
        &[
            g("絶え間なく", "たえまなく", "incessantly"),
            g("空白の時間", "くうはくのじかん", "empty / unscheduled time"),
            g("遮断", "しゃだん", "cutting off / blocking"),
            g("静寂", "せいじゃく", "stillness / silence"),
            g("余力", "よりょく", "reserve capacity"),
        ],
    ),
    pass(
        "n1_translation_limits",
        JlptLevel::N1,
        "Translation (翻訳の限界と再創造)",
        "異言語間の翻訳を単なる語彙の置き換えと捉える見方は、表層的な正確さを重んじるあまり、原文が帯びるリズムや行間の含みを損ないやすい。優れた翻訳者は、直訳ではこぼれ落ちる文化的な文脈を踏まえたうえで、訳先の言語として自然に響く表現を編み直す。すなわち翻訳とは、忠実さを口実に機械的な写しを作ることではなく、制約の中での再創造にほかならない。",
        "Viewing translation as mere word substitution prizes surface accuracy so heavily that it harms the source's rhythm and unspoken nuance. Skilled translators account for cultural context lost in literal phrasing and reweave expressions that sound natural in the target language. Translation is thus not mechanical copying under the banner of fidelity, but re-creation within constraints.",
        "How does the passage define skilled translation?",
        [
            "A constrained re-creation that renders rhythm and cultural nuance naturally.",
            "A mechanical word-for-word copy faithful to dictionary glosses.",
            "Abandoning the original text to write an unrelated story.",
            "Removing all cultural references so texts stay brief.",
        ],
        0,
        "忠実さを口実に機械的な写しを作ることではなく、制約の中での再創造にほかならない。",
        &[
            g("表層的", "ひょうそうてき", "superficial"),
            g("行間の含み", "ぎょうかんのふくみ", "reading-between-the-lines nuance"),
            g("こぼれ落ちる", "こぼれおちる", "slip through / be lost"),
            g("口実", "こうじつ", "pretext / excuse"),
            g("再創造", "さいそうぞう", "re-creation"),
        ],
    ),
    pass(
        "n1_craft_preservation",
        JlptLevel::N1,
        "Traditional crafts (伝統工芸の継承)",
        "伝統工芸の継承が危ぶまれる背景には、後継者不足や需要の低迷がよく挙げられるが、見落とされがちなのが「使い手の目」の劣化である。職人の技量は、その差異を見抜き、相応の対価を払おうとする社会の審美眼によって支えられてきた。単に製造工程を記録し保存するだけでは不十分であり、日常の中で本物に触れ、価値を問い直す文化そのものを再生する必要がある。",
        "Shortages of successors and weak demand are often cited behind endangered crafts, yet the erosion of users' discerning eyes is easily overlooked. Craft mastery has been sustained by a public aesthetic sense willing to notice subtle differences and pay accordingly. Merely archiving steps is insufficient; we must revive a culture that handles authentic goods daily and questions value.",
        "What overlooked factor weakens traditional crafts according to the author?",
        [
            "Declining discernment among users who recognize and pay for fine quality.",
            "Excessive government bans on documenting production methods.",
            "Overproduction of handmade luxury ceramics abroad.",
            "Too many apprentices competing for a single studio.",
        ],
        0,
        "見落とされがちなのが「使い手の目」の劣化である。",
        &[
            g("後継者不足", "こうけいしゃぶそく", "shortage of successors"),
            g("劣化", "れっか", "deterioration / erosion"),
            g("見抜き", "みぬき", "seeing through / discerning"),
            g("審美眼", "しんびがん", "aesthetic / discerning eye"),
            g("対価", "たいか", "fair compensation / price"),
        ],
    ),
    pass(
        "n1_data_judgment",
        JlptLevel::N1,
        "Data and judgment (データと意思決定)",
        "定量データの蓄積は意思決定の透明性を高めるうえで不可欠だが、指標が精緻になればなるほど、数値化できない要素が議論から排除される傾向も強まる。どれほど高度な分析モデルであっても、前提条件の選択や価値判断までは肩代わりできない。数字を根拠として盲信するのではなく、その背後にある欠落や偏りを問い直す姿勢こそが、専門家に求められる資質である。",
        "Accumulating quantitative data is vital for transparent decisions, yet the more refined metrics grow, the stronger the tendency to exclude unquantifiable factors from debate. No analytical model, however sophisticated, can shoulder premise selection or value judgment. Rather than trusting numbers blindly, questioning the omissions and biases behind them is the mark of a specialist.",
        "What attitude does the author say specialists must maintain with data models?",
        [
            "Question what metrics omit or bias instead of trusting numbers blindly.",
            "Replace every qualitative discussion with finer numerical scores.",
            "Reject quantitative records because they are always fabricated.",
            "Delegate value judgments entirely to analytical algorithms.",
        ],
        0,
        "数字を根拠として盲信するのではなく、その背後にある欠落や偏りを問い直す姿勢こそが、専門家に求められる。",
        &[
            g("定量データ", "ていりょうデータ", "quantitative data"),
            g("精緻", "せいち", "refined / intricate"),
            g("肩代わり", "かたがわり", "taking over on someone's behalf"),
            g("盲信", "もうしん", "blind faith"),
            g("偏り", "かたより", "bias / skew"),
        ],
    ),
    pass(
        "n1_archive_memory",
        JlptLevel::N1,
        "Archives & memory (記録と記憶の非対称性)",
        "社会が残す公的な記録は、しばしば時代の勝者や制度の視点に偏って編成されるため、そこから零れ落ちた生活者の実感は後世に伝わりにくい。個人の日記や手紙といった私的な資料が歴史研究において重視されるのは、まさに公文書の整然とした物語を相対化し、別の角度から当時の矛盾を照らし出すからだ。記録を鵜呑みにせず、残らなかった声にも想像力を働かせることが求められる。",
        "Public records are often curated from the vantage point of victors and institutions, making ordinary people's lived feelings hard to pass down. Historians prize private sources like diaries and letters precisely because they relativize neat official narratives and illuminate era-specific contradictions from another angle. Rather than swallowing records whole, we must imagine the voices that went unrecorded.",
        "Why do historians place high value on private letters and diaries?",
        [
            "They counterbalance official narratives and expose overlooked contradictions.",
            "They are more formally formatted than government documents.",
            "They eliminate the need to imagine unrecorded perspectives.",
            "They reflect solely the viewpoint of victorious institutions.",
        ],
        0,
        "公文書の整然とした物語を相対化し、別の角度から当時の矛盾を照らし出すからだ。",
        &[
            g("公的", "こうてき", "official / public"),
            g("零れ落ちた", "こぼれおちた", "slipped through / excluded"),
            g("相対化", "そうたいか", "relativizing / placing in perspective"),
            g("鵜呑み", "うのみ", "swallowing uncritically"),
            g("矛盾", "むじゅん", "contradiction"),
        ],
    ),
];

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

/// Deterministically builds an offline reading comprehension drill scoped up to `max_level`.
/// Shuffles both passage order and the 4 answer choices via `splitmix64`.
pub fn build_reading_drill(max_level: JlptLevel, seed: u64, count: usize) -> Vec<ReadingPrompt> {
    let mut pool: Vec<ReadingPassage> = READING_PASSAGES
        .iter()
        .copied()
        .filter(|p| p.level <= max_level)
        .collect();
    if pool.is_empty() || count == 0 {
        return Vec::new();
    }

    let mut rng = seed.wrapping_add(0xD1D1_1D1D_2468_ACE0);
    for i in (1..pool.len()).rev() {
        let j = (splitmix64(&mut rng) as usize) % (i + 1);
        pool.swap(i, j);
    }

    pool.into_iter()
        .take(count)
        .map(|p| {
            let mut order = [0usize, 1, 2, 3];
            for i in (1..4).rev() {
                let j = (splitmix64(&mut rng) as usize) % (i + 1);
                order.swap(i, j);
            }
            let choices = [
                p.choices[order[0]].to_string(),
                p.choices[order[1]].to_string(),
                p.choices[order[2]].to_string(),
                p.choices[order[3]].to_string(),
            ];
            let correct_index = order
                .iter()
                .position(|&orig| orig == p.correct_index)
                .unwrap_or(0);
            ReadingPrompt {
                id: p.id.to_string(),
                level: p.level,
                stage: p.stage(),
                title: p.title.to_string(),
                jp_text: p.jp_text.to_string(),
                en_summary: p.en_summary.to_string(),
                question: p.question.to_string(),
                choices,
                correct_index,
                explanation: p.explanation.to_string(),
                char_count: p.char_count(),
                tokens: tokenize_passage(p.jp_text, p.vocab),
            }
        })
        .collect()
}
