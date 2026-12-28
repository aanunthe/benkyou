use kanji_core::JlptLevel;
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::Path;

#[derive(Debug, Deserialize)]
struct KanjiJsonEntry {
    jlpt_new: Option<u8>,
}

/// Loads Jonathan Waller's `jlpt_new` N5–N1 mapping from `davidluzgouveia/kanji-data/kanji.json`.
pub fn parse_jlpt_levels(path: &Path) -> Result<HashMap<char, JlptLevel>, String> {
    let raw = fs::read_to_string(path).map_err(|e| format!("read {}: {e}", path.display()))?;
    let map: HashMap<String, KanjiJsonEntry> =
        serde_json::from_str(&raw).map_err(|e| format!("parse kanji.json: {e}"))?;
    let mut out = HashMap::with_capacity(2300);
    for (k, v) in map {
        let Some(level_num) = v.jlpt_new else {
            continue;
        };
        let level = match level_num {
            5 => JlptLevel::N5,
            4 => JlptLevel::N4,
            3 => JlptLevel::N3,
            2 => JlptLevel::N2,
            1 => JlptLevel::N1,
            _ => continue,
        };
        if let Some(ch) = k.chars().next() {
            if k.chars().count() == 1 {
                out.insert(ch, level);
            }
        }
    }
    Ok(out)
}
