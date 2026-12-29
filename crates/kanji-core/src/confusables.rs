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
    // Additional Hiragana lookalikes (4)
    ConfusableGroup {
        literals: &["ち", "ら"],
        tip: "ち crosses the top horizontal bar vertically; ら starts with a separate top-left dot above the curve.",
    },
    ConfusableGroup {
        literals: &["こ", "に"],
        tip: "こ consists of two flat stacked strokes; に adds a vertical left stroke beside the pair.",
    },
    ConfusableGroup {
        literals: &["け", "は"],
        tip: "け ends its right stroke with a clean sweep left; は ends by looping tightly inward.",
    },
    ConfusableGroup {
        literals: &["す", "む"],
        tip: "す loops once then drops straight down; む continues across to curve up with a right dot.",
    },
    // Additional Katakana lookalikes (4)
    ConfusableGroup {
        literals: &["リ", "ル", "レ"],
        tip: "リ has two vertical strokes (right longer); ル sweeps left then kicks up-right; レ is one sharp L-hook.",
    },
    ConfusableGroup {
        literals: &["ラ", "ヲ"],
        tip: "ラ has a flat bar over a curved フ; ヲ has two parallel bars before sweeping down.",
    },
    ConfusableGroup {
        literals: &["ニ", "ミ"],
        tip: "ニ has two flat horizontal bars; ミ has three downward-tilted bars.",
    },
    ConfusableGroup {
        literals: &["ヒ", "セ"],
        tip: "ヒ starts with a horizontal tick crossing a vertical L-curve; セ crosses the curved vertical stroke twice.",
    },
    // Additional Kanji lookalikes N5-N1 (60)
    ConfusableGroup {
        literals: &["名", "各"],
        tip: "名 pairs 夕+口 (name); 各 pairs 夂+口 (each).",
    },
    ConfusableGroup {
        literals: &["今", "令", "冷"],
        tip: "今 closes smoothly beneath the roof; 令 adds a top dot and angular base; 冷 adds 冫 (cold).",
    },
    ConfusableGroup {
        literals: &["兄", "克", "児"],
        tip: "兄 stacks 口 on 儿; 克 adds 十 above 口; 児 puts 臼 above 儿.",
    },
    ConfusableGroup {
        literals: &["元", "完", "無"],
        tip: "元 is 二+儿 (origin); 完 caps 元 with 宀 (complete); 無 is a dense grid over 灬 (nothing).",
    },
    ConfusableGroup {
        literals: &["見", "貝", "現"],
        tip: "見 ends with curved legs 儿 (see); 貝 ends with splayed dots ハ (shell); 現 adds 王 left (appear).",
    },
    ConfusableGroup {
        literals: &["田", "由", "甲", "申"],
        tip: "Watch the center axis in 田: 由 pokes up, 甲 pokes down, 申 pokes both up and down.",
    },
    ConfusableGroup {
        literals: &["刀", "刃", "切"],
        tip: "刃 adds a dot on the blade of 刀; 切 pairs 七+刀 (cut).",
    },
    ConfusableGroup {
        literals: &["少", "小", "歩"],
        tip: "少 adds a diagonal slash to 小; 歩 stacks 止 over 少 (walk).",
    },
    ConfusableGroup {
        literals: &["母", "毎", "海", "梅"],
        tip: "毎 caps 母 with a slanted top stroke; 海 adds 氵 (sea); 梅 adds 木 (plum).",
    },
    ConfusableGroup {
        literals: &["青", "責", "積", "績"],
        tip: "責 pairs 主+貝 (blame); 積 adds 禾 (accumulate); 績 adds 糸 (achievement).",
    },
    ConfusableGroup {
        literals: &["浅", "残", "銭", "践"],
        tip: "All carry 戋 on the right: 氵(shallow), 歹(remain), 金(money), 足(tread/practice).",
    },
    ConfusableGroup {
        literals: &["反", "坂", "板", "販", "版"],
        tip: "All share 反: 土(slope), 木(board), 貝(sell), 片(print edition).",
    },
    ConfusableGroup {
        literals: &["包", "抱", "泡", "砲"],
        tip: "包 is the base (wrap): 扌(embrace), 氵(bubble), 石(cannon).",
    },
    ConfusableGroup {
        literals: &["皮", "彼", "波", "破", "被"],
        tip: "All share 皮: 彳(he), 氵(wave), 石(break), 衤(be covered/suffer).",
    },
    ConfusableGroup {
        literals: &["良", "浪", "朗", "娘"],
        tip: "良 is the base (good): 氵(wander/wave), 月 right (bright/cheerful), 女(daughter).",
    },
    ConfusableGroup {
        literals: &["肖", "消", "削", "硝"],
        tip: "All share 肖: 氵(erase), 刂 right (shave), 石(saltpeter/glass).",
    },
    ConfusableGroup {
        literals: &["主", "住", "注", "柱", "駐"],
        tip: "All share 主: 亻(reside), 氵(pour/note), 木(pillar), 馬(park/station).",
    },
    ConfusableGroup {
        literals: &["可", "河", "何", "荷"],
        tip: "可 is the base: 氵(river), 亻(what), 艹 top(luggage/load).",
    },
    ConfusableGroup {
        literals: &["古", "固", "個", "故"],
        tip: "古 is the base (old): 囗 enclosure(firm), 亻+固(individual), 攵 right(reason/old).",
    },
    ConfusableGroup {
        literals: &["交", "校", "効", "絞"],
        tip: "交 is base (mix/exchange): 木(school), 力 right(effect), 糸(wring/narrow).",
    },
    ConfusableGroup {
        literals: &["工", "功", "攻", "紅"],
        tip: "工 is base (craft): 力 right(merit), 攵 right(attack), 糸(crimson).",
    },
    ConfusableGroup {
        literals: &["分", "粉", "紛", "雰"],
        tip: "分 is base (divide): 米(flour/powder), 糸(confuse/tangle), 雨 top(atmosphere).",
    },
    ConfusableGroup {
        literals: &["者", "都", "暑", "署", "著"],
        tip: "者 is base: 阝 right(capital), 日 top(hot), 罒 top(office/signature), 艹 top(author/notable).",
    },
    ConfusableGroup {
        literals: &["方", "防", "訪", "妨", "放"],
        tip: "方 is base: 阝 left(prevent), 言(visit), 女(obstruct), 攵 right(release).",
    },
    ConfusableGroup {
        literals: &["亡", "忘", "忙", "望", "盲"],
        tip: "亡 is base (lose/perish): 心 bottom(forget), 忄 left(busy), 月+王(hope/gaze), 目 bottom(blind).",
    },
    ConfusableGroup {
        literals: &["兆", "挑", "逃", "桃", "跳"],
        tip: "兆 is base (omen): 扌(challenge), 辶(escape), 木(peach), 足(jump).",
    },
    ConfusableGroup {
        literals: &["専", "伝", "転", "博"],
        tip: "専 (solely) swaps upper parts inside 伝(亻+云 transmit), 転(車+云 revolve), 博(十+尃 wide/doctor).",
    },
    ConfusableGroup {
        literals: &["換", "喚", "緩"],
        tip: "Check left radical: 扌(exchange), 口(call/summon), 糸+爰(slacken/gentle).",
    },
    ConfusableGroup {
        literals: &["候", "侯", "伺"],
        tip: "候 adds the short vertical stroke inside 亻+丨+... (weather/candidate); 侯 omits it (lord); 伺 uses 司 (visit/ask).",
    },
    ConfusableGroup {
        literals: &["折", "析", "哲", "逝"],
        tip: "折 pairs 扌+斤 (fold/break); 析 pairs 木+斤 (analyze); 哲 puts 口 under 折 (philosophy); 逝 adds 辶 (pass away).",
    },
    ConfusableGroup {
        literals: &["検", "険", "験", "剣"],
        tip: "All share 僉: 木(inspect), 阝 left(steep/danger), 馬(test/experience), 刂 right(sword).",
    },
    ConfusableGroup {
        literals: &["燥", "操", "繰", "藻"],
        tip: "Check left/top radical: 火+喿(dry), 扌+喿(operate), 糸+喿(reel/repeat), 艹+澡(algae).",
    },
    ConfusableGroup {
        literals: &["博", "縛", "薄", "簿"],
        tip: "博=十+尃(broad), 縛=糸+尃(bind), 薄=艹+溥(thin/dilute), 簿=⺮+溥(register/ledger).",
    },
    ConfusableGroup {
        literals: &["既", "概", "慨"],
        tip: "既 stands alone (already); 概 adds 木 (outline/roughly); 慨 adds 忄 (lament/feel deeply).",
    },
    ConfusableGroup {
        literals: &["徹", "撤", "散"],
        tip: "徹 uses 彳+育+攵 (thorough); 撤 uses 扌+育+攵 (withdraw); 散 uses 艹/月+攵 (scatter).",
    },
    ConfusableGroup {
        literals: &["崇", "宗", "祭"],
        tip: "宗 puts 示 under 宀 (sect/religion); 崇 adds 山 on top (revere); 祭 puts 月+又 over 示 (festival).",
    },
    ConfusableGroup {
        literals: &["網", "綱", "鋼"],
        tip: "Check radical: 糸+罔(net), 糸+岡(rope/guideline), 金+岡(steel).",
    },
    ConfusableGroup {
        literals: &["譲", "醸", "壌"],
        tip: "All share 襄: 言(yield/transfer), 酉(brew), 土(soil).",
    },
    ConfusableGroup {
        literals: &["慢", "漫", "緩"],
        tip: "慢=忄+曼(arrogant/slow); 漫=氵+曼(aimless/comic); 緩=糸+爰(loose/gradual).",
    },
    ConfusableGroup {
        literals: &["暦", "歴"],
        tip: "Both sit under 厂 with 林 above — 暦 has 日 below (calendar), 歴 has 止 below (history).",
    },
    ConfusableGroup {
        literals: &["獲", "穫"],
        tip: "獲 uses 犭 (capture/acquire); 穫 uses 禾 (harvest grain).",
    },
    ConfusableGroup {
        literals: &["揺", "遥", "謡"],
        tip: "All share 䍃: 扌(shake), 辶(far/distant), 言(chant/noh song).",
    },
    ConfusableGroup {
        literals: &["掘", "堀", "屈"],
        tip: "屈 is the base (bend/yield); 掘 adds 扌 (dig); 堀 adds 土 (moat/ditch).",
    },
    ConfusableGroup {
        literals: &["贈", "増", "憎", "層"],
        tip: "All share 曽: 貝(gift), 土(increase), 忄(hate), 尸 wrapper(layer/floor).",
    },
    ConfusableGroup {
        literals: &["幅", "福", "副", "複"],
        tip: "All share 畐: 巾(width), 礻(blessing), 刂 right(vice/sub), 衤(duplicate/compound).",
    },
    ConfusableGroup {
        literals: &["設", "没", "投", "役"],
        tip: "All end with 殳: 言(establish), 氵(sink/die), 扌(throw), 彳(duty/role).",
    },
    ConfusableGroup {
        literals: &["紀", "記", "起", "忌"],
        tip: "All carry 己: 糸(era/account), 言(record), 走(rise/wake), 心 bottom(taboo/mourning).",
    },
    ConfusableGroup {
        literals: &["招", "昭", "照", "沼"],
        tip: "All share 召: 扌(invite/beckon), 日(bright/Showa), 昭+灬(illuminate), 氵(swamp/marsh).",
    },
    ConfusableGroup {
        literals: &["判", "半", "伴", "畔"],
        tip: "半 is base (half): 刂 right(judge), 亻 left(accompany), 田 left(ridge/shore).",
    },
    ConfusableGroup {
        literals: &["原", "願", "源"],
        tip: "原 is base (field/origin): 頁 right(wish/request), 氵 left(source).",
    },
    ConfusableGroup {
        literals: &["達", "違", "偉", "衛"],
        tip: "達 uses 辶+幸; 違 uses 辶+韋(differ); 偉 uses 亻+韋(great); 衛 uses 行+韋(guard).",
    },
    ConfusableGroup {
        literals: &["講", "構", "購", "溝"],
        tip: "All share 冓: 言(lecture), 木(construct), 貝(purchase), 氵(groove/ditch).",
    },
    ConfusableGroup {
        literals: &["値", "置", "植", "殖"],
        tip: "All share 直: 亻(price/value), 罒 top(place/put), 木(plant), 歹(multiply/breed).",
    },
    ConfusableGroup {
        literals: &["職", "識", "織"],
        tip: "All share 音+戈: 耳(job/post), 言(knowledge/discern), 糸(weave).",
    },
    ConfusableGroup {
        literals: &["抜", "扱", "吸", "級"],
        tip: "扱=扌+及(handle), 吸=口+及(inhale), 級=糸+及(rank/grade), 抜=扌+友(extract).",
    },
    ConfusableGroup {
        literals: &["券", "巻", "圏", "拳"],
        tip: "Bottom stroke decides: 刀(ticket), 己(roll/volume), 囗+己(sphere/zone), 手(fist).",
    },
    ConfusableGroup {
        literals: &["療", "僚", "寮"],
        tip: "All share 尞: 疒(medical care), 亻(colleague), 宀(dormitory).",
    },
    ConfusableGroup {
        literals: &["競", "鏡", "境"],
        tip: "競 doubles 兄/立 (compete); 鏡 pairs 金+竟 (mirror); 境 pairs 土+竟 (border/region).",
    },
    ConfusableGroup {
        literals: &["潔", "結", "詰"],
        tip: "潔=氵+丰/刀+糸(pure/clean); 結=糸+吉(tie/conclude); 詰=言+吉(pack/press).",
    },
    ConfusableGroup {
        literals: &["済", "斉", "剤", "斎"],
        tip: "斉 is base (even/uniform); 氵(settle/done); 刂 right(medicine/agent); 示 inside(study/purify).",
    },
    // Wave 7 N3-N1 lookalike groups (64)
    ConfusableGroup {
        literals: &["相", "箱", "想", "霜"],
        tip: "相 (mutual) is the base: ⺮ top(box), 心 bottom(thought), 雨 top(frost).",
    },
    ConfusableGroup {
        literals: &["受", "授", "愛", "憂"],
        tip: "受=爪+冖+又(receive); 授 adds 扌(grant); 愛 adds 心+夂(love); 憂 adds 頁-like top+心(grief).",
    },
    ConfusableGroup {
        literals: &["段", "断", "鍛", "団"],
        tip: "段 pairs ⺁+殳(step); 断 pairs 継-left+斤(sever); 鍛 pairs 金+段(forge); 団 puts 寸 inside 囗(group).",
    },
    ConfusableGroup {
        literals: &["付", "府", "符", "腐"],
        tip: "付 (attach) is base: 广(prefecture/office), ⺮(tally/symbol), 府+肉(rot/tofu).",
    },
    ConfusableGroup {
        literals: &["非", "悲", "俳", "排", "輩"],
        tip: "All share 非: 心 bottom(sad), 亻(haiku/actor), 扌(exclude), 車 bottom(fellow/senior).",
    },
    ConfusableGroup {
        literals: &["失", "矢", "知", "秩"],
        tip: "矢 stops at top bar (arrow); 失 pokes above top bar (lose); 知=矢+口(know); 秩=禾+失(order/rank).",
    },
    ConfusableGroup {
        literals: &["領", "鈴", "齢", "零"],
        tip: "All share 令: 頁(territory/collar), 金(bell), 歯(age), 雨 top(zero).",
    },
    ConfusableGroup {
        literals: &["共", "供", "洪", "恭"],
        tip: "共 (together) is base: 亻(supply/offer), 氵(flood), 心-like bottom ⺗(reverent).",
    },
    ConfusableGroup {
        literals: &["登", "澄", "灯", "証"],
        tip: "登 pairs 癶+豆(climb); 澄 adds 氵(clear); 灯 pairs 火+丁(lamp); 証 pairs 言+正(proof).",
    },
    ConfusableGroup {
        literals: &["油", "抽", "宙", "届"],
        tip: "由 pokes up inside 油(氵 oil), 抽(扌 draw out), 宙(宀 cosmos); 届 puts 由 inside 尸(deliver).",
    },
    ConfusableGroup {
        literals: &["伸", "神", "紳", "押"],
        tip: "申 pokes up & down: 伸(亻 stretch), 神(礻 deity), 紳(糸 gentleman); 押 uses 甲 inside 扌(push).",
    },
    ConfusableGroup {
        literals: &["占", "点", "店", "粘"],
        tip: "占 (occupy/fortune) is base: 灬(point/dot), 广(shop), 米(sticky).",
    },
    ConfusableGroup {
        literals: &["票", "標", "漂"],
        tip: "票 (ballot/ticket) is base: 木(mark/standard), 氵(drift/float).",
    },
    ConfusableGroup {
        literals: &["宣", "垣", "恒"],
        tip: "亘 sits beneath 宀 in 宣(proclaim), beside 土 in 垣(fence), and beside 忄 in 恒(constant).",
    },
    ConfusableGroup {
        literals: &["査", "昼", "但", "担"],
        tip: "Check frame around 日/旦: 査(木+且 inspect), 昼(尺+旦 noon), 但(亻+旦 however), 担(扌+旦 carry).",
    },
    ConfusableGroup {
        literals: &["単", "弾", "禅", "戦"],
        tip: "All share 単: alone(single), 弓(bullet/bounce), 礻(Zen), 戈 right(battle).",
    },
    ConfusableGroup {
        literals: &["発", "廃", "登"],
        tip: "発 uses 癶 over 𠄎 (depart/emit); 廃 puts 発 under 广 (abolish); 登 uses 癶 over 豆 (ascend).",
    },
    ConfusableGroup {
        literals: &["復", "腹", "覆", "履"],
        tip: "复 appears in 復(彳 restore), 腹(月 belly), 覆(覀+彳 cover/overturn); 履 puts 彳+復 under 尸(wear shoes).",
    },
    ConfusableGroup {
        literals: &["従", "縦", "徒", "途"],
        tip: "従(彳 follow), 縦(糸 vertical), 徒(彳+走 follower/pupil), 途(辶+余 route).",
    },
    ConfusableGroup {
        literals: &["須", "順", "煩", "頒"],
        tip: "All end in 頁: 彡(necessary), 川(order), 火(trouble/annoy), 分(distribute).",
    },
    ConfusableGroup {
        literals: &["揚", "場", "湯", "腸", "陽"],
        tip: "All share 昜 right: 扌(raise), 土(place), 氵(hot water), 月(intestine), 阝(sun).",
    },
    ConfusableGroup {
        literals: &["評", "坪", "平"],
        tip: "平 (flat/even) is base: 言(evaluate), 土(tsubo area unit).",
    },
    ConfusableGroup {
        literals: &["維", "唯", "推", "誰", "堆"],
        tip: "All share 隹: 糸(maintain), 口(solely), 扌(infer/push), 言(who), 土(heap/pile).",
    },
    ConfusableGroup {
        literals: &["協", "脅", "脇"],
        tip: "All hold three 力: 十 left(cooperate), 月 below(threaten), 月 left(side/armpit).",
    },
    ConfusableGroup {
        literals: &["拡", "鉱", "広"],
        tip: "広 stands open (wide); 拡 pairs 扌+広(expand); 鉱 pairs 金+広(mineral/ore).",
    },
    ConfusableGroup {
        literals: &["紹", "超", "越", "趣"],
        tip: "走 wraps right components: 超(召 surpass), 越(戉 cross over), 趣(取 gist/taste); 紹 uses 糸+召(introduce).",
    },
    ConfusableGroup {
        literals: &["誘", "透", "秀"],
        tip: "秀 (excel) is base: 透 adds 辶(transparent); 誘 pairs 言+秀(invite/lure).",
    },
    ConfusableGroup {
        literals: &["契", "喫"],
        tip: "契 pairs 丰+刀 over 大(contract/pledge); 喫 adds 口 left(smoke/drink/tea).",
    },
    ConfusableGroup {
        literals: &["偶", "遇", "隅", "愚"],
        tip: "All share 禺: 亻(even/chance), 辶(treat/meet), 阝 left(corner), 心 bottom(foolish).",
    },
    ConfusableGroup {
        literals: &["偏", "編", "遍"],
        tip: "All share 扁: 亻(bias/lean), 糸(compile/knit), 辶(everywhere/times).",
    },
    ConfusableGroup {
        literals: &["偵", "訂", "頂", "項"],
        tip: "丁 appears in 訂(言 revise), 頂(頁 peak/receive humbly); 偵 uses 亻+貞(spy); 項 pairs 工+頁(item/clause).",
    },
    ConfusableGroup {
        literals: &["傍", "坊", "紡", "房"],
        tip: "傍=亻+旁(beside); 坊=土+方(monk/boy); 紡=糸+方(spin yarn); 房=戸+方(chamber/bunch).",
    },
    ConfusableGroup {
        literals: &["較", "郊", "校", "絞"],
        tip: "All share 交: 車(compare), 阝 right(suburbs), 木(school), 糸(wring).",
    },
    ConfusableGroup {
        literals: &["墜", "隊", "遂", "堕"],
        tip: "隊=阝+豕(squad), 遂=辶+豕(accomplish), 墜=隊+土(crash/fall), 堕=阝+有/土(degenerate).",
    },
    ConfusableGroup {
        literals: &["懇", "墾", "痕", "恨"],
        tip: "All hold 艮: 心 below+豸(earnest), 土 below+豸(reclaim land), 疒(scar/trace), 忄(resent).",
    },
    ConfusableGroup {
        literals: &["彫", "調", "周", "週"],
        tip: "周 (perimeter) is base: 彡(carve), 言(tune/investigate), 辶(week).",
    },
    ConfusableGroup {
        literals: &["惨", "参", "修", "診"],
        tip: "彡 appears in 参(attend), 惨(忄 miserable), 修(亻+攸 repair/cultivate), 診(言 examine medically).",
    },
    ConfusableGroup {
        literals: &["拍", "泊", "迫", "伯"],
        tip: "All carry 白: 扌(clap/beat), 氵(stay overnight), 辶(press/approach), 亻(uncle/count).",
    },
    ConfusableGroup {
        literals: &["措", "借", "錯", "惜", "昔"],
        tip: "昔 (old days) is base: 扌(measure/set), 亻(borrow), 金(mistake/mix), 忄(regret/spare).",
    },
    ConfusableGroup {
        literals: &["批", "比", "皆", "混"],
        tip: "比 (compare) appears inside 批(扌 criticize), 皆(白 below all), and 混(氵+昆 mix).",
    },
    ConfusableGroup {
        literals: &["拒", "距", "巨", "臣"],
        tip: "巨 (giant) is base: 扌(refuse), 足(distance); 臣 looks similar but has extra inner strokes (retainer/minister).",
    },
    ConfusableGroup {
        literals: &["摘", "適", "滴", "敵"],
        tip: "All carry 商-like base 啇: 扌(pluck/cite), 辶(suitable), 氵(drop), 攵(enemy).",
    },
    ConfusableGroup {
        literals: &["揮", "輝", "軍", "運"],
        tip: "軍 (army) is base: 扌(brandish/wield), 光 left(shine), 辶(carry/luck).",
    },
    ConfusableGroup {
        literals: &["捕", "補", "舗", "浦"],
        tip: "All share 甫: 扌(catch), 衤(supplement), 舎-like left(shop/pave), 氵(inlet/bay).",
    },
    ConfusableGroup {
        literals: &["擬", "疑", "凝", "痴"],
        tip: "疑 (doubt) is base: 扌(imitate/mock), 冫(congeal/focus); 痴 puts 知 inside 疒(foolish).",
    },
    ConfusableGroup {
        literals: &["枠", "粋", "砕", "酔"],
        tip: "卒/卆 appears right in 粋(米 pure), 砕(石 smash), 酔(酉 drunk); 枠 pairs 木+九+十(frame).",
    },
    ConfusableGroup {
        literals: &["枢", "殴", "欧", "駆"],
        tip: "All carry 区 left: 木(pivot/hinge), 殳(strike), 欠(Europe), 馬(drive/gallop).",
    },
    ConfusableGroup {
        literals: &["核", "刻", "該"],
        tip: "All share 亥: 木(core/nucleus), 刂 right(carve/time), 言(applicable).",
    },
    ConfusableGroup {
        literals: &["欄", "簡", "閑", "潤"],
        tip: "門 appears in 欄(木 column/field), 簡(⺮ simple), 閑(木 quiet/idle), 潤(氵+王 moist/enrich).",
    },
    ConfusableGroup {
        literals: &["濯", "躍", "曜"],
        tip: "All share 翟 right: 氵(rinse/wash), 足(leap), 日(day of week).",
    },
    ConfusableGroup {
        literals: &["稿", "高", "豪"],
        tip: "高 (tall) is base: 稿 adds 禾(draft/manuscript); 豪 adds 豕 below(grand/powerful).",
    },
    ConfusableGroup {
        literals: &["穏", "隠"],
        tip: "穏 pairs 禾+急(calm/steady); 隠 pairs 阝+急(hide/conceal).",
    },
    ConfusableGroup {
        literals: &["窮", "究", "空", "突"],
        tip: "All sit under 穴 (cave): 九(research), 工(empty/sky), 大/犬(thrust/sudden), 身+弓(extreme/impoverished).",
    },
    ConfusableGroup {
        literals: &["綿", "錦", "線", "泉"],
        tip: "泉 (spring) gives 線(糸 line); 白+巾 gives 綿(糸 cotton) and 錦(金 brocade).",
    },
    ConfusableGroup {
        literals: &["縮", "宿", "粛"],
        tip: "宿 (lodging) puts 亻+百 under 宀; 縮 adds 糸 left(shrink); 粛 has a symmetric grid(solemn).",
    },
    ConfusableGroup {
        literals: &["援", "暖", "緩"],
        tip: "All share 爰 right: 扌(assist), 日(warm), 糸(loose/gentle).",
    },
    ConfusableGroup {
        literals: &["既", "即", "節", "郷"],
        tip: "Check the right side of 艮/良: 即(卩 immediate), 節(⺮+即 section/season), 郷(home town), 既(already).",
    },
    ConfusableGroup {
        literals: &["訴", "斥", "所"],
        tip: "斤 appears in 所(戸 place), 斥(dot inside reject), and 訴(言+斥 sue/appeal).",
    },
    ConfusableGroup {
        literals: &["険", "倹", "謙", "嫌"],
        tip: "All hold 僉/兼 right: 阝(steep/risky), 亻(frugal), 言(humble), 女(dislike).",
    },
    ConfusableGroup {
        literals: &["添", "慕", "幕"],
        tip: "Check bottom of 大/莫: 添(氵+忝 append), 慕(莫+⺗ long for), 幕(莫+巾 curtain).",
    },
    ConfusableGroup {
        literals: &["滞", "帯", "締", "帝"],
        tip: "帝 (emperor) forms 締(糸 tighten); 帯 (sash/belt) adds 氵 in 滞(stagnate/delay).",
    },
    ConfusableGroup {
        literals: &["偽", "為", "儀", "犠"],
        tip: "為 (act/sake) adds 亻 in 偽(fake); 義 adds 亻 in 儀(ceremony) and 牛 in 犠(sacrifice).",
    },
    ConfusableGroup {
        literals: &["励", "厳", "圧", "厚"],
        tip: "All tuck parts under 厂: 励(+万/力 encourage), 厳(strict), 圧(土 press), 厚(日+子 thick).",
    },
    ConfusableGroup {
        literals: &["聴", "庁", "徳", "得"],
        tip: "聴(耳+心 listen), 庁(广+丁 agency/hall), 徳(彳+十+四+心 virtue), 得(彳+日+寸 obtain).",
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
