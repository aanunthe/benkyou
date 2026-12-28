use crate::kanjivg::{dakuten_mark_strokes, handakuten_mark_strokes, KvgGlyph};
use kanji_core::{
    ContextualSentence, CurriculumStage, ItemId, ItemKind, SentenceToken, StrokeData, StudyItem,
};
use std::collections::HashMap;

struct GojuonSpec {
    glyph: char,
    reading: &'static str,
    romaji: &'static str,
    word_jp: &'static str,
    word_reading: &'static str,
    word_en: &'static str,
    note: Option<&'static str>,
}

struct DrillSpec {
    literal: &'static str,
    reading: &'static str,
    meaning: &'static str,
    category: &'static str,
    note: &'static str,
    example_jp: &'static str,
    example_en: &'static str,
}

const HIRAGANA_GOJUON: &[GojuonSpec] = &[
    GojuonSpec { glyph: 'あ', reading: "あ", romaji: "a", word_jp: "あさ", word_reading: "あさ", word_en: "morning", note: Some("3 strokes. Keep the final loop open and balanced.") },
    GojuonSpec { glyph: 'い', reading: "い", romaji: "i", word_jp: "いぬ", word_reading: "いぬ", word_en: "dog", note: None },
    GojuonSpec { glyph: 'う', reading: "う", romaji: "u", word_jp: "うみ", word_reading: "うみ", word_en: "sea", note: None },
    GojuonSpec { glyph: 'え', reading: "え", romaji: "e", word_jp: "えき", word_reading: "えき", word_en: "station", note: None },
    GojuonSpec { glyph: 'お', reading: "お", romaji: "o", word_jp: "おと", word_reading: "おと", word_en: "sound", note: Some("Do not confuse with あ: stroke 2 drops straight then loops.") },
    GojuonSpec { glyph: 'か', reading: "か", romaji: "ka", word_jp: "かわ", word_reading: "かわ", word_en: "river", note: None },
    GojuonSpec { glyph: 'き', reading: "き", romaji: "ki", word_jp: "きく", word_reading: "きく", word_en: "to listen", note: Some("Handwritten form breaks strokes 3 and 4 (not connected like print).") },
    GojuonSpec { glyph: 'く', reading: "く", romaji: "ku", word_jp: "くち", word_reading: "くち", word_en: "mouth", note: None },
    GojuonSpec { glyph: 'け', reading: "け", romaji: "ke", word_jp: "けさ", word_reading: "けさ", word_en: "this morning", note: None },
    GojuonSpec { glyph: 'こ', reading: "こ", romaji: "ko", word_jp: "こえ", word_reading: "こえ", word_en: "voice", note: None },
    GojuonSpec { glyph: 'さ', reading: "さ", romaji: "sa", word_jp: "さくら", word_reading: "さくら", word_en: "cherry blossom", note: Some("Compare with ち: さ slopes downward-left, ち sweeps right.") },
    GojuonSpec { glyph: 'し', reading: "し", romaji: "shi", word_jp: "しろ", word_reading: "しろ", word_en: "white", note: None },
    GojuonSpec { glyph: 'す', reading: "す", romaji: "su", word_jp: "すし", word_reading: "すし", word_en: "sushi", note: None },
    GojuonSpec { glyph: 'せ', reading: "せ", romaji: "se", word_jp: "せかい", word_reading: "せかい", word_en: "world", note: None },
    GojuonSpec { glyph: 'そ', reading: "そ", romaji: "so", word_jp: "そら", word_reading: "そら", word_en: "sky", note: Some("Single continuous stroke in KanjiVG textbook style.") },
    GojuonSpec { glyph: 'た', reading: "た", romaji: "ta", word_jp: "たべる", word_reading: "たべる", word_en: "to eat", note: None },
    GojuonSpec { glyph: 'ち', reading: "ち", romaji: "chi", word_jp: "ちず", word_reading: "ちず", word_en: "map", note: Some("Compare with さ: ち mirrors horizontally.") },
    GojuonSpec { glyph: 'つ', reading: "つ", romaji: "tsu", word_jp: "つき", word_reading: "つき", word_en: "moon", note: None },
    GojuonSpec { glyph: 'て', reading: "て", romaji: "te", word_jp: "てがみ", word_reading: "てがみ", word_en: "letter", note: None },
    GojuonSpec { glyph: 'と', reading: "と", romaji: "to", word_jp: "とり", word_reading: "とり", word_en: "bird", note: None },
    GojuonSpec { glyph: 'な', reading: "な", romaji: "na", word_jp: "なつ", word_reading: "なつ", word_en: "summer", note: None },
    GojuonSpec { glyph: 'に', reading: "に", romaji: "ni", word_jp: "にわ", word_reading: "にわ", word_en: "garden", note: None },
    GojuonSpec { glyph: 'ぬ', reading: "ぬ", romaji: "nu", word_jp: "ぬの", word_reading: "ぬの", word_en: "cloth", note: Some("Compare with め: ぬ ends with a small right-side loop.") },
    GojuonSpec { glyph: 'ね', reading: "ね", romaji: "ne", word_jp: "ねこ", word_reading: "ねこ", word_en: "cat", note: Some("Compare with れ & わ: ね ends with a closed loop.") },
    GojuonSpec { glyph: 'の', reading: "の", romaji: "no", word_jp: "のむ", word_reading: "のむ", word_en: "to drink", note: None },
    GojuonSpec { glyph: 'は', reading: "は", romaji: "ha", word_jp: "はな", word_reading: "はな", word_en: "flower", note: Some("Compare with ほ: は has one horizontal cross-bar.") },
    GojuonSpec { glyph: 'ひ', reading: "ひ", romaji: "hi", word_jp: "ひと", word_reading: "ひと", word_en: "person", note: None },
    GojuonSpec { glyph: 'ふ', reading: "ふ", romaji: "fu", word_jp: "ふゆ", word_reading: "ふゆ", word_en: "winter", note: None },
    GojuonSpec { glyph: 'へ', reading: "へ", romaji: "he", word_jp: "へや", word_reading: "へや", word_en: "room", note: None },
    GojuonSpec { glyph: 'ほ', reading: "ほ", romaji: "ho", word_jp: "ほし", word_reading: "ほし", word_en: "star", note: Some("Compare with は: ほ has two horizontal bars and does not poke above the top.") },
    GojuonSpec { glyph: 'ま', reading: "ま", romaji: "ma", word_jp: "まち", word_reading: "まち", word_en: "town", note: None },
    GojuonSpec { glyph: 'み', reading: "み", romaji: "mi", word_jp: "みず", word_reading: "みず", word_en: "water", note: None },
    GojuonSpec { glyph: 'む', reading: "む", romaji: "mu", word_jp: "むし", word_reading: "むし", word_en: "insect", note: None },
    GojuonSpec { glyph: 'め', reading: "め", romaji: "me", word_jp: "めがね", word_reading: "めがね", word_en: "glasses", note: Some("Compare with ぬ: め has no ending loop.") },
    GojuonSpec { glyph: 'も', reading: "も", romaji: "mo", word_jp: "もり", word_reading: "もり", word_en: "forest", note: Some("Draw the vertical curve first, then the two horizontal bars.") },
    GojuonSpec { glyph: 'や', reading: "や", romaji: "ya", word_jp: "やま", word_reading: "やま", word_en: "mountain", note: None },
    GojuonSpec { glyph: 'ゆ', reading: "ゆ", romaji: "yu", word_jp: "ゆき", word_reading: "ゆき", word_en: "snow", note: None },
    GojuonSpec { glyph: 'よ', reading: "よ", romaji: "yo", word_jp: "よる", word_reading: "よる", word_en: "night", note: None },
    GojuonSpec { glyph: 'ら', reading: "ら", romaji: "ra", word_jp: "らく", word_reading: "らく", word_en: "easy", note: None },
    GojuonSpec { glyph: 'り', reading: "り", romaji: "ri", word_jp: "りんご", word_reading: "りんご", word_en: "apple", note: None },
    GojuonSpec { glyph: 'る', reading: "る", romaji: "ru", word_jp: "るす", word_reading: "るす", word_en: "absence", note: Some("Compare with ろ: る ends with a small closed loop.") },
    GojuonSpec { glyph: 'れ', reading: "れ", romaji: "re", word_jp: "れきし", word_reading: "れきし", word_en: "history", note: Some("Compare with ね & わ: れ kicks outward at the bottom right.") },
    GojuonSpec { glyph: 'ろ', reading: "ろ", romaji: "ro", word_jp: "ろく", word_reading: "ろく", word_en: "six", note: Some("Compare with る: ろ leaves the bottom open.") },
    GojuonSpec { glyph: 'わ', reading: "わ", romaji: "wa", word_jp: "わたし", word_reading: "わたし", word_en: "I / me", note: Some("Compare with ね & れ: わ curves cleanly inward with no loop or kick.") },
    GojuonSpec { glyph: 'を', reading: "を", romaji: "wo", word_jp: "みずをのむ", word_reading: "みずをのむ", word_en: "drink water (object particle)", note: None },
    GojuonSpec { glyph: 'ん', reading: "ん", romaji: "n", word_jp: "ほん", word_reading: "ほん", word_en: "book", note: None },
];

const KATAKANA_GOJUON: &[GojuonSpec] = &[
    GojuonSpec { glyph: 'ア', reading: "あ", romaji: "a", word_jp: "アイス", word_reading: "あいす", word_en: "ice cream", note: None },
    GojuonSpec { glyph: 'イ', reading: "い", romaji: "i", word_jp: "インク", word_reading: "いんく", word_en: "ink", note: None },
    GojuonSpec { glyph: 'ウ', reading: "う", romaji: "u", word_jp: "ウール", word_reading: "うーる", word_en: "wool", note: Some("Compare with ワ & ク: ウ has a short top vertical tick.") },
    GojuonSpec { glyph: 'エ', reading: "え", romaji: "e", word_jp: "エアコン", word_reading: "えあこん", word_en: "air conditioner", note: None },
    GojuonSpec { glyph: 'オ', reading: "お", romaji: "o", word_jp: "オレンジ", word_reading: "おれんじ", word_en: "orange", note: None },
    GojuonSpec { glyph: 'カ', reading: "か", romaji: "ka", word_jp: "カメラ", word_reading: "かめら", word_en: "camera", note: None },
    GojuonSpec { glyph: 'キ', reading: "き", romaji: "ki", word_jp: "ギター", word_reading: "ぎたー", word_en: "guitar", note: None },
    GojuonSpec { glyph: 'ク', reading: "く", romaji: "ku", word_jp: "クラス", word_reading: "くらす", word_en: "class", note: Some("Compare with ワ: ク has no left vertical stroke.") },
    GojuonSpec { glyph: 'ケ', reading: "け", romaji: "ke", word_jp: "ケーキ", word_reading: "けーき", word_en: "cake", note: None },
    GojuonSpec { glyph: 'コ', reading: "こ", romaji: "ko", word_jp: "コーヒー", word_reading: "こーひー", word_en: "coffee", note: None },
    GojuonSpec { glyph: 'サ', reading: "さ", romaji: "sa", word_jp: "サラダ", word_reading: "さらだ", word_en: "salad", note: None },
    GojuonSpec { glyph: 'シ', reading: "し", romaji: "shi", word_jp: "シャツ", word_reading: "しゃつ", word_en: "shirt", note: Some("Critical pair シ vs ツ: シ dashes are stacked horizontally and stroke 3 sweeps UP from bottom-left.") },
    GojuonSpec { glyph: 'ス', reading: "す", romaji: "su", word_jp: "スポーツ", word_reading: "すぽーつ", word_en: "sports", note: None },
    GojuonSpec { glyph: 'セ', reading: "せ", romaji: "se", word_jp: "セーター", word_reading: "せーたー", word_en: "sweater", note: None },
    GojuonSpec { glyph: 'ソ', reading: "そ", romaji: "so", word_jp: "ソファ", word_reading: "そふぁ", word_en: "sofa", note: Some("Critical pair ソ vs ン: ソ starts at the top and sweeps steeply DOWN from top-right.") },
    GojuonSpec { glyph: 'タ', reading: "た", romaji: "ta", word_jp: "タオル", word_reading: "たおる", word_en: "towel", note: None },
    GojuonSpec { glyph: 'チ', reading: "ち", romaji: "chi", word_jp: "チーズ", word_reading: "ちーず", word_en: "cheese", note: None },
    GojuonSpec { glyph: 'ツ', reading: "つ", romaji: "tsu", word_jp: "ツアー", word_reading: "つあー", word_en: "tour", note: Some("Critical pair ツ vs シ: ツ dashes sit side-by-side and stroke 3 sweeps DOWN from top-right.") },
    GojuonSpec { glyph: 'テ', reading: "て", romaji: "te", word_jp: "テレビ", word_reading: "てれび", word_en: "television", note: None },
    GojuonSpec { glyph: 'ト', reading: "と", romaji: "to", word_jp: "トマト", word_reading: "とまと", word_en: "tomato", note: None },
    GojuonSpec { glyph: 'ナ', reading: "な", romaji: "na", word_jp: "ナイフ", word_reading: "ないふ", word_en: "knife", note: None },
    GojuonSpec { glyph: 'ニ', reading: "に", romaji: "ni", word_jp: "ニュース", word_reading: "にゅーす", word_en: "news", note: None },
    GojuonSpec { glyph: 'ヌ', reading: "ぬ", romaji: "nu", word_jp: "ヌードル", word_reading: "ぬーどる", word_en: "noodle", note: None },
    GojuonSpec { glyph: 'ネ', reading: "ね", romaji: "ne", word_jp: "ネクタイ", word_reading: "ねくたい", word_en: "necktie", note: None },
    GojuonSpec { glyph: 'ノ', reading: "の", romaji: "no", word_jp: "ノート", word_reading: "のーと", word_en: "notebook", note: None },
    GojuonSpec { glyph: 'ハ', reading: "は", romaji: "ha", word_jp: "ハム", word_reading: "はむ", word_en: "ham", note: None },
    GojuonSpec { glyph: 'ヒ', reading: "ひ", romaji: "hi", word_jp: "ヒント", word_reading: "ひんと", word_en: "hint", note: None },
    GojuonSpec { glyph: 'フ', reading: "ふ", romaji: "fu", word_jp: "フォーク", word_reading: "ふぉーく", word_en: "fork", note: None },
    GojuonSpec { glyph: 'ヘ', reading: "へ", romaji: "he", word_jp: "ヘルメット", word_reading: "へるめっと", word_en: "helmet", note: None },
    GojuonSpec { glyph: 'ホ', reading: "ほ", romaji: "ho", word_jp: "ホテル", word_reading: "ほてる", word_en: "hotel", note: None },
    GojuonSpec { glyph: 'マ', reading: "ま", romaji: "ma", word_jp: "マップ", word_reading: "まっぷ", word_en: "map", note: None },
    GojuonSpec { glyph: 'ミ', reading: "み", romaji: "mi", word_jp: "ミルク", word_reading: "みるく", word_en: "milk", note: None },
    GojuonSpec { glyph: 'ム', reading: "む", romaji: "mu", word_jp: "チーム", word_reading: "ちーむ", word_en: "team", note: None },
    GojuonSpec { glyph: 'メ', reading: "め", romaji: "me", word_jp: "メニュー", word_reading: "めにゅー", word_en: "menu", note: None },
    GojuonSpec { glyph: 'モ', reading: "も", romaji: "mo", word_jp: "モデル", word_reading: "もでる", word_en: "model", note: None },
    GojuonSpec { glyph: 'ヤ', reading: "や", romaji: "ya", word_jp: "タイヤ", word_reading: "たいや", word_en: "tire", note: None },
    GojuonSpec { glyph: 'ユ', reading: "ゆ", romaji: "yu", word_jp: "ユニーク", word_reading: "ゆにーく", word_en: "unique", note: None },
    GojuonSpec { glyph: 'ヨ', reading: "よ", romaji: "yo", word_jp: "ヨーグルト", word_reading: "よーぐると", word_en: "yogurt", note: None },
    GojuonSpec { glyph: 'ラ', reading: "ら", romaji: "ra", word_jp: "ラジオ", word_reading: "らじお", word_en: "radio", note: None },
    GojuonSpec { glyph: 'リ', reading: "り", romaji: "ri", word_jp: "リモコン", word_reading: "りもこん", word_en: "remote", note: None },
    GojuonSpec { glyph: 'ル', reading: "る", romaji: "ru", word_jp: "ルール", word_reading: "るーる", word_en: "rule", note: None },
    GojuonSpec { glyph: 'レ', reading: "れ", romaji: "re", word_jp: "レモン", word_reading: "れもん", word_en: "lemon", note: None },
    GojuonSpec { glyph: 'ロ', reading: "ろ", romaji: "ro", word_jp: "ロビー", word_reading: "ろびー", word_en: "lobby", note: None },
    GojuonSpec { glyph: 'ワ', reading: "わ", romaji: "wa", word_jp: "ワイン", word_reading: "わいん", word_en: "wine", note: Some("Compare with ク & ウ: ワ starts with a short vertical left bar.") },
    GojuonSpec { glyph: 'ヲ', reading: "を", romaji: "wo", word_jp: "ヲタ", word_reading: "をた", word_en: "rare katakana wo", note: None },
    GojuonSpec { glyph: 'ン', reading: "ん", romaji: "n", word_jp: "パン", word_reading: "ぱん", word_en: "bread", note: Some("Critical pair ン vs ソ: stroke 2 sweeps UP from bottom-left to top-right.") },
    GojuonSpec { glyph: 'ー', reading: "ー", romaji: "-", word_jp: "カード", word_reading: "かーど", word_en: "long vowel mark", note: Some("Extends the preceding katakana vowel sound by one mora.") },
];

const HIRAGANA_DRILLS: &[DrillSpec] = &[
    DrillSpec { literal: "がっこう", reading: "がっこう", meaning: "school (dakuten + sokuon)", category: "Dakuten & Sokuon", note: "が (dakuten) + っ (double consonant k)", example_jp: "まいにちがっこうへいきます。", example_en: "I go to school every day." },
    DrillSpec { literal: "ざっし", reading: "ざっし", meaning: "magazine (dakuten + sokuon)", category: "Dakuten & Sokuon", note: "ざ (dakuten) + っ (double s)", example_jp: "このざっしをよみました。", example_en: "I read this magazine." },
    DrillSpec { literal: "でんわ", reading: "でんわ", meaning: "telephone (dakuten + ん)", category: "Dakuten", note: "で is て with dakuten (゛).", example_jp: "でんわをかけます。", example_en: "I will make a phone call." },
    DrillSpec { literal: "ばしょ", reading: "ばしょ", meaning: "place (dakuten + yōon)", category: "Yōon", note: "し + small ょ = しょ (one syllable)", example_jp: "そのばしょをしっています。", example_en: "I know that place." },
    DrillSpec { literal: "ぱんや", reading: "ぱんや", meaning: "bakery (handakuten)", category: "Handakuten", note: "ぱ is は with handakuten (゜).", example_jp: "あさぱんやにいきます。", example_en: "I go to the bakery in the morning." },
    DrillSpec { literal: "えんぴつ", reading: "えんぴつ", meaning: "pencil (handakuten)", category: "Handakuten", note: "ぴ is ひ with handakuten (゜).", example_jp: "えんぴつでかきます。", example_en: "I write with a pencil." },
    DrillSpec { literal: "きゃく", reading: "きゃく", meaning: "guest (yōon きゃ)", category: "Yōon", note: "Small ゃ merges with き into one mora.", example_jp: "きゃくがきました。", example_en: "A guest arrived." },
    DrillSpec { literal: "しゅくだい", reading: "しゅくだい", meaning: "homework (yōon しゅ)", category: "Yōon", note: "しゅ = shu (1 mora), distinct from しゆ.", example_jp: "しゅくだいをおわりました。", example_en: "I finished my homework." },
    DrillSpec { literal: "りょこう", reading: "りょこう", meaning: "travel (yōon りょ)", category: "Yōon", note: "りょ + う stretches the o sound.", example_jp: "きょうとへりょこうします。", example_en: "I am traveling to Kyoto." },
    DrillSpec { literal: "ちょきん", reading: "ちょきん", meaning: "savings (yōon ちょ)", category: "Yōon", note: "ち + small ょ = cho.", example_jp: "まいげつちょきんします。", example_en: "I save money every month." },
    DrillSpec { literal: "ぎゅうにゅう", reading: "ぎゅうにゅう", meaning: "milk (voiced yōon)", category: "Yōon", note: "Two consecutive yōon + long vowel pairs.", example_jp: "ぎゅうにゅうをのみます。", example_en: "I drink milk." },
    DrillSpec { literal: "ぬめり", reading: "ぬめり", meaning: "ぬ vs め confusable", category: "Confusable Pair", note: "ぬ has a closing loop at the bottom-right; め does not.", example_jp: "ぬとめをみわけます。", example_en: "Distinguish ぬ from め." },
    DrillSpec { literal: "わかれね", reading: "わかれね", meaning: "わ / れ / ね confusable", category: "Confusable Pair", note: "わ curls in, れ kicks out, ね loops closed.", example_jp: "わ・れ・ねのちがいをかくにん。", example_en: "Check the difference between わ, れ, and ね." },
    DrillSpec { literal: "さちこ", reading: "さちこ", meaning: "さ vs ち confusable", category: "Confusable Pair", note: "さ curves downward-left; ち curves right.", example_jp: "さとうさんとちずをみます。", example_en: "Look at the map with Sato-san." },
    DrillSpec { literal: "はなほし", reading: "はなほし", meaning: "は vs ほ confusable", category: "Confusable Pair", note: "は has one cross-bar (protruding vertical); ほ has two bars flush at top.", example_jp: "はなとほしのことば。", example_en: "Words with は and ほ." },
    DrillSpec { literal: "るすろく", reading: "るすろく", meaning: "る vs ろ confusable", category: "Confusable Pair", note: "る closes in a small loop; ろ stays open.", example_jp: "るすとろくをよみます。", example_en: "Read るす and ろく." },
    DrillSpec { literal: "きっぷ", reading: "きっぷ", meaning: "ticket (sokuon + handakuten)", category: "Sokuon", note: "Small っ pauses before ぷ.", example_jp: "えきできっぷをかいます。", example_en: "I buy a ticket at the station." },
    DrillSpec { literal: "いしゃ", reading: "いしゃ", meaning: "doctor (yōon しゃ)", category: "Yōon", note: "Distinguish いしゃ (doctor) from いしや (stone shop).", example_jp: "いしゃにみてもらいます。", example_en: "I will have a doctor check it." },
    DrillSpec { literal: "じしょ", reading: "じしょ", meaning: "dictionary (dakuten + yōon)", category: "Yōon", note: "じ (voiced し) + small ょ = jo/sho pair.", example_jp: "じしょでしらべます。", example_en: "I look it up in a dictionary." },
    DrillSpec { literal: "じゃま", reading: "じゃま", meaning: "hindrance (yōon じゃ)", category: "Yōon", note: "じ + small ゃ = ja (one mora).", example_jp: "じゃまになってすみません。", example_en: "Sorry for getting in the way." },
    DrillSpec { literal: "じゅうしょ", reading: "じゅうしょ", meaning: "address (voiced yōon + long u)", category: "Yōon", note: "じゅ + う lengthens the u sound.", example_jp: "じゅうしょをかいてください。", example_en: "Please write your address." },
    DrillSpec { literal: "おかあさん", reading: "おかあさん", meaning: "mother (long a vowel)", category: "Long Vowel", note: "か + あ stretches the a sound across two morae.", example_jp: "おかあさんはやさしいです。", example_en: "My mother is kind." },
    DrillSpec { literal: "おにいさん", reading: "おにいさん", meaning: "older brother (long i vowel)", category: "Long Vowel", note: "に + い holds the i sound for two beats.", example_jp: "おにいさんはだいがくせいです。", example_en: "My older brother is a university student." },
    DrillSpec { literal: "くうき", reading: "くうき", meaning: "air (long u vowel)", category: "Long Vowel", note: "く + う doubles the u length.", example_jp: "やまのくうきがきれいです。", example_en: "The mountain air is clean." },
    DrillSpec { literal: "とけい", reading: "とけい", meaning: "clock / watch (long e via い)", category: "Long Vowel", note: "In hiragana, e-row + い is usually pronounced as a long ē.", example_jp: "とけいをみます。", example_en: "I check the clock." },
    DrillSpec { literal: "せんせい", reading: "せんせい", meaning: "teacher (ん + long e)", category: "Long Vowel", note: "せ + い reads as a sustained ē sound.", example_jp: "せんせいにききます。", example_en: "I will ask the teacher." },
    DrillSpec { literal: "だいがく", reading: "だいがく", meaning: "university (dakuten だ・が)", category: "Dakuten", note: "だ is た with dakuten; が is か with dakuten.", example_jp: "だいがくでまなびます。", example_en: "I study at university." },
    DrillSpec { literal: "ちぢむ", reading: "ちぢむ", meaning: "shrink (rare dakuten ぢ)", category: "Dakuten", note: "ぢ is ち with dakuten, pronounced 'ji' like じ.", example_jp: "シャツがすこしちぢみました。", example_en: "The shirt shrank a little." },
    DrillSpec { literal: "つづく", reading: "つづく", meaning: "continue (dakuten づ)", category: "Dakuten", note: "づ is つ with dakuten, used in compounds & sequential voicing.", example_jp: "あめがつづいています。", example_en: "The rain keeps continuing." },
    DrillSpec { literal: "べんきょう", reading: "べんきょう", meaning: "study (dakuten + yōon)", category: "Yōon", note: "べ (へ+゛) + ん + きょ + う.", example_jp: "まいにちべんきょうします。", example_en: "I study every day." },
    DrillSpec { literal: "びょういん", reading: "びょういん", meaning: "hospital (voiced yōon)", category: "Yōon", note: "Distinguish びょういん (hospital) from びよういん (salon).", example_jp: "びょういんへいきます。", example_en: "I am going to the hospital." },
    DrillSpec { literal: "ぴかぴか", reading: "ぴかぴか", meaning: "shiny (handakuten ぴ)", category: "Handakuten", note: "ぴ carries the small circle ゜ turning h into p.", example_jp: "くつがぴかぴかです。", example_en: "The shoes are shiny." },
    DrillSpec { literal: "あおいおと", reading: "あおいおと", meaning: "あ vs お confusable", category: "Confusable Pair", note: "あ starts with a cross and sweeps into a wide loop; お drops straight then adds a dot.", example_jp: "あおいそらとおおきなおと。", example_en: "Blue sky and a loud sound." },
    DrillSpec { literal: "きさき", reading: "きさき", meaning: "き vs さ confusable", category: "Confusable Pair", note: "き has two horizontal bars; さ has only one.", example_jp: "きとさのちがいをおぼえます。", example_en: "Memorize the difference between き and さ." },
    DrillSpec { literal: "にゃんこ", reading: "にゃんこ", meaning: "kitty (yōon にゃ)", category: "Yōon", note: "に + small ゃ = nya.", example_jp: "ちいさいにゃんこがねています。", example_en: "A small kitty is sleeping." },
    DrillSpec { literal: "ひゃくえん", reading: "ひゃくえん", meaning: "100 yen (yōon ひゃ)", category: "Yōon", note: "ひ + small ゃ = hya (distinct from ひやく).", example_jp: "ひゃくえんでかえます。", example_en: "You can buy it for 100 yen." },
];

const KATAKANA_DRILLS: &[DrillSpec] = &[
    DrillSpec { literal: "シーツ", reading: "しーつ", meaning: "sheets (シ vs ツ)", category: "Confusable Pair", note: "シ sweeps UP (horizontal ticks); ツ sweeps DOWN (vertical ticks).", example_jp: "あたらしいシーツをかいました。", example_en: "I bought new bedsheets." },
    DrillSpec { literal: "シャツ", reading: "しゃつ", meaning: "shirt (シ + yōon + ツ)", category: "Confusable Pair", note: "First is シ (up-stroke), last is ツ (down-stroke).", example_jp: "しろいシャツをきます。", example_en: "I wear a white shirt." },
    DrillSpec { literal: "ソン", reading: "そん", meaning: "loss (ソ vs ン)", category: "Confusable Pair", note: "ソ sweeps DOWN from top-right; ン sweeps UP from bottom-left.", example_jp: "ソとンをまちがえない。", example_en: "Do not mix up ソ and ン." },
    DrillSpec { literal: "パソコン", reading: "ぱそこん", meaning: "PC (パ + ソ + ン)", category: "Confusable Pair", note: "Contains both handakuten パ, ソ (down), and ン (up).", example_jp: "パソコンでべんきょうします。", example_en: "I study on a computer." },
    DrillSpec { literal: "コンビニ", reading: "こんびに", meaning: "convenience store (ン + dakuten)", category: "Dakuten", note: "ン ends the first syllable; ビ is ヒ with dakuten.", example_jp: "コンビニでパンをかいます。", example_en: "I buy bread at the convenience store." },
    DrillSpec { literal: "クラス", reading: "くらす", meaning: "class (ク vs ワ)", category: "Confusable Pair", note: "ク lacks the short left vertical stroke that ワ has.", example_jp: "にほんごのクラスです。", example_en: "It is a Japanese class." },
    DrillSpec { literal: "ワイン", reading: "わいん", meaning: "wine (ワ vs ウ / ク)", category: "Confusable Pair", note: "ワ has a short vertical left bar, no top tick.", example_jp: "あかいワインをのみます。", example_en: "I drink red wine." },
    DrillSpec { literal: "ウワサ", reading: "うわさ", meaning: "rumor (ウ vs ワ)", category: "Confusable Pair", note: "ウ has a short vertical tick on top; ワ is flat across the top.", example_jp: "ウとワのかたちをかくにん。", example_en: "Check the shapes of ウ and ワ." },
    DrillSpec { literal: "カップ", reading: "かっぷ", meaning: "cup (sokuon + handakuten)", category: "Sokuon", note: "Small ッ doubles the p sound into プ.", example_jp: "カップをひとつください。", example_en: "Please give me one cup." },
    DrillSpec { literal: "ベッド", reading: "べっど", meaning: "bed (dakuten + sokuon)", category: "Sokuon", note: "Small ッ pauses before ド.", example_jp: "へやにベッドがあります。", example_en: "There is a bed in the room." },
    DrillSpec { literal: "コーヒー", reading: "こーひー", meaning: "coffee (long vowel ー)", category: "Long Vowel", note: "Each ー lengthens the preceding vowel by one mora.", example_jp: "あさコーヒーをのみます。", example_en: "I drink coffee in the morning." },
    DrillSpec { literal: "ジュース", reading: "じゅーす", meaning: "juice (voiced yōon + ー)", category: "Yōon", note: "ジ + ュ + ー + ス.", example_jp: "つめたいジュースです。", example_en: "It is cold juice." },
    DrillSpec { literal: "ニュース", reading: "にゅーす", meaning: "news (yōon + ー)", category: "Yōon", note: "ニ + small ュ + ー + ス.", example_jp: "テレビでニュースをみます。", example_en: "I watch the news on TV." },
    DrillSpec { literal: "チョコレート", reading: "ちょこれーと", meaning: "chocolate (yōon + ー)", category: "Yōon", note: "チ + small ョ = cho.", example_jp: "チョコレートがすきです。", example_en: "I like chocolate." },
    DrillSpec { literal: "エレベーター", reading: "えれべーたー", meaning: "elevator (dakuten + ー)", category: "Long Vowel", note: "ベ and タ are each lengthened with ー.", example_jp: "エレベーターであがります。", example_en: "I go up by elevator." },
    DrillSpec { literal: "プログラミング", reading: "ぷろぐらみんぐ", meaning: "programming (handakuten + dakuten)", category: "Dakuten", note: "Read steadily mora by mora: ぷ・ろ・ぐ・ら・み・ん・ぐ.", example_jp: "プログラミングをまなびます。", example_en: "I learn programming." },
    DrillSpec { literal: "タクシー", reading: "たくしー", meaning: "taxi (ク + シ + ー)", category: "Confusable Pair", note: "Notice ク (no left bar) followed by シ (up-stroke).", example_jp: "えきまでタクシーでいきます。", example_en: "I take a taxi to the station." },
    DrillSpec { literal: "スポーツ", reading: "すぽーつ", meaning: "sports (ポ + ー + ツ)", category: "Confusable Pair", note: "Ends with ツ (down-stroke), not シ.", example_jp: "スポーツがすきですか。", example_en: "Do you like sports?" },
    DrillSpec { literal: "ファッション", reading: "ふぁっしょん", meaning: "fashion (extended ファ + ッ + ショ)", category: "Extended Kana", note: "フ + small ァ makes the 'fa' sound used in loanwords.", example_jp: "ファッションがすきです。", example_en: "I like fashion." },
    DrillSpec { literal: "オフィス", reading: "おふぃす", meaning: "office (extended フィ)", category: "Extended Kana", note: "フ + small ィ = fi.", example_jp: "オフィスではたらきます。", example_en: "I work in an office." },
    DrillSpec { literal: "カフェ", reading: "かふぇ", meaning: "cafe (extended フェ)", category: "Extended Kana", note: "フ + small ェ = fe.", example_jp: "カフェでべんきょうします。", example_en: "I study at a cafe." },
    DrillSpec { literal: "フォーク", reading: "ふぉーく", meaning: "fork (extended フォ + ー)", category: "Extended Kana", note: "フ + small ォ + ー = fō.", example_jp: "フォークでたべます。", example_en: "I eat with a fork." },
    DrillSpec { literal: "パーティー", reading: "ぱーてぃー", meaning: "party (パ + ー + ティ)", category: "Extended Kana", note: "テ + small ィ = ti (distinct from チ).", example_jp: "パーティーにいきます。", example_en: "I am going to a party." },
    DrillSpec { literal: "ディナー", reading: "でぃなー", meaning: "dinner (extended ディ)", category: "Extended Kana", note: "デ + small ィ = di (distinct from ジ).", example_jp: "ディナーをよやくしました。", example_en: "I reserved dinner." },
    DrillSpec { literal: "チェック", reading: "ちぇっく", meaning: "check (extended チェ + ッ)", category: "Extended Kana", note: "チ + small ェ = che.", example_jp: "メールをチェックします。", example_en: "I check my email." },
    DrillSpec { literal: "スケジュール", reading: "すけじゅーる", meaning: "schedule (ジュ + ー)", category: "Yōon", note: "ジ + small ュ + ー = jū.", example_jp: "スケジュールをかくにんします。", example_en: "I check the schedule." },
    DrillSpec { literal: "ウェイト", reading: "うぇいと", meaning: "weight (extended ウェ)", category: "Extended Kana", note: "ウ + small ェ = we.", example_jp: "ウェイトをはかります。", example_en: "I measure the weight." },
    DrillSpec { literal: "ウォーター", reading: "うぉーたー", meaning: "water (extended ウォ)", category: "Extended Kana", note: "ウ + small ォ = wo.", example_jp: "ミネラルウォーターをのみます。", example_en: "I drink mineral water." },
    DrillSpec { literal: "マムシ", reading: "まむし", meaning: "マ vs ム confusable", category: "Confusable Pair", note: "マ has a top horizontal bar with a short slanted tick; ム starts with a hooked angle.", example_jp: "マとムのかたちをみわけます。", example_en: "Distinguish マ from ム." },
    DrillSpec { literal: "ヌードル", reading: "ぬーどる", meaning: "noodle (ヌ vs メ)", category: "Confusable Pair", note: "ヌ has a flat top bar turning down right; メ is just two crossing diagonal strokes.", example_jp: "あついヌードルです。", example_en: "It is hot noodles." },
    DrillSpec { literal: "メニュー", reading: "めにゅー", meaning: "menu (メ vs ヌ + ニュ)", category: "Confusable Pair", note: "メ crosses cleanly with no top bar.", example_jp: "メニューをみせてください。", example_en: "Please show me the menu." },
    DrillSpec { literal: "コップ", reading: "こっぷ", meaning: "cup / glass (コ vs ユ / ヨ)", category: "Confusable Pair", note: "コ stays open on the left; ロ closes on all four sides.", example_jp: "コップにみずをいれます。", example_en: "I pour water into the glass." },
    DrillSpec { literal: "ヨーグルト", reading: "よーぐると", meaning: "yogurt (ヨ vs コ / ユ)", category: "Confusable Pair", note: "ヨ has three horizontal strokes closing on the right.", example_jp: "あさヨーグルトをたべます。", example_en: "I eat yogurt in the morning." },
    DrillSpec { literal: "ユニーク", reading: "ゆにーく", meaning: "unique (ユ vs コ)", category: "Confusable Pair", note: "ユ extends its bottom horizontal bar past the right vertical.", example_jp: "ユニークなアイデアです。", example_en: "It is a unique idea." },
    DrillSpec { literal: "ロビー", reading: "ろびー", meaning: "lobby (ロ vs コ)", category: "Confusable Pair", note: "ロ is a closed rectangle; コ leaves the left side open.", example_jp: "ホテルのロビーでまちます。", example_en: "I will wait in the hotel lobby." },
    DrillSpec { literal: "マンション", reading: "まんしょん", meaning: "apartment (ン + ショ + ン)", category: "Confusable Pair", note: "Both end morae are ン (sweeping UP), never ソ.", example_jp: "あたらしいマンションにすみます。", example_en: "I live in a new apartment." },
];

pub fn build_kana_items(
    kvg: &HashMap<char, KvgGlyph>,
    next_id: &mut u32,
) -> Result<Vec<StudyItem>, String> {
    let mut items = Vec::new();
    let mut order_hira = 0u16;

    // 1. Hiragana Gojuon (46) + standalone dakuten/handakuten marks are covered inside kana drills.
    for spec in HIRAGANA_GOJUON {
        let strokes = kvg
            .get(&spec.glyph)
            .map(|g| g.strokes.clone())
            .ok_or_else(|| format!("missing KanjiVG strokes for hiragana '{}'", spec.glyph))?;
        let id = ItemId::new(*next_id);
        *next_id += 1;
        let sentence = ContextualSentence {
            id: id.raw() * 10,
            jp_text: spec.word_jp.to_string(),
            en_text: spec.word_en.to_string(),
            target_reading: spec.word_reading.to_string(),
            target_meaning: spec.word_en.to_string(),
            tokens: vec![SentenceToken {
                surface: spec.word_jp.to_string(),
                reading: Some(spec.word_reading.to_string()),
                gloss: Some(spec.word_en.to_string()),
                is_target: true,
            }],
            is_compound_fallback: true,
        };
        items.push(StudyItem {
            id,
            literal: spec.glyph.to_string(),
            stage: CurriculumStage::N5Hiragana,
            kind: ItemKind::Hiragana,
            onyomi: Vec::new(),
            kunyomi: vec![spec.reading.to_string()],
            meanings: vec![format!("{} ({})", spec.romaji, spec.reading)],
            radical: None,
            radical_number: None,
            components: Vec::new(),
            stroke_count: strokes.len() as u8,
            frequency: None,
            grade: None,
            strokes,
            sentences: vec![sentence],
            confusable_notes: spec.note.map(str::to_string),
            formation: None,
            distractors: Vec::new(),
            order_index: order_hira,
        });
        order_hira += 1;
    }

    // Hiragana Dakuten, Handakuten, Yoon, Sokuon & Confusable-Pair Word Drills.
    for drill in HIRAGANA_DRILLS {
        let id = ItemId::new(*next_id);
        *next_id += 1;
        items.push(build_drill_item(id, CurriculumStage::N5Hiragana, drill, order_hira));
        order_hira += 1;
    }

    // 2. Katakana Gojuon (46) + long vowel mark `ー` (47) + standalone `゛` and `゜` marks (49).
    let mut order_kata = 0u16;
    for spec in KATAKANA_GOJUON {
        let (word_jp, word_reading, word_en) = (spec.word_jp, spec.word_reading, spec.word_en);
        let strokes = kvg
            .get(&spec.glyph)
            .map(|g| g.strokes.clone())
            .ok_or_else(|| format!("missing KanjiVG strokes for katakana '{}'", spec.glyph))?;
        let id = ItemId::new(*next_id);
        *next_id += 1;
        let sentence = ContextualSentence {
            id: id.raw() * 10,
            jp_text: word_jp.to_string(),
            en_text: word_en.to_string(),
            target_reading: word_reading.to_string(),
            target_meaning: word_en.to_string(),
            tokens: vec![SentenceToken {
                surface: word_jp.to_string(),
                reading: Some(word_reading.to_string()),
                gloss: Some(word_en.to_string()),
                is_target: true,
            }],
            is_compound_fallback: true,
        };
        items.push(StudyItem {
            id,
            literal: spec.glyph.to_string(),
            stage: CurriculumStage::N5Katakana,
            kind: ItemKind::Katakana,
            onyomi: Vec::new(),
            kunyomi: vec![spec.reading.to_string()],
            meanings: vec![format!("{} ({})", spec.romaji, spec.glyph)],
            radical: None,
            radical_number: None,
            components: Vec::new(),
            stroke_count: strokes.len() as u8,
            frequency: None,
            grade: None,
            strokes,
            sentences: vec![sentence],
            confusable_notes: spec.note.map(str::to_string),
            formation: None,
            distractors: Vec::new(),
            order_index: order_kata,
        });
        order_kata += 1;
    }

    // Standalone dakuten `゛` and handakuten `゜` writing marks inside Katakana stage.
    for (glyph, reading, label, note, strokes) in [
        (
            '゛',
            "゛",
            "dakuten voicing mark",
            "Two short top-right diagonal dashes turning k→g, s→z, t→d, h→b.",
            dakuten_mark_strokes(),
        ),
        (
            '゜',
            "゜",
            "handakuten semi-voicing mark",
            "One small top-right circle turning h→p.",
            handakuten_mark_strokes(),
        ),
    ] {
        let id = ItemId::new(*next_id);
        *next_id += 1;
        items.push(build_mark_item(
            id,
            glyph,
            reading,
            label,
            note,
            strokes,
            order_kata,
        ));
        order_kata += 1;
    }

    // Katakana Dakuten, Handakuten, Yoon, Sokuon, Long Vowel & Confusable-Pair Drills.
    for drill in KATAKANA_DRILLS {
        let id = ItemId::new(*next_id);
        *next_id += 1;
        items.push(build_drill_item(id, CurriculumStage::N5Katakana, drill, order_kata));
        order_kata += 1;
    }

    Ok(items)
}

fn build_mark_item(
    id: ItemId,
    glyph: char,
    reading: &str,
    label: &str,
    note: &str,
    strokes: Vec<StrokeData>,
    order_index: u16,
) -> StudyItem {
    let example = if glyph == '゛' {
        ("ガ・ザ・ダ・バ", "がざだば", "voiced rows (ga / za / da / ba)")
    } else {
        ("パ・ピ・プ・ペ・ポ", "ぱぴぷぺぽ", "p-row (pa / pi / pu / pe / po)")
    };
    StudyItem {
        id,
        literal: glyph.to_string(),
        stage: CurriculumStage::N5Katakana,
        kind: ItemKind::Katakana,
        onyomi: Vec::new(),
        kunyomi: vec![reading.to_string()],
        meanings: vec![label.to_string()],
        radical: None,
        radical_number: None,
        components: Vec::new(),
        stroke_count: strokes.len() as u8,
        frequency: None,
        grade: None,
        strokes,
        sentences: vec![ContextualSentence {
            id: id.raw() * 10,
            jp_text: example.0.to_string(),
            en_text: example.2.to_string(),
            target_reading: example.1.to_string(),
            target_meaning: example.2.to_string(),
            tokens: vec![SentenceToken {
                surface: example.0.to_string(),
                reading: Some(example.1.to_string()),
                gloss: Some(example.2.to_string()),
                is_target: true,
            }],
            is_compound_fallback: true,
        }],
        confusable_notes: Some(note.to_string()),
        formation: None,
        distractors: Vec::new(),
        order_index,
    }
}

fn build_drill_item(
    id: ItemId,
    stage: CurriculumStage,
    drill: &DrillSpec,
    order_index: u16,
) -> StudyItem {
    let mut tokens = Vec::new();
    if let Some(pos) = drill.example_jp.find(drill.literal) {
        let before = &drill.example_jp[..pos];
        let after = &drill.example_jp[pos + drill.literal.len()..];
        if !before.is_empty() {
            tokens.push(SentenceToken {
                surface: before.to_string(),
                reading: None,
                gloss: None,
                is_target: false,
            });
        }
        tokens.push(SentenceToken {
            surface: drill.literal.to_string(),
            reading: Some(drill.reading.to_string()),
            gloss: Some(drill.meaning.to_string()),
            is_target: true,
        });
        if !after.is_empty() {
            tokens.push(SentenceToken {
                surface: after.to_string(),
                reading: None,
                gloss: None,
                is_target: false,
            });
        }
    } else {
        tokens.push(SentenceToken {
            surface: drill.literal.to_string(),
            reading: Some(drill.reading.to_string()),
            gloss: Some(drill.meaning.to_string()),
            is_target: true,
        });
    }

    StudyItem {
        id,
        literal: drill.literal.to_string(),
        stage,
        kind: ItemKind::KanaDrill,
        onyomi: Vec::new(),
        kunyomi: vec![drill.reading.to_string()],
        meanings: vec![drill.meaning.to_string()],
        radical: None,
        radical_number: None,
        components: vec![drill.category.to_string()],
        stroke_count: 0,
        frequency: None,
        grade: None,
        strokes: Vec::new(),
        sentences: vec![ContextualSentence {
            id: id.raw() * 10,
            jp_text: drill.example_jp.to_string(),
            en_text: drill.example_en.to_string(),
            target_reading: drill.reading.to_string(),
            target_meaning: drill.meaning.to_string(),
            tokens,
            is_compound_fallback: false,
        }],
        confusable_notes: Some(drill.note.to_string()),
        formation: None,
        distractors: Vec::new(),
        order_index,
    }
}
