//! Open-source confusable kanji & kana lookalike pair matrix.
//! Used to surface discrimination tips on misses, pick realistic peer distractors,
//! and auto-schedule lookalike twins in the silent background adaptive queue.

pub struct ConfusableGroup {
    pub literals: &'static [&'static str],
    pub tip: &'static str,
}

pub const CONFUSABLE_GROUPS: &[ConfusableGroup] = &[
    // Hiragana lookalikes (9)
    ConfusableGroup {
        literals: &["ね", "れ", "わ"],
        tip: "Check the tail: ね loops inward, れ flicks out right, わ curves smoothly down.",
    },
    ConfusableGroup {
        literals: &["る", "ろ"],
        tip: "る ends with a small closed loop; ろ stays open at the bottom.",
    },
    ConfusableGroup {
        literals: &["さ", "き", "ち"],
        tip: "さ has 1 horizontal bar, き has 2 horizontal bars, ち drops straight through then curves.",
    },
    ConfusableGroup {
        literals: &["は", "ほ", "ま"],
        tip: "ほ adds a top cap over は; ま crosses both horizontal bars before looping.",
    },
    ConfusableGroup {
        literals: &["あ", "お"],
        tip: "あ sweeps cleanly through the center; お stops at the stem and adds a right dot.",
    },
    ConfusableGroup {
        literals: &["ぬ", "め"],
        tip: "ぬ adds a final loop on the right tail; め stops with a clean sweep.",
    },
    ConfusableGroup {
        literals: &["い", "り"],
        tip: "い is wider with a short right hook; り is narrower and drops straighter on the right.",
    },
    ConfusableGroup {
        literals: &["う", "つ"],
        tip: "う carries a top tilted stroke; つ is a single sweeping curve.",
    },
    ConfusableGroup {
        literals: &["た", "な"],
        tip: "た ends with parallel こ strokes; な has a dot above a looped tail.",
    },
    // Katakana lookalikes (9)
    ConfusableGroup {
        literals: &["シ", "ツ"],
        tip: "シ strokes sit horizontally and sweep upward; ツ strokes sit vertically and sweep downward.",
    },
    ConfusableGroup {
        literals: &["ソ", "ン"],
        tip: "ソ starts with a vertical tick and sweeps downward; ン starts flat and sweeps upward.",
    },
    ConfusableGroup {
        literals: &["ノ", "メ", "ナ"],
        tip: "ノ is one sweep; メ crosses diagonally; ナ crosses a flat horizontal bar.",
    },
    ConfusableGroup {
        literals: &["ウ", "ワ", "フ"],
        tip: "フ has no left tick; ワ adds a left vertical drop; ウ adds a center top tick.",
    },
    ConfusableGroup {
        literals: &["ク", "ケ", "タ"],
        tip: "ク stays open inside; タ adds an interior cross tick; ケ starts flat then splits right.",
    },
    ConfusableGroup {
        literals: &["コ", "ユ", "ヨ"],
        tip: "コ has 2 bars, ヨ has 3 bars, ユ extends the bottom bar past the right edge.",
    },
    ConfusableGroup {
        literals: &["ヌ", "ス"],
        tip: "ヌ crosses diagonally through the corner stroke; ス stops at the bend and flicks right.",
    },
    ConfusableGroup {
        literals: &["ア", "マ"],
        tip: "ア drops curving left from the top bar; マ meets in a sharp right tick.",
    },
    ConfusableGroup {
        literals: &["チ", "テ"],
        tip: "チ starts with a slanted crown tick; テ starts with a flat horizontal bar.",
    },
    // Kanji lookalikes N5-N1 (34)
    ConfusableGroup {
        literals: &["人", "入", "八"],
        tip: "人 leans from the top left stroke; 入 peaks on the right stroke; 八 stays split open.",
    },
    ConfusableGroup {
        literals: &["日", "目", "白", "自", "百"],
        tip: "Count inner bars: 日=1, 目=2; 白 adds a top tick; 自 adds top tick + 2 inner bars; 百 adds top roof bar.",
    },
    ConfusableGroup {
        literals: &["木", "本", "体", "休", "禾"],
        tip: "本 adds a root bar at the bottom of 木; 休=person+tree; 体=person+origin; 禾 adds a slanted grain stroke on top.",
    },
    ConfusableGroup {
        literals: &["大", "太", "犬", "天", "夫"],
        tip: "太 puts the dot low inside 大; 犬 puts the dot high right; 天 caps 大 with a top bar; 夫 pokes through the top.",
    },
    ConfusableGroup {
        literals: &["土", "士", "王", "玉"],
        tip: "土 has a longer bottom bar (earth); 士 has a longer top bar (scholar); 玉 adds a dot to 王.",
    },
    ConfusableGroup {
        literals: &["右", "石", "左", "古"],
        tip: "右 sweeps steeply before the horizontal bar with 口; 左 draws horizontal first with 工; 石 starts flat; 古 puts 十 on 口.",
    },
    ConfusableGroup {
        literals: &["末", "未", "来", "米"],
        tip: "末 has a longer top bar (end/tip); 未 has a longer bottom bar (not yet); 来 adds dots; 米 drops top ticks.",
    },
    ConfusableGroup {
        literals: &["待", "持", "特", "時", "詩"],
        tip: "All share 寺 on the right — check the left radical: 彳(wait), 扌(hold), 牛(special), 日(time), 言(poem).",
    },
    ConfusableGroup {
        literals: &["買", "売", "読", "続"],
        tip: "買 puts 网 over 貝 (buy); 売 puts 士 on top (sell); 読 adds 言 (read); 続 adds 糸 (continue).",
    },
    ConfusableGroup {
        literals: &["貸", "借", "貨"],
        tip: "貸 uses 代+貝 (lend); 借 uses 亻+昔 (borrow); 貨 uses 化+貝 (money/goods).",
    },
    ConfusableGroup {
        literals: &["晴", "清", "精", "請", "静"],
        tip: "All carry 青 — check the left radical: 日(clear sky), 氵(pure), 米(essence), 言(request), or 争 on right(quiet).",
    },
    ConfusableGroup {
        literals: &["飲", "飯", "館"],
        tip: "All carry 食/飠 on the left: 欠(drink), 反(rice/meal), 官(hall/building).",
    },
    ConfusableGroup {
        literals: &["鳥", "島", "烏"],
        tip: "鳥 has 4 legs + eye bar (bird); 島 swaps legs for 山 (island); 烏 removes the eye bar (crow).",
    },
    ConfusableGroup {
        literals: &["問", "間", "聞", "開", "閉"],
        tip: "Check inside 門 (gate): 口(ask), 日(interval), 耳(listen), 井(open), 才(close).",
    },
    ConfusableGroup {
        literals: &["早", "草", "車"],
        tip: "早 stacks 日 over 十; 草 caps 早 with 艹; 車 runs a vertical axis straight through 日.",
    },
    ConfusableGroup {
        literals: &["千", "干", "午", "牛"],
        tip: "千 slants on top; 干 is flat; 午 stops inside the top bar; 牛 pokes above the top bar.",
    },
    ConfusableGroup {
        literals: &["力", "刀", "万", "方"],
        tip: "力 pokes above the horizontal bar; 刀 stops flush; 万 has a top bar with curved left drop; 方 adds a top dot.",
    },
    ConfusableGroup {
        literals: &["友", "反", "抜", "髪"],
        tip: "友 crosses at the top left (friend); 反 uses a cliff stroke (oppose); 抜 adds 扌; 髪 adds 長.",
    },
    ConfusableGroup {
        literals: &["氷", "水", "永", "泳"],
        tip: "氷 adds a left drop dot to 水; 永 adds a top crown dot (eternal); 泳 adds 氵 (swim).",
    },
    ConfusableGroup {
        literals: &["微", "徴"],
        tip: "微 puts 山 and 兀 in the middle (subtle); 徴 puts 山 and 王 in the middle (collect/sign).",
    },
    ConfusableGroup {
        literals: &["己", "已", "巳"],
        tip: "Check how high the middle stroke rises on the left: 己 open, 已 halfway, 巳 closed completely.",
    },
    ConfusableGroup {
        literals: &["延", "建", "健"],
        tip: "延 uses 廴 + 正 (extend); 建 uses 廴 + 聿 (build); 健 adds 亻 to 建 (healthy).",
    },
    ConfusableGroup {
        literals: &["感", "減", "惑"],
        tip: "感 pairs 咸+心 (feel); 減 pairs 氵+咸 (decrease); 惑 pairs 或+心 (bewildered).",
    },
    ConfusableGroup {
        literals: &["準", "雑", "難"],
        tip: "All contain 隹 (short-tailed bird): check 氵+十 (prepare), 九+木 (misc), 廿/口/夫 (difficult).",
    },
    ConfusableGroup {
        literals: &["壁", "璧", "避"],
        tip: "All share 辟: 土 below (wall), 玉 below (jade/perfection), 辶 left (avoid).",
    },
    ConfusableGroup {
        literals: &["測", "側", "則"],
        tip: "則 is the base (rule); 側 adds 亻 (side); 測 adds 氵 (measure).",
    },
    ConfusableGroup {
        literals: &["輸", "諭", "愉"],
        tip: "All share 俞 on the right: 車(transport), 言(admonish), 忄(pleasant).",
    },
    ConfusableGroup {
        literals: &["縁", "緑", "録"],
        tip: "緑=糸+彑/水 (green); 録=金+彑/水 (record); 縁=糸+彖 (edge/fate).",
    },
    ConfusableGroup {
        literals: &["賞", "償", "党"],
        tip: "賞 puts 貝 below (prize); 償 adds 亻 left (repay); 党 puts 儿 below (party).",
    },
    ConfusableGroup {
        literals: &["議", "義", "儀"],
        tip: "義 is the base (righteousness); 議 adds 言 (deliberate); 儀 adds 亻 (ceremony).",
    },
    ConfusableGroup {
        literals: &["官", "管", "館", "宮"],
        tip: "官 is base (official); 管 caps with ⺮ (pipe/manage); 館 adds 飠 (building); 宮 stacks 呂 under 宀 (palace).",
    },
    ConfusableGroup {
        literals: &["陪", "倍", "培", "賠"],
        tip: "All share 音/立+口 right: 阝(accompany), 亻(double), 土(cultivate), 貝(indemnify).",
    },
    ConfusableGroup {
        literals: &["採", "菜", "彩"],
        tip: "All contain 采: 扌 left (pick/adopt), 艹 top (vegetable), 彡 right (color).",
    },
    ConfusableGroup {
        literals: &["幕", "墓", "暮", "募"],
        tip: "All share 莫 on top: 巾(curtain), 土(grave), 日(dusk/live), 力(recruit).",
    },
    ConfusableGroup {
        literals: &["模", "膜", "漠"],
        tip: "All share 莫 on the right: 木(model), 月(membrane), 氵(desert/vague).",
    },
];

/// Returns deduplicated lookalike peers for `literal`, never including `literal` itself.
pub fn confusable_peers(literal: &str) -> Vec<&'static str> {
    let mut out = Vec::new();
    for group in CONFUSABLE_GROUPS {
        if group.literals.contains(&literal) {
            for &peer in group.literals {
                if peer != literal && !out.contains(&peer) {
                    out.push(peer);
                }
            }
        }
    }
    out
}

/// Returns a concise visual discrimination note for `literal`, if it belongs to a lookalike group.
pub fn confusable_tip(literal: &str) -> Option<String> {
    let mut tips = Vec::new();
    for group in CONFUSABLE_GROUPS {
        if group.literals.contains(&literal) && !tips.contains(&group.tip) {
            tips.push(group.tip);
        }
    }
    if tips.is_empty() {
        None
    } else {
        Some(tips.join(" "))
    }
}
