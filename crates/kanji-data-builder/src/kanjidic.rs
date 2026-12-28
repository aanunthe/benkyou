use flate2::read::GzDecoder;
use quick_xml::events::Event;
use quick_xml::Reader;
use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

#[derive(Debug, Default, Clone)]
pub struct KanjidicEntry {
    pub literal: char,
    pub radical_number: Option<u8>,
    pub grade: Option<u8>,
    pub stroke_count: u8,
    pub frequency: Option<u16>,
    pub onyomi: Vec<String>,
    pub kunyomi: Vec<String>,
    pub meanings: Vec<String>,
}

/// Streams `kanjidic2.xml.gz`. Takes ONLY the FIRST `<stroke_count>`, `rad_type="classical"`,
/// English `<meaning>` elements (no `m_lang`), and ignores obsolete `<jlpt>` (pre-2010 4-level).
pub fn parse_kanjidic2(path: &Path) -> Result<HashMap<char, KanjidicEntry>, String> {
    let file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let decoder = GzDecoder::new(BufReader::new(file));
    let mut reader = Reader::from_reader(BufReader::new(decoder));
    reader.config_mut().trim_text(true);

    let mut out = HashMap::with_capacity(14_000);
    let mut buf = Vec::with_capacity(4096);

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Field {
        None,
        Literal,
        RadClassical,
        Grade,
        StrokeCount,
        Freq,
        OnYomi,
        KunYomi,
        MeaningEn,
    }

    let mut in_char = false;
    let mut current = KanjidicEntry::default();
    let mut has_stroke_count = false;
    let mut field = Field::None;
    let mut text_buf = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                text_buf.clear();
                match e.local_name().as_ref() {
                    b"character" => {
                        in_char = true;
                        current = KanjidicEntry::default();
                        has_stroke_count = false;
                        field = Field::None;
                    }
                    b"literal" if in_char => field = Field::Literal,
                    b"rad_value" if in_char => {
                        let is_classical = e.attributes().flatten().any(|a| {
                            a.key.as_ref() == b"rad_type"
                                && a.unescape_value()
                                    .map(|v| v == "classical")
                                    .unwrap_or(false)
                        });
                        if is_classical {
                            field = Field::RadClassical;
                        }
                    }
                    b"grade" if in_char => field = Field::Grade,
                    b"stroke_count" if in_char && !has_stroke_count => field = Field::StrokeCount,
                    b"freq" if in_char => field = Field::Freq,
                    b"reading" if in_char => {
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"r_type" {
                                if let Ok(v) = attr.unescape_value() {
                                    match v.as_ref() {
                                        "ja_on" => field = Field::OnYomi,
                                        "ja_kun" => field = Field::KunYomi,
                                        _ => field = Field::None,
                                    }
                                }
                            }
                        }
                    }
                    b"meaning" if in_char => {
                        let has_lang = e
                            .attributes()
                            .flatten()
                            .any(|a| a.key.as_ref() == b"m_lang");
                        if !has_lang {
                            field = Field::MeaningEn;
                        }
                    }
                    _ => field = Field::None,
                }
            }
            Ok(Event::Text(t)) if field != Field::None => {
                if let Ok(s) = t.unescape() {
                    text_buf.push_str(&s);
                }
            }
            Ok(Event::End(e)) => {
                let name = e.local_name();
                if in_char {
                    match (name.as_ref(), field) {
                        (b"literal", Field::Literal) => {
                            if let Some(ch) = text_buf.chars().next() {
                                current.literal = ch;
                            }
                        }
                        (b"rad_value", Field::RadClassical) => {
                            current.radical_number = text_buf.trim().parse().ok();
                        }
                        (b"grade", Field::Grade) => {
                            current.grade = text_buf.trim().parse().ok();
                        }
                        (b"stroke_count", Field::StrokeCount) => {
                            if let Ok(sc) = text_buf.trim().parse::<u8>() {
                                current.stroke_count = sc;
                                has_stroke_count = true;
                            }
                        }
                        (b"freq", Field::Freq) => {
                            current.frequency = text_buf.trim().parse().ok();
                        }
                        (b"reading", Field::OnYomi) => {
                            let s = text_buf.trim();
                            if !s.is_empty() && !current.onyomi.iter().any(|x| x == s) {
                                current.onyomi.push(s.to_string());
                            }
                        }
                        (b"reading", Field::KunYomi) => {
                            let s = text_buf.trim();
                            if !s.is_empty() && !current.kunyomi.iter().any(|x| x == s) {
                                current.kunyomi.push(s.to_string());
                            }
                        }
                        (b"meaning", Field::MeaningEn) => {
                            let s = text_buf.trim();
                            if !s.is_empty() && current.meanings.len() < 6 {
                                current.meanings.push(s.to_string());
                            }
                        }
                        (b"character", _) => {
                            if current.literal != '\0' {
                                out.insert(current.literal, std::mem::take(&mut current));
                            }
                            in_char = false;
                        }
                        _ => {}
                    }
                }
                field = Field::None;
                text_buf.clear();
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("kanjidic2 XML error: {e}")),
            _ => {}
        }
        buf.clear();
    }

    Ok(out)
}
