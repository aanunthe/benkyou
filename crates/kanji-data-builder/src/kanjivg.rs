use flate2::read::GzDecoder;
use kanji_core::{QuantizedCubic, StrokeData};
use kurbo::{BezPath, PathEl};
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::{BTreeSet, HashMap};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

#[derive(Debug, Default)]
pub struct KvgGlyph {
    pub strokes: Vec<StrokeData>,
    pub components: Vec<String>,
    pub radical_char: Option<String>,
}

/// Streams `kanjivg.xml.gz` via `quick-xml`, keys every entry by Unicode scalar char
/// parsed from `kvg:kanji_XXXXX`, and converts every SVG `d` path to quantized cubic Beziers.
pub fn parse_kanjivg(path: &Path) -> Result<HashMap<char, KvgGlyph>, String> {
    let file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let decoder = GzDecoder::new(BufReader::new(file));
    let mut reader = Reader::from_reader(BufReader::new(decoder));
    reader.config_mut().trim_text(true);

    let mut out = HashMap::with_capacity(7000);
    let mut buf = Vec::with_capacity(4096);

    let mut current_char: Option<char> = None;
    let mut current_glyph = KvgGlyph::default();
    let mut current_components = BTreeSet::new();
    let mut root_depth = 0usize;
    let mut g_depth = 0usize;

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                let name = e.local_name();
                if name.as_ref() == b"kanji" {
                    current_char = None;
                    current_glyph = KvgGlyph::default();
                    current_components.clear();
                    g_depth = 0;
                    root_depth = 0;
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"id" {
                            if let Ok(val) = attr.unescape_value() {
                                current_char = parse_kvg_hex_char(&val);
                            }
                        }
                    }
                } else if name.as_ref() == b"g" && current_char.is_some() {
                    g_depth += 1;
                    let mut elem: Option<String> = None;
                    let mut is_radical = false;
                    for attr in e.attributes().flatten() {
                        match attr.key.as_ref() {
                            b"kvg:element" => {
                                if let Ok(v) = attr.unescape_value() {
                                    let s = v.into_owned();
                                    if !s.is_empty() {
                                        elem = Some(s);
                                    }
                                }
                            }
                            b"kvg:radical" => {
                                if let Ok(v) = attr.unescape_value() {
                                    if v.contains("general") || v.contains("tradit") {
                                        is_radical = true;
                                    }
                                }
                            }
                            _ => {}
                        }
                    }
                    if g_depth == 1 {
                        root_depth = 1;
                    }
                    if let Some(ch_str) = elem {
                        if is_radical && current_glyph.radical_char.is_none() {
                            current_glyph.radical_char = Some(ch_str.clone());
                        }
                        if g_depth > root_depth {
                            let is_self = current_char
                                .map(|c| c.to_string() == ch_str)
                                .unwrap_or(false);
                            if !is_self {
                                current_components.insert(ch_str);
                            }
                        }
                    }
                } else if name.as_ref() == b"path" && current_char.is_some() {
                    handle_path_attrs(&e, &mut current_glyph.strokes);
                }
            }
            Ok(Event::Empty(e)) => {
                let name = e.local_name();
                if name.as_ref() == b"path" && current_char.is_some() {
                    handle_path_attrs(&e, &mut current_glyph.strokes);
                } else if name.as_ref() == b"g" && current_char.is_some() {
                    for attr in e.attributes().flatten() {
                        if attr.key.as_ref() == b"kvg:element" {
                            if let Ok(v) = attr.unescape_value() {
                                let s = v.into_owned();
                                let is_self = current_char
                                    .map(|c| c.to_string() == s)
                                    .unwrap_or(false);
                                if !s.is_empty() && !is_self {
                                    current_components.insert(s);
                                }
                            }
                        }
                    }
                }
            }
            Ok(Event::End(e)) => {
                let name = e.local_name();
                if name.as_ref() == b"g" && g_depth > 0 {
                    g_depth -= 1;
                } else if name.as_ref() == b"kanji" {
                    if let Some(ch) = current_char.take() {
                        if !current_glyph.strokes.is_empty() {
                            current_glyph.components = current_components.iter().cloned().collect();
                            out.insert(ch, std::mem::take(&mut current_glyph));
                        }
                    }
                }
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("kanjivg XML error: {e}")),
            _ => {}
        }
        buf.clear();
    }

    Ok(out)
}

fn handle_path_attrs(e: &quick_xml::events::BytesStart<'_>, strokes: &mut Vec<StrokeData>) {
    let mut d_attr: Option<String> = None;
    let mut stroke_type: Option<String> = None;
    for attr in e.attributes().flatten() {
        match attr.key.as_ref() {
            b"d" => {
                if let Ok(v) = attr.unescape_value() {
                    d_attr = Some(v.into_owned());
                }
            }
            b"kvg:type" => {
                if let Ok(v) = attr.unescape_value() {
                    let s = v.into_owned();
                    if !s.is_empty() {
                        stroke_type = Some(s);
                    }
                }
            }
            _ => {}
        }
    }
    if let Some(d) = d_attr {
        if let Some(stroke) = svg_path_to_stroke(&d, stroke_type) {
            strokes.push(stroke);
        }
    }
}

fn parse_kvg_hex_char(id: &str) -> Option<char> {
    // Expected format: "kvg:kanji_04e00" or "kvg:03042"
    let suffix = id.rsplit('_').next().unwrap_or(id);
    let hex = suffix.strip_prefix("kvg:").unwrap_or(suffix);
    if !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let cp = u32::from_str_radix(hex, 16).ok()?;
    char::from_u32(cp)
}

fn svg_path_to_stroke(d: &str, stroke_type: Option<String>) -> Option<StrokeData> {
    let bez = BezPath::from_svg(d).ok()?;
    let mut segments = Vec::new();
    let mut cur = [0.0f64, 0.0f64];
    let mut start_pt: Option<[f64; 2]> = None;

    for el in bez.elements() {
        match *el {
            PathEl::MoveTo(p) => {
                let next = [p.x, p.y];
                if start_pt.is_none() {
                    start_pt = Some(next);
                }
                cur = next;
            }
            PathEl::LineTo(p) => {
                let end = [p.x, p.y];
                let p1 = [cur[0] + (end[0] - cur[0]) / 3.0, cur[1] + (end[1] - cur[1]) / 3.0];
                let p2 = [
                    cur[0] + (end[0] - cur[0]) * 2.0 / 3.0,
                    cur[1] + (end[1] - cur[1]) * 2.0 / 3.0,
                ];
                segments.push(QuantizedCubic::from_svg_coords(cur, p1, p2, end));
                cur = end;
            }
            PathEl::QuadTo(p1, p2) => {
                // Exact degree elevation from quadratic to cubic Bezier.
                let c1 = [
                    cur[0] + (2.0 / 3.0) * (p1.x - cur[0]),
                    cur[1] + (2.0 / 3.0) * (p1.y - cur[1]),
                ];
                let c2 = [
                    p2.x + (2.0 / 3.0) * (p1.x - p2.x),
                    p2.y + (2.0 / 3.0) * (p1.y - p2.y),
                ];
                let end = [p2.x, p2.y];
                segments.push(QuantizedCubic::from_svg_coords(cur, c1, c2, end));
                cur = end;
            }
            PathEl::CurveTo(p1, p2, p3) => {
                let end = [p3.x, p3.y];
                segments.push(QuantizedCubic::from_svg_coords(
                    cur,
                    [p1.x, p1.y],
                    [p2.x, p2.y],
                    end,
                ));
                cur = end;
            }
            PathEl::ClosePath => {
                if let Some(st) = start_pt {
                    let dx = st[0] - cur[0];
                    let dy = st[1] - cur[1];
                    if dx * dx + dy * dy > 1e-4 {
                        let p1 = [cur[0] + dx / 3.0, cur[1] + dy / 3.0];
                        let p2 = [cur[0] + dx * 2.0 / 3.0, cur[1] + dy * 2.0 / 3.0];
                        segments.push(QuantizedCubic::from_svg_coords(cur, p1, p2, st));
                        cur = st;
                    }
                }
            }
        }
    }

    if segments.is_empty() {
        return None;
    }
    let start_hint = segments[0].p0;
    Some(StrokeData {
        segments,
        stroke_type,
        start_hint,
    })
}

/// Generates synthetic canonical dakuten `゛` mark strokes in the standard 109x109 box
/// (used for teaching the standalone dakuten stroke mark and as a voiced kana fallback).
pub fn dakuten_mark_strokes() -> Vec<StrokeData> {
    vec![
        svg_path_to_stroke("M 42,36 C 46,43 50,51 52,58", Some("㇔".into())).unwrap(),
        svg_path_to_stroke("M 62,30 C 66,37 70,45 73,52", Some("㇔".into())).unwrap(),
    ]
}

/// Generates a synthetic canonical handakuten `゜` small circle stroke in the 109x109 box.
pub fn handakuten_mark_strokes() -> Vec<StrokeData> {
    vec![svg_path_to_stroke(
        "M 54,28 C 43,28 36,36 36,46 C 36,56 43,64 54,64 C 65,64 72,56 72,46 C 72,36 65,28 54,28",
        None,
    )
    .unwrap()]
}

/// Maps classical Kangxi radical number (1..=214) to its canonical glyph char for clean display.
pub fn kangxi_radical_char(num: u8) -> Option<&'static str> {
    const RADICALS: [&str; 214] = [
        "一","丨","丶","丿","乙","亅","二","亠","人","儿","入","八","冂","冖","冫","几","凵","刀","力","勹",
        "匕","匚","匸","十","卜","卩","厂","厶","又","口","囗","土","士","夂","夊","夕","大","女","子","宀",
        "寸","小","尢","尸","屮","山","巛","工","己","巾","干","幺","广","廴","廾","弋","弓","彐","彡","彳",
        "心","戈","戶","手","支","攴","文","斗","斤","方","无","日","曰","月","木","欠","止","歹","殳","毋",
        "比","毛","氏","气","水","火","爪","父","爻","爿","片","牙","牛","犬","玄","玉","瓜","瓦","甘","生",
        "用","田","疋","疒","癶","白","皮","皿","目","矛","矢","石","示","禸","禾","穴","立","竹","米","糸",
        "缶","网","羊","羽","老","而","耒","耳","聿","肉","臣","自","至","臼","舌","舛","舟","艮","色","艸",
        "虍","虫","血","行","衣","襾","見","角","言","谷","豆","豕","豸","貝","赤","走","足","身","車","辛",
        "辰","辵","邑","酉","采","里","金","長","門","阜","隶","隹","雨","靑","非","面","革","韋","韭","音",
        "頁","風","飛","食","首","香","馬","骨","高","髟","鬥","鬯","鬲","鬼","魚","鳥","鹵","鹿","麥","麻",
        "黃","黍","黑","黹","黽","鼎","鼓","鼠","鼻","齊","齒","龍","龜","龠",
    ];
    if (1..=214).contains(&num) {
        Some(RADICALS[(num - 1) as usize])
    } else {
        None
    }
}
