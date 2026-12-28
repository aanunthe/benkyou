//! Pure-Rust offline semantic radical & component guide for Japanese Kanji.
//! Covers core classical Kangxi radicals used across JLPT N5–N1 with positional
//! variants, Japanese names, English meanings, stroke counts, concise memory notes,
//! and representative JLPT example kanji.

use crate::romaji::{katakana_to_hiragana, romaji_to_hiragana};

/// Metadata describing a classical Kangxi radical in Japanese usage.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RadicalInfo {
    /// Classical Kangxi radical number (`1..=214`).
    pub number: u8,
    /// Canonical Kangxi glyph form.
    pub glyph: &'static str,
    /// Common positional/Japanese variant glyphs (e.g. `亻`, `氵`, `扌`).
    pub variants: &'static [&'static str],
    /// Traditional Japanese radical name in hiragana.
    pub name_jp: &'static str,
    /// Hepburn romaji reading of `name_jp`.
    pub name_romaji: &'static str,
    /// Concise English meaning.
    pub meaning: &'static str,
    /// Stroke count of the canonical form.
    pub strokes: u8,
    /// Brief semantic cue for learners.
    pub note: &'static str,
    /// Representative example kanji containing this radical.
    pub examples: &'static [&'static str],
}

#[allow(clippy::too_many_arguments)]
const fn rad(
    number: u8,
    glyph: &'static str,
    variants: &'static [&'static str],
    name_jp: &'static str,
    name_romaji: &'static str,
    meaning: &'static str,
    strokes: u8,
    note: &'static str,
    examples: &'static [&'static str],
) -> RadicalInfo {
    RadicalInfo {
        number,
        glyph,
        variants,
        name_jp,
        name_romaji,
        meaning,
        strokes,
        note,
        examples,
    }
}

/// Core Japanese radicals ordered by classical Kangxi number (1..=214).
pub const CORE_RADICALS: &[RadicalInfo] = &[
    rad(1, "一", &[], "いち", "ichi", "one, ground, sky", 1, "Single horizontal bar marking unity or a top/bottom line.", &["一", "三", "上", "下"]),
    rad(2, "丨", &[], "たてぼう", "tatebou", "vertical line", 1, "Central vertical stroke joining parts together.", &["中", "串"]),
    rad(3, "丶", &[], "てん", "ten", "dot", 1, "Small accent stroke denoting a point or drop.", &["丸", "主", "丼"]),
    rad(4, "丿", &[], "の", "no", "slash, bend", 1, "Sweeping left-diagonal stroke.", &["久", "之", "乏"]),
    rad(5, "乙", &["乚"], "おつ", "otsu", "second, twist", 1, "Curved hook line suggesting bending or winding.", &["乙", "九", "乱", "乳"]),
    rad(6, "亅", &[], "はねぼう", "hanebou", "hook", 1, "Vertical stroke ending with a crisp upward hook.", &["了", "事", "予"]),
    rad(7, "二", &[], "に", "ni", "two", 2, "Pair of horizontal lines for duality or layers.", &["二", "五", "亜", "互"]),
    rad(8, "亠", &[], "なべぶた", "nabebuta", "lid, pot cover", 2, "Roof-like cap placed above a character.", &["京", "交", "夜", "高"]),
    rad(9, "人", &["亻", "𠆢"], "ひと・にんべん", "hito / ninben", "person, human", 2, "Left-side 亻 signals actions, roles, or people.", &["人", "休", "体", "作"]),
    rad(10, "儿", &[], "ひとあし", "hitoashi", "legs, walking person", 2, "Two curved legs supporting the bottom of a kanji.", &["元", "兄", "先", "見"]),
    rad(11, "入", &[], "いりがしら", "irigashira", "enter", 2, "Entering inward; right stroke leans over the left.", &["入", "全", "両"]),
    rad(12, "八", &["ハ"], "はち", "hachi", "eight, divide", 2, "Two parting strokes implying splitting or spreading.", &["八", "公", "六", "共"]),
    rad(13, "冂", &[], "まきがまえ", "makigamae", "upside-down box", 2, "Open outer frame enclosing interior elements.", &["円", "内", "再", "同"]),
    rad(14, "冖", &[], "わかんむり", "wakanmuri", "cover, crown", 2, "Flat cover without the top dot of 宀.", &["写", "冠", "冥", "冗"]),
    rad(15, "冫", &[], "にすい", "nisui", "ice, cold", 2, "Two droplets on the left signal ice, chill, or hardening.", &["冷", "凍", "次", "准"]),
    rad(16, "几", &[], "きにょう", "kinyou", "small table, wind", 2, "Low desk silhouette used as a frame.", &["机", "凡", "処", "凪"]),
    rad(17, "凵", &[], "うけばこ", "ukebako", "open box, receptacle", 2, "Open-top container or hollow pit.", &["出", "凶", "凹", "凸"]),
    rad(18, "刀", &["刂"], "かたな・りっとう", "katana / rittou", "sword, knife", 2, "Right-side 刂 signals cutting, carving, or division.", &["刀", "切", "別", "利"]),
    rad(19, "力", &[], "ちから", "chikara", "power, strength", 2, "Bent arm denoting effort, force, or work.", &["力", "加", "動", "勉"]),
    rad(20, "勹", &[], "つつみがまえ", "tsutsumigamae", "wrap, embrace", 2, "Curving enclosure wrapping something inside.", &["包", "句", "旬", "匂"]),
    rad(21, "匕", &[], "さじ", "saji", "spoon, ladle", 2, "Small spoon profile suggesting change or comparison.", &["化", "北", "匙"]),
    rad(22, "匚", &[], "はこがまえ", "hakogamae", "side-open box", 2, "Horizontal container opening to the right.", &["区", "医", "匹", "匠"]),
    rad(24, "十", &[], "じゅう", "juu", "ten, needle", 2, "Crossed lines marking ten or completion.", &["十", "千", "半", "南"]),
    rad(25, "卜", &[], "ぼく", "boku", "divination", 2, "Crack pattern on tortoise shells used in fortune-telling.", &["占", "外", "卦", "朴"]),
    rad(26, "卩", &["㔾"], "ふしづくり", "fushizukuri", "seal, kneeling person", 2, "Kneeling silhouette linked with stamps, joints, or command.", &["印", "危", "即", "巻"]),
    rad(27, "厂", &[], "がんだれ", "gandare", "cliff", 2, "Overhanging stone ledge sheltering elements beneath.", &["原", "厚", "歴", "圧"]),
    rad(28, "厶", &[], "む", "mu", "private, triangle", 2, "Coiled shape used in personal or gathered meanings.", &["私", "去", "参", "弁"]),
    rad(29, "又", &[], "また", "mata", "right hand, again", 2, "Reaching hand indicating grasping or repetition.", &["又", "友", "取", "反"]),
    rad(30, "口", &[], "くち・くちへん", "kuchi / kuchihen", "mouth, opening", 3, "Marks speech, eating, sounds, or openings.", &["口", "味", "問", "名"]),
    rad(31, "囗", &[], "くにがまえ", "kunigamae", "enclosure, border", 3, "Full outer box marking borders, rooms, or states.", &["国", "回", "図", "囲"]),
    rad(32, "土", &[], "つち・つちへん", "tsuchi / tsuchihen", "earth, ground", 3, "Marks soil, places, walls, and land.", &["土", "地", "場", "壁"]),
    rad(33, "士", &[], "さむらい", "samurai", "scholar, warrior", 3, "Top bar longer than bottom (opposite of 土).", &["士", "声", "売", "志"]),
    rad(36, "夕", &[], "た・ゆうべ", "ta / yuube", "evening, dusk", 3, "Crescent moon seen at nightfall.", &["夕", "外", "多", "夜"]),
    rad(37, "大", &[], "だい", "dai", "big, great", 3, "Person spreading arms wide to show scale.", &["大", "太", "夫", "天"]),
    rad(38, "女", &[], "おんな・おんなへん", "onna / onnahen", "woman, female", 3, "Signals family ties, grace, or feminine nouns.", &["女", "好", "妹", "始"]),
    rad(39, "子", &[], "こ・こへん", "ko / kohen", "child, seed", 3, "Swaddled infant denoting youth, birth, or learning.", &["子", "学", "字", "季"]),
    rad(40, "宀", &[], "うかんむり", "ukanmuri", "roof, house", 3, "House roof overhead marks rooms, home, or safety.", &["家", "室", "安", "定"]),
    rad(41, "寸", &[], "すん", "sun", "inch, measure, hand", 3, "Dotted wrist suggesting measuring or deliberate action.", &["寸", "寺", "村", "守"]),
    rad(42, "小", &["⺌", "⺍"], "しょう", "shou", "small, few", 3, "Compact form expressing smallness or fineness.", &["小", "少", "尚", "当"]),
    rad(44, "尸", &[], "しかばね", "shikabane", "body, awning", 3, "Bent figure or roof shelter used for rooms and posture.", &["局", "居", "屋", "届"]),
    rad(46, "山", &[], "やま・やまへん", "yama / yamahen", "mountain", 3, "Three peaks denoting terrain, slopes, or heights.", &["山", "岩", "岸", "島"]),
    rad(47, "巛", &["川"], "かわ・まがりかわ", "kawa / magarikawa", "river, stream", 3, "Flowing currents between banks.", &["川", "州", "巡", "巣"]),
    rad(48, "工", &[], "たくみ", "takumi", "work, craft", 3, "Carpenter's square marking skill or construction.", &["工", "左", "差", "巨"]),
    rad(49, "己", &[], "おのれ", "onore", "self", 3, "Open coiled shape meaning oneself (distinguish 已/巳).", &["己", "起", "記", "改"]),
    rad(50, "巾", &[], "はば・きんべん", "haba / kinben", "cloth, towel", 3, "Hanging fabric linked to banners, clothes, and markets.", &["市", "布", "師", "帯"]),
    rad(51, "干", &[], "かん", "kan", "dry, shield", 3, "Forked pole or shield indicating flatness or balance.", &["干", "平", "年", "幸"]),
    rad(52, "幺", &[], "いとがしら", "itogashira", "short thread, tiny", 3, "Small twisted skein evoking youth or fineness.", &["幼", "幻", "幾", "幽"]),
    rad(53, "广", &[], "まだれ", "madare", "slanted roof, shelter", 3, "Lean-to roof over buildings, halls, and storage.", &["店", "広", "度", "庭"]),
    rad(54, "廴", &[], "えんにょう", "ennyou", "long stride", 3, "Sweeping base meaning walking or extending.", &["建", "延", "廷"]),
    rad(57, "弓", &[], "ゆみ・ゆみへん", "yumi / yumihen", "bow", 3, "Curved archery bow tied to pulling, tension, and strength.", &["弓", "引", "強", "張"]),
    rad(59, "彡", &[], "さんづくり", "sanzukuri", "bristle, pattern", 3, "Three parallel strokes suggesting hair, beauty, or light.", &["形", "影", "彩", "彫"]),
    rad(60, "彳", &[], "ぎょうにんべん", "gyouninben", "step, crossroads", 3, "Left half of 行 marking motion, roads, or waiting.", &["行", "待", "後", "徒"]),
    rad(61, "心", &["忄", "⺗"], "こころ・りっしんべん", "kokoro / risshinben", "heart, mind", 4, "Left-side 忄 or bottom 心/⺗ marks emotion and thought.", &["心", "思", "忙", "性"]),
    rad(62, "戈", &[], "ほこづくり", "hokozukuri", "halberd, spear", 4, "Bladed weapon appearing in war, defense, and states.", &["戦", "成", "或", "感"]),
    rad(63, "戶", &["戸"], "とだれ", "todare", "door, household", 4, "Single-leaf wooden door for homes and rooms.", &["戸", "所", "房", "扇"]),
    rad(64, "手", &["扌"], "て・てへん", "te / tehen", "hand", 4, "Left-side 扌 is one of the most common action radicals.", &["手", "持", "打", "押"]),
    rad(65, "支", &[], "しにょう", "shinyou", "branch, support", 4, "Hand holding a twig; signals branching or backing.", &["支", "枝", "技", "鼓"]),
    rad(66, "攴", &["攵"], "のぶん・ぼくづくり", "nobun / bokuzukuri", "tap, strike", 4, "Hand holding a stick meaning teaching, rule, or action.", &["教", "政", "数", "放"]),
    rad(67, "文", &[], "ぶん", "bun", "writing, pattern", 4, "Crossed brush pattern linked to text and culture.", &["文", "対", "斉", "紋"]),
    rad(68, "斗", &[], "とます", "tomasu", "ladle, measure", 4, "Dipper used for grain volume and measuring.", &["料", "斜"]),
    rad(69, "斤", &[], "おのづくり", "onozukuri", "axe, weight", 4, "Hand axe marking cutting, newness, or judgment.", &["新", "近", "断", "折"]),
    rad(70, "方", &[], "ほう・かたへん", "hou / katahen", "direction, square", 4, "Banner pole suggesting direction, flags, or travel.", &["方", "族", "旅", "放"]),
    rad(72, "日", &[], "ひ・にちへん", "hi / nichihen", "sun, day", 4, "Signals light, weather, seasons, or time.", &["日", "明", "時", "春"]),
    rad(73, "曰", &[], "ひらび", "hirabi", "say, flat sun", 4, "Wider box than 日, often representing speech or writing.", &["書", "最", "替", "曾"]),
    rad(74, "月", &[], "つき・にくづき", "tsuki / nikuzuki", "moon, month, flesh", 4, "Moon for time, or variant of 肉 (130) for body parts.", &["月", "朝", "有", "体"]),
    rad(75, "木", &[], "き・きへん", "ki / kihen", "tree, wood", 4, "Marks trees, lumber, tools, and structures.", &["木", "林", "校", "森"]),
    rad(76, "欠", &[], "あくび", "akubi", "yawn, lack", 4, "Open mouth figure denoting breathing, blowing, or desire.", &["次", "歌", "飲", "欧"]),
    rad(77, "止", &[], "とめる", "tomeru", "stop, foot", 4, "Footprint symbol linked to halting, walking, or justice.", &["止", "正", "歩", "歳"]),
    rad(78, "歹", &["歺"], "がつへん", "gatsuhen", "death, bone", 4, "Skeletal fragment signaling decay, danger, or loss.", &["死", "残", "列", "殖"]),
    rad(79, "殳", &[], "るまた", "rumata", "weapon, strike", 4, "Hand wielding a staff in motion or destruction.", &["段", "殺", "設", "殿"]),
    rad(80, "毋", &["母"], "なかれ・はは", "nakare / haha", "do not, mother", 4, "Associated with nurturing or prohibition.", &["母", "毎", "毒", "貫"]),
    rad(81, "比", &[], "くらべる", "kuraberu", "compare", 4, "Two figures side by side denoting comparison.", &["比", "皆", "批", "昆"]),
    rad(82, "毛", &[], "け", "ke", "hair, fur", 4, "Fine strands representing fur, wool, or feathers.", &["毛", "筆", "尾", "耗"]),
    rad(83, "氏", &[], "うじ", "uji", "clan, surname", 4, "Marks family lineage, paper, or names.", &["氏", "民", "紙", "低"]),
    rad(84, "气", &[], "きがまえ", "kigamae", "steam, air, spirit", 4, "Rising vapor lines used in weather and energy kanji.", &["気", "汽"]),
    rad(85, "水", &["氵", "氺"], "みず・さんずい", "mizu / sanzui", "water, liquid", 4, "Three-drop 氵 marks rivers, seas, liquids, and washing.", &["水", "海", "池", "洗"]),
    rad(86, "火", &["灬"], "ひ・れっか", "hi / rekka", "fire, flame", 4, "Four-dot 灬 beneath signals heat, cooking, or glow.", &["火", "灯", "熱", "点"]),
    rad(87, "爪", &["爫"], "つめ・つめかんむり", "tsume / tsumekanmuri", "claw, nail", 4, "Downward hand 爫 grabbing or protecting from above.", &["爪", "愛", "受", "争"]),
    rad(88, "父", &[], "ちち", "chichi", "father", 4, "Crossed hands holding an emblem of authority.", &["父", "交", "爺"]),
    rad(91, "片", &[], "かた・かたへん", "kata / katahen", "slice, split board", 4, "One half of a split log denoting flat planks or sides.", &["片", "版", "牌"]),
    rad(93, "牛", &["牜"], "うし・うしへん", "ushi / ushihen", "cow, ox", 4, "Horned silhouette linked to cattle, goods, and farming.", &["牛", "物", "特", "牧"]),
    rad(94, "犬", &["犭"], "いぬ・けものへん", "inu / kemonohen", "dog, beast", 4, "Left-side 犭 marks animals, hunting, or instincts.", &["犬", "猫", "犯", "独"]),
    rad(96, "玉", &["王"], "たま・たまへん", "tama / tamahen", "jade, jewel, king", 5, "Left-side 王 marks gems, rings, and precious things.", &["玉", "王", "理", "現"]),
    rad(99, "甘", &[], "あまい", "amai", "sweet", 5, "Mouth holding something pleasant and sweet.", &["甘", "紺", "某"]),
    rad(100, "生", &[], "うまれる", "umareru", "life, birth, raw", 5, "Sprout rising from soil for growth and living things.", &["生", "産", "星", "性"]),
    rad(101, "用", &[], "もちいる", "mochiiru", "use", 5, "Wooden bucket frame marking utility and purpose.", &["用", "通", "角", "庸"]),
    rad(102, "田", &[], "た・たへん", "ta / tahen", "rice field", 5, "Divided plot marking farmland, maps, or boundaries.", &["田", "町", "界", "男"]),
    rad(104, "疒", &[], "やまいだれ", "yamaidare", "sickness, illness", 5, "Bed-like canopy framing illness, pain, and healing.", &["病", "痛", "疲", "症"]),
    rad(106, "白", &[], "しろ・しろへん", "shiro / shirohen", "white, clear", 5, "Bright ray form for whiteness, clarity, and purity.", &["白", "百", "的", "皆"]),
    rad(107, "皮", &[], "けがわ", "kegawa", "skin, hide", 5, "Hand peeling a hide; appears in surfaces and waves.", &["皮", "波", "破", "彼"]),
    rad(108, "皿", &[], "さら", "sara", "dish, bowl", 5, "Shallow vessel beneath containers, blood, or lids.", &["皿", "血", "盛", "盟"]),
    rad(109, "目", &[], "め・めへん", "me / mehen", "eye, look", 5, "Rotated eye marks seeing, sleeping, or inspecting.", &["目", "見", "眠", "看"]),
    rad(110, "矛", &[], "ほこ", "hoko", "spear, halberd", 5, "Curved lance appearing in conflict or softness.", &["矛", "柔", "務", "霧"]),
    rad(111, "矢", &[], "や・やへん", "ya / yahen", "arrow", 5, "Straight shaft for short distance, knowing, or shooting.", &["矢", "知", "短", "医"]),
    rad(112, "石", &[], "いし・いしへん", "ishi / ishihen", "stone, rock", 5, "Boulders below a cliff; signals hardness or minerals.", &["石", "岩", "研", "破"]),
    rad(113, "示", &["礻"], "しめす・しめすへん", "shimesu / shimesuhen", "altar, spirit, show", 5, "Left-side 礻 marks rituals, luck, blessings, and gods.", &["示", "社", "神", "祝"]),
    rad(115, "禾", &[], "のぎへん", "nogihen", "grain, rice stalk", 5, "Drooping grain ear marks crops, seasons, and value.", &["秋", "私", "科", "種"]),
    rad(116, "穴", &[], "あなかんむり", "anakanmuri", "cave, hole", 5, "Roof opening denoting hollows, space, or research.", &["空", "窓", "究", "突"]),
    rad(117, "立", &[], "たつ・たつへん", "tatsu / tatsuhen", "stand, erect", 5, "Person standing on the ground; denotes position or build.", &["立", "音", "章", "童"]),
    rad(118, "竹", &["⺮"], "たけ・たけかんむり", "take / takekanmuri", "bamboo", 6, "Top ⺮ marks bamboo items, baskets, writing, and flutes.", &["竹", "答", "筆", "箱"]),
    rad(119, "米", &[], "こめ・こめへん", "kome / komehen", "rice, grain", 6, "Scattered grains denoting food, powder, or precision.", &["米", "料", "精", "糖"]),
    rad(120, "糸", &["糹"], "いと・いとへん", "ito / itohen", "thread, silk", 6, "Twisted silk signals fabric, colors, ties, and lines.", &["糸", "紙", "線", "終"]),
    rad(122, "网", &["罒", "⺲"], "あみがしら", "amigashira", "net", 6, "Top 罒 frame marks nets, traps, placement, or laws.", &["買", "罪", "置", "罰"]),
    rad(123, "羊", &[], "ひつじ", "hitsuji", "sheep", 6, "Horns and fleece linked to beauty, flavor, and flocks.", &["羊", "美", "義", "群"]),
    rad(124, "羽", &[], "はね", "hane", "feather, wing", 6, "Paired wings signifying flying, learning, or lightness.", &["羽", "習", "翌", "翼"]),
    rad(125, "老", &["耂"], "おい・おいかんむり", "oi / oikanmuri", "old, elder", 6, "Top 耂 marks age, respect, and reflection.", &["老", "考", "者", "孝"]),
    rad(128, "耳", &[], "みみ・みみへん", "mimi / mimihen", "ear, listen", 6, "Marks hearing, jobs, shame, and gatherings.", &["耳", "聞", "職", "聴"]),
    rad(130, "肉", &["⺼"], "にく・にくづき", "niku / nikuzuki", "meat, body", 6, "Usually written like 月 on the left for organs and limbs.", &["肉", "胃", "脳", "胸"]),
    rad(131, "臣", &[], "しん", "shin", "minister, servant", 6, "Eye bowed downward denoting service or officials.", &["臣", "姫", "蔵", "臨"]),
    rad(132, "自", &[], "みずから", "mizukara", "self, nose", 6, "Originally a nose picture; points to oneself or origin.", &["自", "息", "臭", "鼻"]),
    rad(133, "至", &[], "いたる", "itaru", "arrive, reach", 6, "Arrow striking ground to show destination or limit.", &["至", "室", "屋", "到"]),
    rad(135, "舌", &[], "した", "shita", "tongue, speech", 6, "Mouth + tongue marks speech, tasting, and names.", &["舌", "話", "辞", "活"]),
    rad(137, "舟", &[], "ふね・ふねへん", "fune / funehen", "boat, ship", 6, "Hull outline linked to sailing and vessels.", &["舟", "船", "航", "艦"]),
    rad(138, "艮", &[], "こんづくり", "konzukuri", "stop, stubborn", 6, "Looking back; forms roots of good, root, and limit.", &["良", "根", "銀", "限"]),
    rad(139, "色", &[], "いろ", "iro", "color, look", 6, "Face/expression indicating hues or appearance.", &["色", "艶", "絶"]),
    rad(140, "艸", &["艹"], "くさかんむり", "kusakanmuri", "grass, plant", 6, "Ubiquitous top 艹 marks plants, flowers, tea, and medicine.", &["花", "草", "茶", "薬"]),
    rad(141, "虍", &[], "とらかんむり", "torakanmuri", "tiger stripes", 6, "Tiger head framing wild or intense concepts.", &["虎", "虚", "処", "慮"]),
    rad(142, "虫", &[], "むし・むしへん", "mushi / mushihen", "insect, creature", 6, "Coiled serpent/bug marking insects and small creatures.", &["虫", "虹", "蚊", "蜂"]),
    rad(143, "血", &[], "ち", "chi", "blood", 6, "Drop inside a dish 皿 representing blood or kinship.", &["血", "衆"]),
    rad(144, "行", &[], "ぎょうがまえ", "gyougamae", "go, crossroads", 6, "Intersection framing paths, streets, and conduct.", &["行", "術", "街", "衛"]),
    rad(145, "衣", &["衤"], "ころも・ころもへん", "koromo / koromohen", "clothes, garment", 6, "Left-side 衤 (with two dots) marks shirts, robes, and linings.", &["衣", "初", "補", "袋"]),
    rad(146, "襾", &["西"], "にし", "nishi", "west, cover", 6, "Cover/basket form used for west and essential ideas.", &["西", "要", "票", "覆"]),
    rad(147, "見", &[], "みる", "miru", "see, look", 7, "Eye atop walking legs denoting sight or opinion.", &["見", "覚", "親", "観"]),
    rad(148, "角", &[], "つの・つのへん", "tsuno / tsunohen", "horn, angle", 7, "Pointed horn marking corners, cups, or untying.", &["角", "解", "触"]),
    rad(149, "言", &["訁"], "ごんべん", "gonben", "speech, word", 7, "Left-side 訁/言 marks speaking, reading, laws, and truth.", &["言", "語", "話", "読"]),
    rad(150, "谷", &[], "たに", "tani", "valley", 7, "Gorge mouth marking hollows, customs, or wishes.", &["谷", "浴", "欲", "容"]),
    rad(151, "豆", &[], "まめ", "mame", "bean, vessel", 7, "Tall ceremonial dish denoting beans, height, or joy.", &["豆", "頭", "短", "豊"]),
    rad(152, "豕", &[], "いのこ", "inoko", "pig, boar", 7, "Four-legged boar found inside home and elephant kanji.", &["家", "象", "豪", "豚"]),
    rad(154, "貝", &[], "かい・かいへん", "kai / kaihen", "shell, money", 7, "Cowrie currency marks trade, wealth, buying, and fees.", &["買", "売", "財", "費"]),
    rad(155, "赤", &[], "あか", "aka", "red", 7, "Heat glowing bright red.", &["赤", "赦", "赫"]),
    rad(156, "走", &[], "そうにょう", "sounyou", "run", 7, "Arms swinging above a foot; denotes dashing or rising.", &["走", "起", "超", "越"]),
    rad(157, "足", &["⻊"], "あし・あしへん", "ashi / ashihen", "foot, leg", 7, "Marks steps, roads, jumping, and distance.", &["足", "路", "距", "踊"]),
    rad(158, "身", &[], "み・みへん", "mi / mihen", "body, self", 7, "Torso profile marking posture, height, or actions.", &["身", "体", "射", "謝"]),
    rad(159, "車", &[], "くるま・くるまへん", "kuruma / kurumahen", "cart, wheel, car", 7, "Overhead axle and wheels mark transport and rotation.", &["車", "転", "軽", "輸"]),
    rad(160, "辛", &[], "からい", "karai", "spicy, bitter, sharp", 7, "Chisel/pin marking sharpness, hardship, or crime.", &["辛", "辞", "親", "幸"]),
    rad(161, "辰", &[], "しんのたつ", "shinnotatsu", "dragon, morning", 7, "Clam-hoe shape linked to farming, shock, and dawn.", &["農", "振", "辱", "震"]),
    rad(162, "辵", &["辶", "⻌"], "しんにょう", "shinnyou", "walk, road", 7, "Sweeping base 辶 carries motion, roads, sending, and speed.", &["道", "近", "進", "通"]),
    rad(163, "邑", &["阝"], "おおざと", "oozato", "town, city (right 阝)", 7, "Right-side 阝 marks towns, capitals, and districts.", &["都", "部", "駅", "郵"]),
    rad(164, "酉", &[], "とりへん", "torihen", "sake jar, alcohol", 7, "Wine jug marking fermentation, drinks, and evening.", &["酒", "配", "医", "酸"]),
    rad(166, "里", &[], "さと", "sato", "village, mile", 7, "Field over earth marking neighborhoods, weight, and distance.", &["里", "重", "野", "量"]),
    rad(167, "金", &["釒"], "かね・かねへん", "kane / kanehen", "metal, gold, money", 8, "Marks metals, tools, bells, currency, and minerals.", &["金", "銀", "鉄", "鏡"]),
    rad(168, "長", &[], "ながい", "nagai", "long, leader", 8, "Flowing hair profile denoting length, growth, or chiefs.", &["長", "張", "帳"]),
    rad(169, "門", &[], "もんがまえ", "mongamae", "gate, door", 8, "Double swinging doors framing openings, rooms, and questions.", &["門", "開", "間", "関"]),
    rad(170, "阜", &["阝"], "こざとへん", "kozatohen", "mound, hill (left 阝)", 8, "Left-side 阝 marks slopes, barriers, steps, and defense.", &["院", "防", "階", "際"]),
    rad(172, "隹", &[], "ふるとり", "furutori", "short-tailed bird", 8, "Perching bird used in gathering, separation, and beauty.", &["集", "離", "難", "雑"]),
    rad(173, "雨", &["⻗"], "あめかんむり", "amekanmuri", "rain, weather", 8, "Top ⻗ canopy marks clouds, snow, thunder, and mist.", &["雨", "雪", "電", "雲"]),
    rad(174, "靑", &["青"], "あお", "ao", "blue, green, young", 8, "Vivid sprouting tone linked to clarity and youth.", &["青", "晴", "静", "精"]),
    rad(175, "非", &[], "あらず", "arazu", "wrong, non-", 8, "Opposed wings signifying negation or contrast.", &["非", "悲", "罪", "排"]),
    rad(176, "面", &[], "めん", "men", "face, surface", 9, "Framed face denoting surfaces, masks, or planes.", &["面", "麺"]),
    rad(177, "革", &[], "かわへん", "kawahen", "leather, reform", 9, "Stretched hide signifying shoes, change, and reform.", &["革", "靴", "鞄", "覇"]),
    rad(180, "音", &[], "おと", "oto", "sound, tone", 9, "Resonating mouth marks music, meaning, and dark shade.", &["音", "暗", "意", "響"]),
    rad(181, "頁", &[], "おおがい", "oogai", "head, page", 9, "Right-side 頁 marks heads, faces, order, and topics.", &["頭", "顔", "題", "願"]),
    rad(182, "風", &[], "かぜ", "kaze", "wind", 9, "Enclosure holding movement of air and customs.", &["風", "嵐", "颯"]),
    rad(183, "飛", &[], "とぶ", "tobu", "fly", 9, "Outspread wings gliding upward.", &["飛"]),
    rad(184, "食", &["飠"], "しょく・しょくへん", "shoku / shokuhen", "food, eat", 9, "Marks meals, restaurants, drinking, and nourishment.", &["食", "飯", "飲", "館"]),
    rad(185, "首", &[], "くび", "kubi", "neck, head, chief", 9, "Hair atop head indicating leadership or paths.", &["首", "道", "導"]),
    rad(186, "香", &[], "かおり", "kaori", "scent, fragrance", 9, "Grain over sun evoking sweet aroma.", &["香"]),
    rad(187, "馬", &[], "うま・うまへん", "uma / umahen", "horse", 10, "Marks steeds, stations, driving, and commotion.", &["馬", "駅", "騒", "験"]),
    rad(188, "骨", &[], "ほね・ほねへん", "hone / honehen", "bone", 10, "Joint and flesh below marking structure and frames.", &["骨", "髄", "骸"]),
    rad(189, "高", &[], "たかい", "takai", "tall, high", 10, "Multi-story tower silhouette.", &["高"]),
    rad(194, "鬼", &[], "おに", "oni", "ghost, demon", 10, "Masked spirit linked to souls, charm, and mystery.", &["鬼", "魂", "魔", "魅"]),
    rad(195, "魚", &[], "うお・うおへん", "uo / uohen", "fish", 11, "Scales and tail marking fish and seafood.", &["魚", "鮮", "鯨", "鮭"]),
    rad(196, "鳥", &[], "とり・とりへん", "tori / torihen", "bird", 11, "Feathered profile marking birds and song.", &["鳥", "鳴", "鶏", "鶴"]),
    rad(198, "鹿", &[], "しか", "shika", "deer", 11, "Antlers and hooves marking deer and elegance.", &["鹿", "麗", "塵"]),
    rad(199, "麥", &["麦"], "むぎ", "mugi", "wheat, barley", 11, "Grain ears used in bread, flour, and noodles.", &["麦", "麺", "麹"]),
    rad(200, "麻", &[], "あさ", "asa", "hemp, flax", 11, "Fibers drying under shelter; linked to numbness or cloth.", &["麻", "磨", "魔"]),
    rad(201, "黃", &["黄"], "き・きいろ", "ki / kiiro", "yellow", 12, "Golden earth hue.", &["黄", "横"]),
    rad(203, "黑", &["黒"], "くろ", "kuro", "black, dark", 12, "Soot above fire marking darkness, ink, and silence.", &["黒", "黙", "党", "墨"]),
    rad(209, "鼻", &[], "はな", "hana", "nose", 14, "Self 自 atop support marking scent and breathing.", &["鼻"]),
    rad(212, "龍", &["竜"], "りゅう", "ryuu", "dragon", 16, "Mythical crest marking power and rain.", &["竜", "龍", "滝"]),
    rad(213, "龜", &["亀"], "かめ", "kame", "turtle", 16, "Carapace outline symbolizing longevity.", &["亀"]),
];

/// Looks up a core radical by its classical Kangxi number (`1..=214`).
pub fn radical_by_number(number: u8) -> Option<&'static RadicalInfo> {
    CORE_RADICALS.iter().find(|r| r.number == number)
}

/// Looks up a core radical by its canonical glyph or any listed positional variant.
pub fn radical_by_glyph(glyph: &str) -> Option<&'static RadicalInfo> {
    let trimmed = glyph.trim();
    if trimmed.is_empty() {
        return None;
    }
    CORE_RADICALS
        .iter()
        .find(|r| r.glyph == trimmed)
        .or_else(|| CORE_RADICALS.iter().find(|r| r.variants.contains(&trimmed)))
}

/// Returns true when a user search query matches a radical's glyph, variant,
/// Japanese name (hiragana/katakana/romaji), English meaning, or `#number`.
pub fn radical_matches_query(info: &RadicalInfo, query: &str) -> bool {
    let q = query.trim().to_ascii_lowercase();
    if q.is_empty() {
        return false;
    }
    if q.starts_with('#') && q[1..].parse::<u8>().ok() == Some(info.number) {
        return true;
    }
    if info.glyph == q || info.variants.contains(&q.as_str()) {
        return true;
    }
    if info.name_jp.contains(&q)
        || info.name_romaji.contains(&q)
        || info.meaning.contains(&q)
    {
        return true;
    }
    let q_kata_hira = katakana_to_hiragana(&q);
    if !q_kata_hira.is_empty() && info.name_jp.contains(&q_kata_hira) {
        return true;
    }
    let q_hira = romaji_to_hiragana(&q);
    !q_hira.is_empty() && info.name_jp.contains(&q_hira)
}

/// Formats a compact dictionary-header summary line for a kanji's radical.
/// Falls back cleanly to the raw glyph/number when a rare Kangxi radical is outside `CORE_RADICALS`.
pub fn format_radical_summary(number: Option<u8>, glyph: Option<&str>) -> Option<String> {
    let info = number
        .and_then(radical_by_number)
        .or_else(|| glyph.and_then(radical_by_glyph));
    if let Some(r) = info {
        let head = if let Some(first_var) = r.variants.first() {
            format!("{}/{}", r.glyph, first_var)
        } else {
            r.glyph.to_string()
        };
        Some(format!(
            "Radical {head} ({} · {}) #{}",
            r.name_jp, r.meaning, r.number
        ))
    } else if let Some(g) = glyph {
        if let Some(n) = number {
            Some(format!("Radical {g} (#{n})"))
        } else {
            Some(format!("Radical {g}"))
        }
    } else {
        number.map(|n| format!("Radical #{n}"))
    }
}
