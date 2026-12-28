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
    word2_jp: &'static str,
    word2_reading: &'static str,
    word2_en: &'static str,
    sent_jp: &'static str,
    sent_en: &'static str,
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
    GojuonSpec { glyph: 'あ', reading: "あ", romaji: "a", word_jp: "あさ", word_reading: "あさ", word_en: "morning", word2_jp: "あめ", word2_reading: "あめ", word2_en: "rain", sent_jp: "あさにあめがふりました。", sent_en: "It rained in the morning.", note: Some("3 strokes. Keep the final loop open and balanced.") },
    GojuonSpec { glyph: 'い', reading: "い", romaji: "i", word_jp: "いぬ", word_reading: "いぬ", word_en: "dog", word2_jp: "いえ", word2_reading: "いえ", word2_en: "house", sent_jp: "いえのまえにいぬがいます。", sent_en: "There is a dog in front of the house.", note: None },
    GojuonSpec { glyph: 'う', reading: "う", romaji: "u", word_jp: "うみ", word_reading: "うみ", word_en: "sea", word2_jp: "うた", word2_reading: "うた", word2_en: "song", sent_jp: "なつにうみへいきます。", sent_en: "I go to the sea in summer.", note: None },
    GojuonSpec { glyph: 'え', reading: "え", romaji: "e", word_jp: "えき", word_reading: "えき", word_en: "station", word2_jp: "えんぴつ", word2_reading: "えんぴつ", word2_en: "pencil", sent_jp: "えきでともだちにあいます。", sent_en: "I meet a friend at the station.", note: None },
    GojuonSpec { glyph: 'お', reading: "お", romaji: "o", word_jp: "おと", word_reading: "おと", word_en: "sound", word2_jp: "おちゃ", word2_reading: "おちゃ", word2_en: "tea", sent_jp: "あたたかいおちゃをのみます。", sent_en: "I drink warm tea.", note: Some("Do not confuse with あ: stroke 2 drops straight then loops.") },
    GojuonSpec { glyph: 'か', reading: "か", romaji: "ka", word_jp: "かわ", word_reading: "かわ", word_en: "river", word2_jp: "かさ", word2_reading: "かさ", word2_en: "umbrella", sent_jp: "かわのそばをあるきます。", sent_en: "I walk beside the river.", note: None },
    GojuonSpec { glyph: 'き', reading: "き", romaji: "ki", word_jp: "きく", word_reading: "きく", word_en: "to listen", word2_jp: "きた", word2_reading: "きた", word2_en: "north", sent_jp: "おんがくをきくのがすきです。", sent_en: "I like listening to music.", note: Some("Handwritten form breaks strokes 3 and 4 (not connected like print).") },
    GojuonSpec { glyph: 'く', reading: "く", romaji: "ku", word_jp: "くち", word_reading: "くち", word_en: "mouth", word2_jp: "くつ", word2_reading: "くつ", word2_en: "shoes", sent_jp: "あたらしいくつをはきます。", sent_en: "I put on new shoes.", note: None },
    GojuonSpec { glyph: 'け', reading: "け", romaji: "ke", word_jp: "けさ", word_reading: "けさ", word_en: "this morning", word2_jp: "いけ", word2_reading: "いけ", word2_en: "pond", sent_jp: "けさパンをたべました。", sent_en: "I ate bread this morning.", note: None },
    GojuonSpec { glyph: 'こ', reading: "こ", romaji: "ko", word_jp: "こえ", word_reading: "こえ", word_en: "voice", word2_jp: "こども", word2_reading: "こども", word2_en: "child", sent_jp: "こどものこえがきこえます。", sent_en: "I can hear a child's voice.", note: None },
    GojuonSpec { glyph: 'さ', reading: "さ", romaji: "sa", word_jp: "さくら", word_reading: "さくら", word_en: "cherry blossom", word2_jp: "さかな", word2_reading: "さかな", word2_en: "fish", sent_jp: "はるにさくらがさきます。", sent_en: "Cherry blossoms bloom in spring.", note: Some("Compare with ち: さ slopes downward-left, ち sweeps right.") },
    GojuonSpec { glyph: 'し', reading: "し", romaji: "shi", word_jp: "しろ", word_reading: "しろ", word_en: "white", word2_jp: "しお", word2_reading: "しお", word2_en: "salt", sent_jp: "スープにしおをすこしいれます。", sent_en: "I add a little salt to the soup.", note: None },
    GojuonSpec { glyph: 'す', reading: "す", romaji: "su", word_jp: "すし", word_reading: "すし", word_en: "sushi", word2_jp: "すいか", word2_reading: "すいか", word2_en: "watermelon", sent_jp: "きのうすしをたべました。", sent_en: "I ate sushi yesterday.", note: None },
    GojuonSpec { glyph: 'せ', reading: "せ", romaji: "se", word_jp: "せかい", word_reading: "せかい", word_en: "world", word2_jp: "せんせい", word2_reading: "せんせい", word2_en: "teacher", sent_jp: "せんせいにしつもんします。", sent_en: "I ask the teacher a question.", note: None },
    GojuonSpec { glyph: 'そ', reading: "そ", romaji: "so", word_jp: "そら", word_reading: "そら", word_en: "sky", word2_jp: "そと", word2_reading: "そと", word2_en: "outside", sent_jp: "きょうのそらはきれいです。", sent_en: "Today's sky is pretty.", note: Some("Single continuous stroke in KanjiVG textbook style.") },
    GojuonSpec { glyph: 'た', reading: "た", romaji: "ta", word_jp: "たべる", word_reading: "たべる", word_en: "to eat", word2_jp: "たまご", word2_reading: "たまご", word2_en: "egg", sent_jp: "あさごはんにたまごをたべる。", sent_en: "I eat an egg for breakfast.", note: None },
    GojuonSpec { glyph: 'ち', reading: "ち", romaji: "chi", word_jp: "ちず", word_reading: "ちず", word_en: "map", word2_jp: "ちかてつ", word2_reading: "ちかてつ", word2_en: "subway", sent_jp: "ちずをみてみちをさがします。", sent_en: "I look at the map to find the road.", note: Some("Compare with さ: ち mirrors horizontally.") },
    GojuonSpec { glyph: 'つ', reading: "つ", romaji: "tsu", word_jp: "つき", word_reading: "つき", word_en: "moon", word2_jp: "つくえ", word2_reading: "つくえ", word2_en: "desk", sent_jp: "よるにつきがよくみえます。", sent_en: "The moon is clearly visible at night.", note: None },
    GojuonSpec { glyph: 'て', reading: "て", romaji: "te", word_jp: "てがみ", word_reading: "てがみ", word_en: "letter", word2_jp: "てんき", word2_reading: "てんき", word2_en: "weather", sent_jp: "かぞくにてがみをかきます。", sent_en: "I write a letter to my family.", note: None },
    GojuonSpec { glyph: 'と', reading: "と", romaji: "to", word_jp: "とり", word_reading: "とり", word_en: "bird", word2_jp: "ともだち", word2_reading: "ともだち", word2_en: "friend", sent_jp: "きのうえにとりがいます。", sent_en: "There is a bird on top of the tree.", note: None },
    GojuonSpec { glyph: 'な', reading: "な", romaji: "na", word_jp: "なつ", word_reading: "なつ", word_en: "summer", word2_jp: "なまえ", word2_reading: "なまえ", word2_en: "name", sent_jp: "ここになまえをかいてください。", sent_en: "Please write your name here.", note: None },
    GojuonSpec { glyph: 'に', reading: "に", romaji: "ni", word_jp: "にわ", word_reading: "にわ", word_en: "garden", word2_jp: "にく", word2_reading: "にく", word2_en: "meat", sent_jp: "にわにきれいなはながあります。", sent_en: "There are pretty flowers in the garden.", note: None },
    GojuonSpec { glyph: 'ぬ', reading: "ぬ", romaji: "nu", word_jp: "ぬの", word_reading: "ぬの", word_en: "cloth", word2_jp: "いぬ", word2_reading: "いぬ", word2_en: "dog", sent_jp: "やわらかいぬのをかいます。", sent_en: "I buy soft cloth.", note: Some("Compare with め: ぬ ends with a small right-side loop.") },
    GojuonSpec { glyph: 'ね', reading: "ね", romaji: "ne", word_jp: "ねこ", word_reading: "ねこ", word_en: "cat", word2_jp: "ねる", word2_reading: "ねる", word2_en: "to sleep", sent_jp: "ねこがベッドでねています。", sent_en: "The cat is sleeping on the bed.", note: Some("Compare with れ & わ: ね ends with a closed loop.") },
    GojuonSpec { glyph: 'の', reading: "の", romaji: "no", word_jp: "のむ", word_reading: "のむ", word_en: "to drink", word2_jp: "もの", word2_reading: "もの", word2_en: "thing", sent_jp: "みずをたくさんのむのがたいせつです。", sent_en: "Drinking plenty of water is important.", note: None },
    GojuonSpec { glyph: 'は', reading: "は", romaji: "ha", word_jp: "はな", word_reading: "はな", word_en: "flower", word2_jp: "はし", word2_reading: "はし", word2_en: "chopsticks / bridge", sent_jp: "こうえんにあかいはながさいています。", sent_en: "Red flowers are blooming in the park.", note: Some("Compare with ほ: は has one horizontal cross-bar.") },
    GojuonSpec { glyph: 'ひ', reading: "ひ", romaji: "hi", word_jp: "ひと", word_reading: "ひと", word_en: "person", word2_jp: "ひる", word2_reading: "ひる", word2_en: "noon / daytime", sent_jp: "あのひとはとてもしんせつです。", sent_en: "That person is very kind.", note: None },
    GojuonSpec { glyph: 'ふ', reading: "ふ", romaji: "fu", word_jp: "ふゆ", word_reading: "ふゆ", word_en: "winter", word2_jp: "ふね", word2_reading: "ふね", word2_en: "ship / boat", sent_jp: "ふゆはさむくてゆきがふります。", sent_en: "Winter is cold and it snows.", note: None },
    GojuonSpec { glyph: 'へ', reading: "へ", romaji: "he", word_jp: "へや", word_reading: "へや", word_en: "room", word2_jp: "へた", word2_reading: "へた", word2_en: "unskilled", sent_jp: "このへやはあかるくてひろいです。", sent_en: "This room is bright and spacious.", note: None },
    GojuonSpec { glyph: 'ほ', reading: "ほ", romaji: "ho", word_jp: "ほし", word_reading: "ほし", word_en: "star", word2_jp: "ほん", word2_reading: "ほん", word2_en: "book", sent_jp: "よぞらにほしがたくさんみえます。", sent_en: "Many stars are visible in the night sky.", note: Some("Compare with は: ほ has two horizontal bars and does not poke above the top.") },
    GojuonSpec { glyph: 'ま', reading: "ま", romaji: "ma", word_jp: "まち", word_reading: "まち", word_en: "town", word2_jp: "まど", word2_reading: "まど", word2_en: "window", sent_jp: "へやのまどをあけます。", sent_en: "I open the window of the room.", note: None },
    GojuonSpec { glyph: 'み', reading: "み", romaji: "mi", word_jp: "みず", word_reading: "みず", word_en: "water", word2_jp: "みち", word2_reading: "みち", word2_en: "road", sent_jp: "つめたいみずをいっぱいのみます。", sent_en: "I drink a glass of cold water.", note: None },
    GojuonSpec { glyph: 'む', reading: "む", romaji: "mu", word_jp: "むし", word_reading: "むし", word_en: "insect", word2_jp: "むら", word2_reading: "むら", word2_en: "village", sent_jp: "くさのなかにちいさいむしがいます。", sent_en: "There is a small insect in the grass.", note: None },
    GojuonSpec { glyph: 'め', reading: "め", romaji: "me", word_jp: "めがね", word_reading: "めがね", word_en: "glasses", word2_jp: "あめ", word2_reading: "あめ", word2_en: "candy / rain", sent_jp: "よむときにめがねをかけます。", sent_en: "I put on glasses when reading.", note: Some("Compare with ぬ: め has no ending loop.") },
    GojuonSpec { glyph: 'も', reading: "も", romaji: "mo", word_jp: "もり", word_reading: "もり", word_en: "forest", word2_jp: "もも", word2_reading: "もも", word2_en: "peach", sent_jp: "しずかなもりをさんぽします。", sent_en: "I take a walk in the quiet forest.", note: Some("Draw the vertical curve first, then the two horizontal bars.") },
    GojuonSpec { glyph: 'や', reading: "や", romaji: "ya", word_jp: "やま", word_reading: "やま", word_en: "mountain", word2_jp: "やさい", word2_reading: "やさい", word2_en: "vegetables", sent_jp: "しゅうまつにやまへのぼります。", sent_en: "I climb a mountain on the weekend.", note: None },
    GojuonSpec { glyph: 'ゆ', reading: "ゆ", romaji: "yu", word_jp: "ゆき", word_reading: "ゆき", word_en: "snow", word2_jp: "ゆめ", word2_reading: "ゆめ", word2_en: "dream", sent_jp: "そとはしろいゆきがつもっています。", sent_en: "White snow has piled up outside.", note: None },
    GojuonSpec { glyph: 'よ', reading: "よ", romaji: "yo", word_jp: "よる", word_reading: "よる", word_en: "night", word2_jp: "よむ", word2_reading: "よむ", word2_en: "to read", sent_jp: "よるにほんをすこしよみます。", sent_en: "I read a book a little at night.", note: None },
    GojuonSpec { glyph: 'ら', reading: "ら", romaji: "ra", word_jp: "らく", word_reading: "らく", word_en: "easy", word2_jp: "そら", word2_reading: "そら", word2_en: "sky", sent_jp: "このしごとはとてもらくです。", sent_en: "This job is very easy.", note: None },
    GojuonSpec { glyph: 'り', reading: "り", romaji: "ri", word_jp: "りんご", word_reading: "りんご", word_en: "apple", word2_jp: "りょうり", word2_reading: "りょうり", word2_en: "cooking", sent_jp: "あかいりんごをひとつください。", sent_en: "Please give me one red apple.", note: None },
    GojuonSpec { glyph: 'る', reading: "る", romaji: "ru", word_jp: "るす", word_reading: "るす", word_en: "absence", word2_jp: "くるま", word2_reading: "くるま", word2_en: "car", sent_jp: "あしたはるすにしています。", sent_en: "I will be away from home tomorrow.", note: Some("Compare with ろ: る ends with a small closed loop.") },
    GojuonSpec { glyph: 'れ', reading: "れ", romaji: "re", word_jp: "れきし", word_reading: "れきし", word_en: "history", word2_jp: "れいぞうこ", word2_reading: "れいぞうこ", word2_en: "refrigerator", sent_jp: "にほんのれきしをべんきょうします。", sent_en: "I study Japanese history.", note: Some("Compare with ね & わ: れ kicks outward at the bottom right.") },
    GojuonSpec { glyph: 'ろ', reading: "ろ", romaji: "ro", word_jp: "ろく", word_reading: "ろく", word_en: "six", word2_jp: "いろ", word2_reading: "いろ", word2_en: "color", sent_jp: "ろくじにあさごはんをたべます。", sent_en: "I eat breakfast at six o'clock.", note: Some("Compare with る: ろ leaves the bottom open.") },
    GojuonSpec { glyph: 'わ', reading: "わ", romaji: "wa", word_jp: "わたし", word_reading: "わたし", word_en: "I / me", word2_jp: "わすれる", word2_reading: "わすれる", word2_en: "to forget", sent_jp: "わたしはにほんごをまなびます。", sent_en: "I learn Japanese.", note: Some("Compare with ね & れ: わ curves cleanly inward with no loop or kick.") },
    GojuonSpec { glyph: 'を', reading: "を", romaji: "wo", word_jp: "みずをのむ", word_reading: "みずをのむ", word_en: "drink water (object particle)", word2_jp: "ほんをよむ", word2_reading: "ほんをよむ", word2_en: "read a book", sent_jp: "としょかんでほんをよむのがすきです。", sent_en: "I like reading books at the library.", note: None },
    GojuonSpec { glyph: 'ん', reading: "ん", romaji: "n", word_jp: "ほん", word_reading: "ほん", word_en: "book", word2_jp: "みかん", word2_reading: "みかん", word2_en: "mandarin orange", sent_jp: "まいにちにほんごのほんをよみます。", sent_en: "I read a Japanese book every day.", note: None },
];

const KATAKANA_GOJUON: &[GojuonSpec] = &[
    GojuonSpec { glyph: 'ア', reading: "あ", romaji: "a", word_jp: "アイス", word_reading: "あいす", word_en: "ice cream", word2_jp: "アプリ", word2_reading: "あぷり", word2_en: "app", sent_jp: "なつにアイスをたべます。", sent_en: "I eat ice cream in summer.", note: None },
    GojuonSpec { glyph: 'イ', reading: "い", romaji: "i", word_jp: "インク", word_reading: "いんく", word_en: "ink", word2_jp: "イベント", word2_reading: "いべんと", word2_en: "event", sent_jp: "ペンのインクがなくなりました。", sent_en: "The pen ran out of ink.", note: None },
    GojuonSpec { glyph: 'ウ', reading: "う", romaji: "u", word_jp: "ウール", word_reading: "うーる", word_en: "wool", word2_jp: "ウサギ", word2_reading: "うさぎ", word2_en: "rabbit", sent_jp: "このセーターはウールです。", sent_en: "This sweater is wool.", note: Some("Compare with ワ & ク: ウ has a short top vertical tick.") },
    GojuonSpec { glyph: 'エ', reading: "え", romaji: "e", word_jp: "エアコン", word_reading: "えあこん", word_en: "air conditioner", word2_jp: "エプロン", word2_reading: "えぷろん", word2_en: "apron", sent_jp: "あついのでエアコンをつけます。", sent_en: "I turn on the air conditioner because it is hot.", note: None },
    GojuonSpec { glyph: 'オ', reading: "お", romaji: "o", word_jp: "オレンジ", word_reading: "おれんじ", word_en: "orange", word2_jp: "オイル", word2_reading: "おいる", word2_en: "oil", sent_jp: "あまいオレンジをたべました。", sent_en: "I ate a sweet orange.", note: None },
    GojuonSpec { glyph: 'カ', reading: "か", romaji: "ka", word_jp: "カメラ", word_reading: "かめら", word_en: "camera", word2_jp: "カップ", word2_reading: "かっぷ", word2_en: "cup", sent_jp: "カメラでしゃしんをとります。", sent_en: "I take a photo with a camera.", note: None },
    GojuonSpec { glyph: 'キ', reading: "き", romaji: "ki", word_jp: "ギター", word_reading: "ぎたー", word_en: "guitar", word2_jp: "キッチン", word2_reading: "きっちん", word2_en: "kitchen", sent_jp: "キッチンでりょうりをつくります。", sent_en: "I cook food in the kitchen.", note: None },
    GojuonSpec { glyph: 'ク', reading: "く", romaji: "ku", word_jp: "クラス", word_reading: "くらす", word_en: "class", word2_jp: "クイズ", word2_reading: "くいず", word2_en: "quiz", sent_jp: "あしたのクラスはくじからです。", sent_en: "Tomorrow's class starts at nine.", note: Some("Compare with ワ: ク has no left vertical stroke.") },
    GojuonSpec { glyph: 'ケ', reading: "け", romaji: "ke", word_jp: "ケーキ", word_reading: "けーき", word_en: "cake", word2_jp: "ケース", word2_reading: "けーす", word2_en: "case", sent_jp: "たんじょうびにケーキをかいます。", sent_en: "I buy a cake for a birthday.", note: None },
    GojuonSpec { glyph: 'コ', reading: "こ", romaji: "ko", word_jp: "コーヒー", word_reading: "こーひー", word_en: "coffee", word2_jp: "コート", word2_reading: "こーと", word2_en: "coat", sent_jp: "あさあついコーヒーをのみます。", sent_en: "I drink hot coffee in the morning.", note: None },
    GojuonSpec { glyph: 'サ', reading: "さ", romaji: "sa", word_jp: "サラダ", word_reading: "さらだ", word_en: "salad", word2_jp: "サイズ", word2_reading: "さいず", word2_en: "size", sent_jp: "やさいのサラダをたべます。", sent_en: "I eat a vegetable salad.", note: None },
    GojuonSpec { glyph: 'シ', reading: "し", romaji: "shi", word_jp: "シャツ", word_reading: "しゃつ", word_en: "shirt", word2_jp: "シンプル", word2_reading: "しんぷる", word2_en: "simple", sent_jp: "しろいシャツをあらいました。", sent_en: "I washed the white shirt.", note: Some("Critical pair シ vs ツ: シ dashes are stacked horizontally and stroke 3 sweeps UP from bottom-left.") },
    GojuonSpec { glyph: 'ス', reading: "す", romaji: "su", word_jp: "スポーツ", word_reading: "すぽーつ", word_en: "sports", word2_jp: "スプーン", word2_reading: "すぷーん", word2_en: "spoon", sent_jp: "スプーンでスープをのみます。", sent_en: "I drink soup with a spoon.", note: None },
    GojuonSpec { glyph: 'セ', reading: "せ", romaji: "se", word_jp: "セーター", word_reading: "せーたー", word_en: "sweater", word2_jp: "セット", word2_reading: "せっと", word2_en: "set", sent_jp: "ふゆはあたたかいセーターをきます。", sent_en: "I wear a warm sweater in winter.", note: None },
    GojuonSpec { glyph: 'ソ', reading: "そ", romaji: "so", word_jp: "ソファ", word_reading: "そふぁ", word_en: "sofa", word2_jp: "ソース", word2_reading: "そーす", word2_en: "sauce", sent_jp: "ソファにすわってやすみます。", sent_en: "I sit on the sofa and rest.", note: Some("Critical pair ソ vs ン: ソ starts at the top and sweeps steeply DOWN from top-right.") },
    GojuonSpec { glyph: 'タ', reading: "た", romaji: "ta", word_jp: "タオル", word_reading: "たおる", word_en: "towel", word2_jp: "タイプ", word2_reading: "たいぷ", word2_en: "type", sent_jp: "あたらしいタオルをつかいます。", sent_en: "I use a new towel.", note: None },
    GojuonSpec { glyph: 'チ', reading: "ち", romaji: "chi", word_jp: "チーズ", word_reading: "ちーず", word_en: "cheese", word2_jp: "チーム", word2_reading: "ちーむ", word2_en: "team", sent_jp: "パンにチーズをのせます。", sent_en: "I put cheese on the bread.", note: None },
    GojuonSpec { glyph: 'ツ', reading: "つ", romaji: "tsu", word_jp: "ツアー", word_reading: "つあー", word_en: "tour", word2_jp: "ツナ", word2_reading: "つな", word2_en: "tuna", sent_jp: "きょうとのツアーにさんかします。", sent_en: "I join a tour of Kyoto.", note: Some("Critical pair ツ vs シ: ツ dashes sit side-by-side and stroke 3 sweeps DOWN from top-right.") },
    GojuonSpec { glyph: 'テ', reading: "て", romaji: "te", word_jp: "テレビ", word_reading: "てれび", word_en: "television", word2_jp: "テスト", word2_reading: "てすと", word2_en: "test", sent_jp: "よるにテレビをすこしみます。", sent_en: "I watch TV a little at night.", note: None },
    GojuonSpec { glyph: 'ト', reading: "と", romaji: "to", word_jp: "トマト", word_reading: "とまと", word_en: "tomato", word2_jp: "トイレ", word2_reading: "といれ", word2_en: "restroom", sent_jp: "あかいトマトをかいました。", sent_en: "I bought red tomatoes.", note: None },
    GojuonSpec { glyph: 'ナ', reading: "な", romaji: "na", word_jp: "ナイフ", word_reading: "ないふ", word_en: "knife", word2_jp: "ナス", word2_reading: "なす", word2_en: "eggplant", sent_jp: "ナイフでパンをきります。", sent_en: "I cut the bread with a knife.", note: None },
    GojuonSpec { glyph: 'ニ', reading: "に", romaji: "ni", word_jp: "ニュース", word_reading: "にゅーす", word_en: "news", word2_jp: "ニット", word2_reading: "にっと", word2_en: "knitwear", sent_jp: "あさニュースをよみます。", sent_en: "I read the news in the morning.", note: None },
    GojuonSpec { glyph: 'ヌ', reading: "ぬ", romaji: "nu", word_jp: "ヌードル", word_reading: "ぬーどる", word_en: "noodle", word2_jp: "カヌレ", word2_reading: "かぬれ", word2_en: "canele", sent_jp: "ひるごはんにヌードルをたべます。", sent_en: "I eat noodles for lunch.", note: None },
    GojuonSpec { glyph: 'ネ', reading: "ね", romaji: "ne", word_jp: "ネクタイ", word_reading: "ねくたい", word_en: "necktie", word2_jp: "ネット", word2_reading: "ねっと", word2_en: "internet / net", sent_jp: "あおいネクタイをえらびます。", sent_en: "I choose a blue necktie.", note: None },
    GojuonSpec { glyph: 'ノ', reading: "の", romaji: "no", word_jp: "ノート", word_reading: "のーと", word_en: "notebook", word2_jp: "ノック", word2_reading: "のっく", word2_en: "knock", sent_jp: "ノートにことばをかきます。", sent_en: "I write words in my notebook.", note: None },
    GojuonSpec { glyph: 'ハ', reading: "は", romaji: "ha", word_jp: "ハム", word_reading: "はむ", word_en: "ham", word2_jp: "ハンカチ", word2_reading: "はんかち", word2_en: "handkerchief", sent_jp: "ポケットにハンカチをいれます。", sent_en: "I put a handkerchief in my pocket.", note: None },
    GojuonSpec { glyph: 'ヒ', reading: "ひ", romaji: "hi", word_jp: "ヒント", word_reading: "ひんと", word_en: "hint", word2_jp: "ヒーター", word2_reading: "ひーたー", word2_en: "heater", sent_jp: "せんせいにヒントをもらいました。", sent_en: "I got a hint from the teacher.", note: None },
    GojuonSpec { glyph: 'フ', reading: "ふ", romaji: "fu", word_jp: "フォーク", word_reading: "ふぉーく", word_en: "fork", word2_jp: "フライパン", word2_reading: "ふらいぱん", word2_en: "frying pan", sent_jp: "フォークでパスタをたべます。", sent_en: "I eat pasta with a fork.", note: None },
    GojuonSpec { glyph: 'ヘ', reading: "へ", romaji: "he", word_jp: "ヘルメット", word_reading: "へるめっと", word_en: "helmet", word2_jp: "ヘリコプター", word2_reading: "へりこぷたー", word2_en: "helicopter", sent_jp: "じてんしゃではヘルメットをかぶります。", sent_en: "I wear a helmet when riding a bicycle.", note: None },
    GojuonSpec { glyph: 'ホ', reading: "ほ", romaji: "ho", word_jp: "ホテル", word_reading: "ほてる", word_en: "hotel", word2_jp: "ホーム", word2_reading: "ほーむ", word2_en: "station platform / home", sent_jp: "えきのちかくのホテルにとまります。", sent_en: "I stay at a hotel near the station.", note: None },
    GojuonSpec { glyph: 'マ', reading: "ま", romaji: "ma", word_jp: "マップ", word_reading: "まっぷ", word_en: "map", word2_jp: "マイク", word2_reading: "まいく", word2_en: "microphone", sent_jp: "マップをみながらあるきます。", sent_en: "I walk while checking the map.", note: None },
    GojuonSpec { glyph: 'ミ', reading: "み", romaji: "mi", word_jp: "ミルク", word_reading: "みるく", word_en: "milk", word2_jp: "ミス", word2_reading: "みす", word2_en: "mistake", sent_jp: "コーヒーにミルクをいれます。", sent_en: "I put milk into my coffee.", note: None },
    GojuonSpec { glyph: 'ム', reading: "む", romaji: "mu", word_jp: "チーム", word_reading: "ちーむ", word_en: "team", word2_jp: "ムード", word2_reading: "むーど", word2_en: "mood", sent_jp: "みんなのチームでがんばります。", sent_en: "We do our best as a team.", note: None },
    GojuonSpec { glyph: 'メ', reading: "め", romaji: "me", word_jp: "メニュー", word_reading: "めにゅー", word_en: "menu", word2_jp: "メモ", word2_reading: "めも", word2_en: "memo / note", sent_jp: "みせのメニューをみます。", sent_en: "I look at the shop menu.", note: None },
    GojuonSpec { glyph: 'モ', reading: "も", romaji: "mo", word_jp: "モデル", word_reading: "もでる", word_en: "model", word2_jp: "モーニング", word2_reading: "もーにんぐ", word2_en: "morning set", sent_jp: "あたらしいモデルのくつです。", sent_en: "These are shoes of a new model.", note: None },
    GojuonSpec { glyph: 'ヤ', reading: "や", romaji: "ya", word_jp: "タイヤ", word_reading: "たいや", word_en: "tire", word2_jp: "イヤホン", word2_reading: "いやほん", word2_en: "earphones", sent_jp: "イヤホンでおんがくをききます。", sent_en: "I listen to music with earphones.", note: None },
    GojuonSpec { glyph: 'ユ', reading: "ゆ", romaji: "yu", word_jp: "ユニーク", word_reading: "ゆにーく", word_en: "unique", word2_jp: "ユーザー", word2_reading: "ゆーざー", word2_en: "user", sent_jp: "とてもユニークなはなしです。", sent_en: "It is a very unique story.", note: None },
    GojuonSpec { glyph: 'ヨ', reading: "よ", romaji: "yo", word_jp: "ヨーグルト", word_reading: "よーぐると", word_en: "yogurt", word2_jp: "ヨット", word2_reading: "よっと", word2_en: "yacht", sent_jp: "まいあさヨーグルトをたべます。", sent_en: "I eat yogurt every morning.", note: None },
    GojuonSpec { glyph: 'ラ', reading: "ら", romaji: "ra", word_jp: "ラジオ", word_reading: "らじお", word_en: "radio", word2_jp: "ランチ", word2_reading: "らんち", word2_en: "lunch", sent_jp: "えきでともだちとランチをたべます。", sent_en: "I eat lunch with a friend at the station.", note: None },
    GojuonSpec { glyph: 'リ', reading: "り", romaji: "ri", word_jp: "リモコン", word_reading: "りもこん", word_en: "remote", word2_jp: "リズム", word2_reading: "りずむ", word2_en: "rhythm", sent_jp: "つくえのうえにリモコンがあります。", sent_en: "The remote is on top of the desk.", note: None },
    GojuonSpec { glyph: 'ル', reading: "る", romaji: "ru", word_jp: "ルール", word_reading: "るーる", word_en: "rule", word2_jp: "ルーム", word2_reading: "るーむ", word2_en: "room", sent_jp: "がっこうのルールをまもります。", sent_en: "I follow the school rules.", note: None },
    GojuonSpec { glyph: 'レ', reading: "れ", romaji: "re", word_jp: "レモン", word_reading: "れもん", word_en: "lemon", word2_jp: "レジ", word2_reading: "れじ", word2_en: "cash register", sent_jp: "こうちゃにレモンをいれます。", sent_en: "I put lemon in my black tea.", note: None },
    GojuonSpec { glyph: 'ロ', reading: "ろ", romaji: "ro", word_jp: "ロビー", word_reading: "ろびー", word_en: "lobby", word2_jp: "ロック", word2_reading: "ろっく", word2_en: "lock / rock music", sent_jp: "ホテルのロビーであいます。", sent_en: "I meet them in the hotel lobby.", note: None },
    GojuonSpec { glyph: 'ワ', reading: "わ", romaji: "wa", word_jp: "ワイン", word_reading: "わいん", word_en: "wine", word2_jp: "ワニ", word2_reading: "わに", word2_en: "crocodile", sent_jp: "よるにしろいワインをのみます。", sent_en: "I drink white wine in the evening.", note: Some("Compare with ク & ウ: ワ starts with a short vertical left bar.") },
    GojuonSpec { glyph: 'ヲ', reading: "を", romaji: "wo", word_jp: "ヲタ", word_reading: "をた", word_en: "rare katakana wo", word2_jp: "ヲタク", word2_reading: "をたく", word2_en: "enthusiast / fan (slang)", sent_jp: "あそこにヲタクがいます。", sent_en: "There is a fan over there.", note: None },
    GojuonSpec { glyph: 'ン', reading: "ん", romaji: "n", word_jp: "パン", word_reading: "ぱん", word_en: "bread", word2_jp: "ペン", word2_reading: "ぺん", word2_en: "pen", sent_jp: "あさにパンとミルクです。", sent_en: "It is bread and milk in the morning.", note: Some("Critical pair ン vs ソ: stroke 2 sweeps UP from bottom-left to top-right.") },
    GojuonSpec { glyph: 'ー', reading: "ー", romaji: "-", word_jp: "カード", word_reading: "かーど", word_en: "long vowel mark", word2_jp: "ケーキ", word2_reading: "けーき", word2_en: "cake", sent_jp: "みせでケーキをかいました。", sent_en: "I bought cake at the shop.", note: Some("Extends the preceding katakana vowel sound by one mora.") },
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
    // Minimal pairs & phonetic traps (+16)
    DrillSpec { literal: "おばさん", reading: "おばさん", meaning: "aunt (short あ vs おばあさん)", category: "Minimal Pair", note: "Short ば contrasts directly with おばあさん (grandmother).", example_jp: "おばさんがうちへきます。", example_en: "My aunt is coming to our house." },
    DrillSpec { literal: "おばあさん", reading: "おばあさん", meaning: "grandmother (long あ vs おばさん)", category: "Minimal Pair", note: "Hold あ for one extra beat; skipping it turns grandmother into aunt.", example_jp: "おばあさんはげんきです。", example_en: "My grandmother is doing well." },
    DrillSpec { literal: "おじさん", reading: "おじさん", meaning: "uncle (short い vs おじいさん)", category: "Minimal Pair", note: "Short じ contrasts with おじいさん (grandfather).", example_jp: "おじさんとでんしゃにのります。", example_en: "I ride the train with my uncle." },
    DrillSpec { literal: "おじいさん", reading: "おじいさん", meaning: "grandfather (long い vs おじさん)", category: "Minimal Pair", note: "Long い (じい) adds a full mora compared to おじさん.", example_jp: "おじいさんがしんぶんをよみます。", example_en: "My grandfather reads the newspaper." },
    DrillSpec { literal: "きて", reading: "きて", meaning: "come / wear (short vs きって)", category: "Minimal Pair", note: "No small っ pause; contrasts directly with きって (stamp).", example_jp: "あしたここへきてください。", example_en: "Please come here tomorrow." },
    DrillSpec { literal: "きって", reading: "きって", meaning: "postage stamp (sokuon っ vs きて)", category: "Minimal Pair", note: "Small っ pauses one beat before て.", example_jp: "ゆうびんきょくできってをかいます。", example_en: "I buy postage stamps at the post office." },
    DrillSpec { literal: "おっと", reading: "おっと", meaning: "husband (sokuon っ vs おと sound)", category: "Minimal Pair", note: "Hold the consonant pause before と; おと without っ means sound.", example_jp: "おっとはかいしゃいんです。", example_en: "My husband is an office worker." },
    DrillSpec { literal: "びよういん", reading: "びよういん", meaning: "beauty salon (びよ vs びょういん)", category: "Minimal Pair", note: "Full-size よ (bi-yo-u-i-n) means salon, not hospital (びょういん).", example_jp: "しゅうまつにびよういんへいきます。", example_en: "I go to the beauty salon on the weekend." },
    DrillSpec { literal: "ゆうき", reading: "ゆうき", meaning: "courage (long う vs ゆき snow)", category: "Minimal Pair", note: "Hold ゆう for two beats; short ゆき means snow.", example_jp: "ゆうきをだしてはなします。", example_en: "I gather courage and speak up." },
    DrillSpec { literal: "こうこう", reading: "こうこう", meaning: "high school (long お vs ここ here)", category: "Minimal Pair", note: "Two long ō sounds (こ+う repeated); ここ means here.", example_jp: "いもうとはこうこうにかよっています。", example_en: "My younger sister attends high school." },
    DrillSpec { literal: "いしや", reading: "いしや", meaning: "stone dealer (いしや vs いしゃ)", category: "Minimal Pair", note: "Full-size や creates three morae (i-shi-ya), distinct from いしゃ (doctor).", example_jp: "まちのいしやをたずねました。", example_en: "I visited the town stone dealer." },
    DrillSpec { literal: "しゅじん", reading: "しゅじん", meaning: "husband / shopkeeper (short ゅ)", category: "Minimal Pair", note: "Short しゅ contrasts with long しゅうじん (prisoner).", example_jp: "みせのしゅじんがあいさつしました。", example_en: "The shopkeeper greeted us." },
    DrillSpec { literal: "しゅうじん", reading: "しゅうじん", meaning: "prisoner (long ゅう vs しゅじん)", category: "Minimal Pair", note: "Extra う lengthens ゅ to two morae; never drop the う.", example_jp: "ものがたりにしゅうじんがでてきます。", example_en: "A prisoner appears in the story." },
    DrillSpec { literal: "さっか", reading: "さっか", meaning: "author (sokuon っ vs さか slope)", category: "Minimal Pair", note: "Small っ doubles k; short さか means hill or slope.", example_jp: "ゆうめいなさっかのほんをよみます。", example_en: "I read a book by a famous author." },
    DrillSpec { literal: "とおり", reading: "とおり", meaning: "street / avenue (long お vs とり)", category: "Minimal Pair", note: "Spelled とおり (long ō) rather than とうり; とり means bird.", example_jp: "ひろいとおりをまっすぐあるきます。", example_en: "I walk straight down the wide street." },
    DrillSpec { literal: "じゆう", reading: "じゆう", meaning: "freedom (じゆ vs じゅう ten)", category: "Minimal Pair", note: "Full-size ゆ (ji-yu-u) is 3 morae; じゅう (small ゅ) means ten.", example_jp: "じゆうなじかんがすこしあります。", example_en: "I have a little free time." },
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
    // Minimal pairs & core loanword drills (+16)
    DrillSpec { literal: "ビル", reading: "びる", meaning: "building (short イ vs ビール)", category: "Minimal Pair", note: "Two short morae (bi-ru); adding ー turns it into beer.", example_jp: "えきまえにたかいビルがあります。", example_en: "There is a tall building in front of the station." },
    DrillSpec { literal: "ビール", reading: "びーる", meaning: "beer (long vowel ー vs ビル)", category: "Minimal Pair", note: "Hold ビ for two beats with ー; short ビル means building.", example_jp: "つめたいビールをいっぱいのみます。", example_en: "I drink a glass of cold beer." },
    DrillSpec { literal: "チーズ", reading: "ちーず", meaning: "cheese (チ + ー + ズ)", category: "Long Vowel", note: "チ with ー lengthens i; ズ carries dakuten on ス.", example_jp: "サンドイッチにチーズをはさみます。", example_en: "I put cheese inside the sandwich." },
    DrillSpec { literal: "カード", reading: "かーど", meaning: "card (long ア vs カド corner)", category: "Minimal Pair", note: "Long ー keeps ア stretched; short かど means corner.", example_jp: "カードではらいます。", example_en: "I will pay by card." },
    DrillSpec { literal: "ペット", reading: "ぺっと", meaning: "pet (ペ + ッ + ト vs ベッド)", category: "Minimal Pair", note: "Handakuten ペ and voiceless ト contrast with voiced ベッド (bed).", example_jp: "ペットのかわいいいぬがいます。", example_en: "I have a cute pet dog." },
    DrillSpec { literal: "チケット", reading: "ちけっと", meaning: "ticket (ケ vs ク + sokuon ッ)", category: "Confusable Pair", note: "ケ stays distinct from ク; small ッ pauses before ト.", example_jp: "えいがのチケットをよやくしました。", example_en: "I reserved a movie ticket." },
    DrillSpec { literal: "ホテル", reading: "ほてる", meaning: "hotel (テ vs チ)", category: "Confusable Pair", note: "テ has a flat horizontal top bar; チ starts with a slanted tick.", example_jp: "このホテルはとてもしずかです。", example_en: "This hotel is very quiet." },
    DrillSpec { literal: "レストラン", reading: "れすとらん", meaning: "restaurant (レ + ス + ト + ラ + ン)", category: "Loanword", note: "Ends with ン (up-sweep), never ソ.", example_jp: "ゆうめいなレストランでたべます。", example_en: "I eat at a famous restaurant." },
    DrillSpec { literal: "スーパー", reading: "すーぱー", meaning: "supermarket (two ー marks)", category: "Long Vowel", note: "Both ス and パ hold an extra beat via ー.", example_jp: "スーパーでやさいをかいます。", example_en: "I buy vegetables at the supermarket." },
    DrillSpec { literal: "デパート", reading: "でぱーと", meaning: "department store (デ + パ + ー)", category: "Handakuten", note: "Combines dakuten デ and handakuten パ with long vowel ー.", example_jp: "デパートでくつをえらびます。", example_en: "I choose shoes at the department store." },
    DrillSpec { literal: "カレンダー", reading: "かれんだー", meaning: "calendar (ン + ダ + ー)", category: "Dakuten", note: "Notice ン (up-sweep) before voiced ダ + ー.", example_jp: "カレンダーによていをかきます。", example_en: "I write plans on the calendar." },
    DrillSpec { literal: "ボランティア", reading: "ぼらんてぃあ", meaning: "volunteer (extended ティ)", category: "Extended Kana", note: "テ + small ィ = ti (not チ chi).", example_jp: "ちいきのボランティアにさんかします。", example_en: "I take part in local volunteer work." },
    DrillSpec { literal: "アルバイト", reading: "あるばいと", meaning: "part-time job (core loanword)", category: "Loanword", note: "Everyday JLPT katakana word borrowed from German Arbeit.", example_jp: "まいしゅうアルバイトをしています。", example_en: "I work a part-time job every week." },
    DrillSpec { literal: "アンケート", reading: "あんけーと", meaning: "survey / questionnaire (ン + ケ + ー)", category: "Loanword", note: "Ends in ー + ト; watch ン (up-sweep) and ケ.", example_jp: "アンケートにこたえてください。", example_en: "Please answer the survey." },
    DrillSpec { literal: "インターネット", reading: "いんたーねっと", meaning: "internet (ン + ー + ッ + ト)", category: "Sokuon", note: "Tracks both long vowel ー and geminate pause ッ.", example_jp: "インターネットでしらべます。", example_en: "I look it up on the internet." },
    DrillSpec { literal: "ファイル", reading: "ふぁいる", meaning: "file (extended ファ)", category: "Extended Kana", note: "フ + small ァ makes a single 'fa' mora.", example_jp: "たいせつなファイルをほぞんします。", example_en: "I save the important file." },
];

pub fn build_kana_items(
    kvg: &HashMap<char, KvgGlyph>,
    next_id: &mut u32,
    next_sent_id: &mut u32,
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
        let sentences = build_gojuon_sentences(spec, next_sent_id)?;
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
            sentences,
            confusable_notes: spec.note.map(str::to_string),
            formation: None,
            distractors: Vec::new(),
            order_index: order_hira,
        });
        order_hira += 1;
    }

    // Hiragana Dakuten, Handakuten, Yoon, Sokuon, Minimal Pair & Confusable-Pair Word Drills.
    for drill in HIRAGANA_DRILLS {
        let id = ItemId::new(*next_id);
        *next_id += 1;
        items.push(build_drill_item(
            id,
            CurriculumStage::N5Hiragana,
            drill,
            order_hira,
            next_sent_id,
        ));
        order_hira += 1;
    }

    // 2. Katakana Gojuon (46) + long vowel mark `ー` (47) + standalone `゛` and `゜` marks (49).
    let mut order_kata = 0u16;
    for spec in KATAKANA_GOJUON {
        let strokes = kvg
            .get(&spec.glyph)
            .map(|g| g.strokes.clone())
            .ok_or_else(|| format!("missing KanjiVG strokes for katakana '{}'", spec.glyph))?;
        let id = ItemId::new(*next_id);
        *next_id += 1;
        let sentences = build_gojuon_sentences(spec, next_sent_id)?;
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
            sentences,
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
            next_sent_id,
        ));
        order_kata += 1;
    }

    // Katakana Dakuten, Handakuten, Yoon, Sokuon, Long Vowel, Minimal Pair & Confusable-Pair Drills.
    for drill in KATAKANA_DRILLS {
        let id = ItemId::new(*next_id);
        *next_id += 1;
        items.push(build_drill_item(
            id,
            CurriculumStage::N5Katakana,
            drill,
            order_kata,
            next_sent_id,
        ));
        order_kata += 1;
    }

    Ok(items)
}

fn build_gojuon_sentences(
    spec: &GojuonSpec,
    next_sent_id: &mut u32,
) -> Result<Vec<ContextualSentence>, String> {
    let mut alloc = || {
        let s = *next_sent_id;
        *next_sent_id += 1;
        s
    };

    let s1 = ContextualSentence {
        id: alloc(),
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

    let s2 = ContextualSentence {
        id: alloc(),
        jp_text: spec.word2_jp.to_string(),
        en_text: spec.word2_en.to_string(),
        target_reading: spec.word2_reading.to_string(),
        target_meaning: spec.word2_en.to_string(),
        tokens: vec![SentenceToken {
            surface: spec.word2_jp.to_string(),
            reading: Some(spec.word2_reading.to_string()),
            gloss: Some(spec.word2_en.to_string()),
            is_target: true,
        }],
        is_compound_fallback: true,
    };

    let (tgt_jp, tgt_rd, tgt_en, pos) = if let Some(p) = spec.sent_jp.find(spec.word_jp) {
        (spec.word_jp, spec.word_reading, spec.word_en, p)
    } else if let Some(p) = spec.sent_jp.find(spec.word2_jp) {
        (spec.word2_jp, spec.word2_reading, spec.word2_en, p)
    } else {
        return Err(format!(
            "kana '{}' sentence '{}' contains neither '{}' nor '{}'",
            spec.glyph, spec.sent_jp, spec.word_jp, spec.word2_jp
        ));
    };

    let mut tokens = Vec::new();
    let before = &spec.sent_jp[..pos];
    let after = &spec.sent_jp[pos + tgt_jp.len()..];
    if !before.is_empty() {
        tokens.push(SentenceToken {
            surface: before.to_string(),
            reading: None,
            gloss: None,
            is_target: false,
        });
    }
    tokens.push(SentenceToken {
        surface: tgt_jp.to_string(),
        reading: Some(tgt_rd.to_string()),
        gloss: Some(tgt_en.to_string()),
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

    let s3 = ContextualSentence {
        id: alloc(),
        jp_text: spec.sent_jp.to_string(),
        en_text: spec.sent_en.to_string(),
        target_reading: tgt_rd.to_string(),
        target_meaning: tgt_en.to_string(),
        tokens,
        is_compound_fallback: false,
    };

    Ok(vec![s1, s2, s3])
}

#[allow(clippy::too_many_arguments)]
fn build_mark_item(
    id: ItemId,
    glyph: char,
    reading: &str,
    label: &str,
    note: &str,
    strokes: Vec<StrokeData>,
    order_index: u16,
    next_sent_id: &mut u32,
) -> StudyItem {
    let sid = *next_sent_id;
    *next_sent_id += 1;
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
            id: sid,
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
    next_sent_id: &mut u32,
) -> StudyItem {
    let sid = *next_sent_id;
    *next_sent_id += 1;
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
            id: sid,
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
