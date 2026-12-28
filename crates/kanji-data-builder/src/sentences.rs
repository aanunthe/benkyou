use flate2::read::GzDecoder;
use kanji_core::{ContextualSentence, JlptLevel, SentenceToken};
use quick_xml::events::Event;
use quick_xml::Reader;
use serde::Deserialize;
use std::collections::{HashMap, HashSet};
use std::fs::File;
use std::io::{BufReader, Read};
use std::path::Path;
use tar::Archive;

#[derive(Debug, Clone)]
pub struct LexEntry {
    pub reading: String,
    pub gloss: String,
    pub priority_rank: u8,
}

#[derive(Debug, Clone)]
struct RawExample {
    jp: String,
    en: String,
    ex_text: String,
    target_reading: String,
    target_gloss: String,
    common: bool,
}

#[derive(Debug, Deserialize)]
struct FuriganaRecord {
    text: String,
    reading: String,
}

pub struct SentenceCorpus {
    /// Offline JP surface -> best reading + concise English gloss for tap-any-word lookup.
    pub lexicon: HashMap<String, LexEntry>,
    /// Map kanji char -> candidate example sentences from `JMdict_e_examp.gz`.
    examples_by_kanji: HashMap<char, Vec<usize>>,
    examples: Vec<RawExample>,
    /// Fallback common compounds keyed by kanji char for rare N1 entries with < 2 sentences.
    compounds_by_kanji: HashMap<char, Vec<(String, LexEntry)>>,
}

fn is_kanji(c: char) -> bool {
    ('\u{4E00}'..='\u{9FFF}').contains(&c) || ('\u{3400}'..='\u{4DBF}').contains(&c)
}

fn is_hiragana(c: char) -> bool {
    ('\u{3041}'..='\u{3096}').contains(&c)
}

fn is_katakana(c: char) -> bool {
    ('\u{30A1}'..='\u{30FA}').contains(&c)
}

fn is_kana_char(c: char) -> bool {
    is_hiragana(c) || is_katakana(c) || c == 'ー'
}

fn contains_bounded_kanji_word(haystack: &str, word: &str) -> bool {
    for (start, matched) in haystack.match_indices(word) {
        let prev_ok = haystack[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !is_kanji(c));
        let next_ok = haystack[start + matched.len()..]
            .chars()
            .next()
            .is_none_or(|c| !is_kanji(c));
        if prev_ok && next_ok {
            return true;
        }
    }
    false
}

fn contains_bounded_katakana_word(haystack: &str, word: &str) -> bool {
    for (start, matched) in haystack.match_indices(word) {
        let prev_ok = haystack[..start]
            .chars()
            .next_back()
            .is_none_or(|c| !is_katakana(c) && c != 'ー');
        let next_ok = haystack[start + matched.len()..]
            .chars()
            .next()
            .is_none_or(|c| !is_katakana(c) && c != 'ー');
        if prev_ok && next_ok {
            return true;
        }
    }
    false
}

fn is_particle(s: &str) -> bool {
    matches!(
        s,
        "は" | "が" | "を" | "に" | "へ" | "で" | "と" | "も" | "の" | "や" | "か" | "ね" | "よ" | "な" | "わ" | "ぞ" | "さ"
    )
}

fn load_jmdict_furigana(path: &Path) -> Result<HashMap<String, String>, String> {
    let file = File::open(path).map_err(|e| format!("open {}: {e}", path.display()))?;
    let gz = GzDecoder::new(BufReader::new(file));
    let mut archive = Archive::new(gz);
    let mut map = HashMap::with_capacity(120_000);

    for entry_res in archive.entries().map_err(|e| format!("tar entries: {e}"))? {
        let mut entry = entry_res.map_err(|e| format!("tar entry: {e}"))?;
        let name = entry
            .path()
            .map(|p| p.to_string_lossy().into_owned())
            .unwrap_or_default();
        if !name.ends_with(".json") {
            continue;
        }
        let mut raw = String::new();
        entry
            .read_to_string(&mut raw)
            .map_err(|e| format!("read furigana json: {e}"))?;
        let trimmed = raw.strip_prefix('\u{feff}').unwrap_or(&raw);
        let records: Vec<FuriganaRecord> =
            serde_json::from_str(trimmed).map_err(|e| format!("parse furigana json: {e}"))?;
        for r in records {
            if !r.text.is_empty() && !r.reading.is_empty() {
                map.entry(r.text).or_insert(r.reading);
            }
        }
        break;
    }

    Ok(map)
}

pub fn build_sentence_corpus(
    jmdict_gz: &Path,
    furigana_tar_gz: &Path,
    target_kanji: &HashSet<char>,
) -> Result<SentenceCorpus, String> {
    let furigana_map = load_jmdict_furigana(furigana_tar_gz)?;

    let file = File::open(jmdict_gz).map_err(|e| format!("open {}: {e}", jmdict_gz.display()))?;
    let decoder = GzDecoder::new(BufReader::new(file));
    let mut reader = Reader::from_reader(BufReader::new(decoder));
    reader.config_mut().trim_text(true);

    let mut lexicon: HashMap<String, LexEntry> = HashMap::with_capacity(140_000);
    let mut examples: Vec<RawExample> = Vec::with_capacity(32_000);
    let mut examples_by_kanji: HashMap<char, Vec<usize>> = HashMap::new();
    let mut compounds_by_kanji: HashMap<char, Vec<(String, LexEntry)>> = HashMap::new();

    let mut buf = Vec::with_capacity(4096);
    let mut in_entry = false;
    let mut in_sense = false;
    let mut in_example = false;

    let mut kebs: Vec<String> = Vec::new();
    let mut rebs: Vec<String> = Vec::new();
    let mut is_common = false;
    let mut priority_rank: u8 = 5;
    let mut glosses: Vec<String> = Vec::new();

    let mut ex_text = String::new();
    let mut ex_jp = String::new();
    let mut ex_en = String::new();
    let mut ex_sent_lang: Option<String> = None;

    #[derive(Clone, Copy, PartialEq, Eq)]
    enum Tag {
        None,
        Keb,
        KePri,
        Reb,
        RePri,
        Gloss,
        ExText,
        ExSent,
    }
    let mut tag = Tag::None;
    let mut text = String::new();

    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Start(e)) => {
                text.clear();
                match e.local_name().as_ref() {
                    b"entry" => {
                        in_entry = true;
                        kebs.clear();
                        rebs.clear();
                        is_common = false;
                        priority_rank = 5;
                        glosses.clear();
                    }
                    b"keb" if in_entry => tag = Tag::Keb,
                    b"ke_pri" if in_entry => tag = Tag::KePri,
                    b"reb" if in_entry => tag = Tag::Reb,
                    b"re_pri" if in_entry => tag = Tag::RePri,
                    b"sense" if in_entry => in_sense = true,
                    b"gloss" if in_sense && !in_example => {
                        let is_en = !e.attributes().flatten().any(|a| {
                            a.key.as_ref() == b"xml:lang"
                                && a.unescape_value()
                                    .map(|v| v != "eng")
                                    .unwrap_or(false)
                        });
                        if is_en {
                            tag = Tag::Gloss;
                        }
                    }
                    b"example" if in_sense => {
                        in_example = true;
                        ex_text.clear();
                        ex_jp.clear();
                        ex_en.clear();
                        ex_sent_lang = None;
                    }
                    b"ex_text" if in_example => tag = Tag::ExText,
                    b"ex_sent" if in_example => {
                        ex_sent_lang = None;
                        for attr in e.attributes().flatten() {
                            if attr.key.as_ref() == b"xml:lang" {
                                if let Ok(v) = attr.unescape_value() {
                                    ex_sent_lang = Some(v.into_owned());
                                }
                            }
                        }
                        tag = Tag::ExSent;
                    }
                    _ => tag = Tag::None,
                }
            }
            Ok(Event::Text(t)) if tag != Tag::None => {
                if let Ok(s) = t.unescape() {
                    text.push_str(&s);
                }
            }
            Ok(Event::End(e)) => {
                match e.local_name().as_ref() {
                    b"keb" if tag == Tag::Keb => {
                        let s = text.trim();
                        if !s.is_empty() {
                            kebs.push(s.to_string());
                        }
                    }
                    b"ke_pri" | b"re_pri" if matches!(tag, Tag::KePri | Tag::RePri) => {
                        let p = text.trim();
                        if matches!(p, "ichi1" | "news1" | "spec1" | "gai1") {
                            is_common = true;
                            priority_rank = priority_rank.min(1);
                        } else if matches!(p, "ichi2" | "news2" | "spec2" | "gai2") {
                            is_common = true;
                            priority_rank = priority_rank.min(2);
                        } else if let Some(rest) = p.strip_prefix("nf") {
                            is_common = true;
                            if let Ok(n) = rest.parse::<u8>() {
                                priority_rank = priority_rank.min(if n <= 12 { 2 } else { 3 });
                            }
                        }
                    }
                    b"reb" if tag == Tag::Reb => {
                        let s = text.trim();
                        if !s.is_empty() {
                            rebs.push(s.to_string());
                        }
                    }
                    b"gloss" if tag == Tag::Gloss => {
                        let g = text.trim();
                        if !g.is_empty() && glosses.len() < 2 {
                            glosses.push(g.to_string());
                        }
                    }
                    b"ex_text" if tag == Tag::ExText => {
                        ex_text = text.trim().to_string();
                    }
                    b"ex_sent" if tag == Tag::ExSent => {
                        match ex_sent_lang.as_deref() {
                            Some("jpn") if ex_jp.is_empty() => ex_jp = text.trim().to_string(),
                            Some("eng") if ex_en.is_empty() => ex_en = text.trim().to_string(),
                            _ => {}
                        }
                        ex_sent_lang = None;
                    }
                    b"example" if in_example => {
                        in_example = false;
                        if !ex_jp.is_empty() && !ex_en.is_empty() {
                            let reading = furigana_map
                                .get(&ex_text)
                                .cloned()
                                .or_else(|| rebs.first().cloned())
                                .unwrap_or_default();
                            let gloss = glosses.join("; ");
                            let char_len = ex_jp.chars().count();
                            if (5..=52).contains(&char_len) && !gloss.is_empty() {
                                let idx = examples.len();
                                let mut seen = HashSet::new();
                                for ch in ex_jp.chars() {
                                    if target_kanji.contains(&ch) && seen.insert(ch) {
                                        examples_by_kanji.entry(ch).or_default().push(idx);
                                    }
                                }
                                examples.push(RawExample {
                                    jp: std::mem::take(&mut ex_jp),
                                    en: std::mem::take(&mut ex_en),
                                    ex_text: std::mem::take(&mut ex_text),
                                    target_reading: reading,
                                    target_gloss: gloss,
                                    common: is_common,
                                });
                            }
                        }
                    }
                    b"sense" if in_sense => in_sense = false,
                    b"entry" if in_entry => {
                        in_entry = false;
                        if !glosses.is_empty() && !rebs.is_empty() {
                            let gloss = glosses.join("; ");
                            let primary_reb = &rebs[0];
                            // Register primary kanji surfaces (and kana words of len >= 2 for tap-to-gloss).
                            for keb in kebs.iter().take(2) {
                                let reading = furigana_map
                                    .get(keb)
                                    .cloned()
                                    .unwrap_or_else(|| primary_reb.clone());
                                let entry = LexEntry {
                                    reading,
                                    gloss: gloss.clone(),
                                    priority_rank,
                                };
                                let should_replace = match lexicon.get(keb) {
                                    None => true,
                                    Some(old) => entry.priority_rank < old.priority_rank,
                                };
                                if should_replace {
                                    lexicon.insert(keb.clone(), entry.clone());
                                }
                                // Keep compact common compound candidates per target kanji for rare N1 fallback.
                                if keb.chars().count() <= 6 {
                                    let mut seen = HashSet::new();
                                    for ch in keb.chars() {
                                        if target_kanji.contains(&ch) && seen.insert(ch) {
                                            let list = compounds_by_kanji.entry(ch).or_default();
                                            if list.len() < 24 {
                                                list.push((keb.clone(), entry.clone()));
                                            }
                                        }
                                    }
                                }
                            }
                            if kebs.is_empty() && primary_reb.chars().count() >= 2 {
                                let entry = LexEntry {
                                    reading: primary_reb.clone(),
                                    gloss,
                                    priority_rank,
                                };
                                let should_replace = match lexicon.get(primary_reb) {
                                    None => true,
                                    Some(old) => entry.priority_rank < old.priority_rank,
                                };
                                if should_replace {
                                    lexicon.insert(primary_reb.clone(), entry);
                                }
                            }
                        }
                    }
                    _ => {}
                }
                tag = Tag::None;
                text.clear();
            }
            Ok(Event::Eof) => break,
            Err(e) => return Err(format!("JMdict XML error: {e}")),
            _ => {}
        }
        buf.clear();
    }

    Ok(SentenceCorpus {
        lexicon,
        examples_by_kanji,
        examples,
        compounds_by_kanji,
    })
}

impl SentenceCorpus {
    /// Selects up to `max_count` level-appropriate contextual sentences for `ch` at `level`,
    /// greedily maximizing kun'yomi + on'yomi reading diversity and tokenizing every sentence
    /// for 100% offline tap-any-word glosses.
    #[allow(clippy::too_many_arguments)]
    pub fn pick_sentences_for_kanji(
        &self,
        ch: char,
        level: JlptLevel,
        jlpt_map: &HashMap<char, JlptLevel>,
        onyomi: &[String],
        kunyomi: &[String],
        fallback_reading: &str,
        fallback_meaning: &str,
        next_sent_id: &mut u32,
    ) -> Vec<ContextualSentence> {
        let max_count = 6usize;

        let clean_hira = |s: &str| -> String {
            kanji_core::katakana_to_hiragana(s)
                .chars()
                .filter(|c| !matches!(c, '-' | '.' | ' ' | '\u{3000}' | '・'))
                .collect()
        };

        let mut on_stems: Vec<String> = Vec::new();
        for r in onyomi {
            let st = clean_hira(r);
            if !st.is_empty() && !on_stems.contains(&st) {
                on_stems.push(st);
            }
        }
        let mut kun_stems: Vec<String> = Vec::new();
        let mut kun_fulls: Vec<String> = Vec::new();
        for r in kunyomi {
            let before_dot = r.split('.').next().unwrap_or(r);
            let st = clean_hira(before_dot);
            let full = clean_hira(r);
            if !st.is_empty() && !kun_stems.contains(&st) {
                kun_stems.push(st);
            }
            if !full.is_empty() && !kun_fulls.contains(&full) {
                kun_fulls.push(full);
            }
        }

        let classify = |surface: &str, rd_hira: &str| -> (Option<usize>, Option<usize>, bool, bool) {
            if rd_hira.is_empty() {
                return (None, None, false, false);
            }
            let is_compound = surface.chars().filter(|&c| is_kanji(c)).count() >= 2;
            let has_okuri = surface.contains(ch) && surface.chars().any(is_hiragana);
            let on_idx = on_stems.iter().position(|st| {
                if st.chars().count() == 1 {
                    is_compound && rd_hira.contains(st.as_str()) || rd_hira == *st
                } else {
                    rd_hira.contains(st.as_str())
                }
            });
            let kun_idx = kun_fulls
                .iter()
                .position(|full| rd_hira == *full || (!is_compound && rd_hira.contains(full.as_str())))
                .or_else(|| {
                    kun_stems.iter().position(|st| {
                        let single_ok = st.chars().count() > 1 || has_okuri || (!is_compound && rd_hira == *st);
                        (!is_compound || has_okuri) && single_ok && rd_hira.contains(st.as_str())
                    })
                });
            let is_on = on_idx.is_some();
            let is_kun = kun_idx.is_some();
            (on_idx, kun_idx, is_on, is_kun)
        };

        struct CandMeta {
            idx: usize,
            base_score: i32,
            rd_hira: String,
            target_key: String,
            anchored: bool,
            on_idx: Option<usize>,
            kun_idx: Option<usize>,
            is_on: bool,
            is_kun: bool,
        }

        let mut candidates: Vec<(i32, usize)> = Vec::new();
        if let Some(indices) = self.examples_by_kanji.get(&ch) {
            for &idx in indices {
                let ex = &self.examples[idx];
                let score = score_example(ex, ch, level, jlpt_map);
                candidates.push((score, idx));
            }
        }
        candidates.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));

        let metas: Vec<CandMeta> = candidates
            .iter()
            .take(60)
            .map(|&(base_score, idx)| {
                let ex = &self.examples[idx];
                let anchored = ex.ex_text.contains(ch);
                let target_key = if anchored {
                    ex.ex_text.clone()
                } else {
                    String::new()
                };
                let rd_hira = clean_hira(&ex.target_reading);
                let (on_idx, kun_idx, is_on, is_kun) = classify(&target_key, &rd_hira);
                CandMeta {
                    idx,
                    base_score,
                    rd_hira,
                    target_key,
                    anchored,
                    on_idx,
                    kun_idx,
                    is_on,
                    is_kun,
                }
            })
            .collect();

        let mut picked: Vec<ContextualSentence> = Vec::with_capacity(max_count);
        let mut used = vec![false; metas.len()];
        let mut seen_texts: HashSet<String> = HashSet::new();
        let mut seen_readings: HashSet<String> = HashSet::new();
        let mut seen_targets: HashSet<String> = HashSet::new();
        let mut covered_on = false;
        let mut covered_kun = false;
        let mut covered_on_stems: HashSet<usize> = HashSet::new();
        let mut covered_kun_stems: HashSet<usize> = HashSet::new();

        while picked.len() < max_count {
            let mut best: Option<(i32, usize)> = None;
            for (mi, m) in metas.iter().enumerate() {
                if used[mi] {
                    continue;
                }
                let ex = &self.examples[m.idx];
                if seen_texts.contains(&ex.jp) {
                    used[mi] = true;
                    continue;
                }
                let mut score = m.base_score;
                if (m.is_on && !covered_on && !on_stems.is_empty())
                    || (m.is_kun && !covered_kun && !kun_stems.is_empty())
                {
                    score += 50;
                }
                if m.on_idx.is_some_and(|i| !covered_on_stems.contains(&i))
                    || m.kun_idx.is_some_and(|i| !covered_kun_stems.contains(&i))
                {
                    score += 32;
                }
                if !m.rd_hira.is_empty() && !seen_readings.contains(&m.rd_hira) {
                    score += 24;
                }
                if !m.target_key.is_empty() && !seen_targets.contains(&m.target_key) {
                    score += 14;
                }
                if !m.anchored && picked.len() >= 2 {
                    score -= 20;
                }
                if best.is_none_or(|(bs, _)| score > bs) {
                    best = Some((score, mi));
                }
            }
            let Some((_, pick_mi)) = best else {
                break;
            };
            used[pick_mi] = true;
            let m = &metas[pick_mi];
            let ex = &self.examples[m.idx];
            seen_texts.insert(ex.jp.clone());
            if !m.rd_hira.is_empty() {
                seen_readings.insert(m.rd_hira.clone());
            }
            if !m.target_key.is_empty() {
                seen_targets.insert(m.target_key.clone());
            }
            if m.is_on {
                covered_on = true;
                if let Some(i) = m.on_idx {
                    covered_on_stems.insert(i);
                }
            }
            if m.is_kun {
                covered_kun = true;
                if let Some(i) = m.kun_idx {
                    covered_kun_stems.insert(i);
                }
            }
            picked.push(self.materialize_example(ex, ch, fallback_reading, fallback_meaning, next_sent_id));
        }

        // If kanji has BOTH on'yomi and kun'yomi and one family still has 0 coverage,
        // supplement with a high-priority JMdict compound covering the missing family.
        if !on_stems.is_empty() && !kun_stems.is_empty() && (!covered_on || !covered_kun) {
            if let Some(compounds) = self.compounds_by_kanji.get(&ch) {
                let mut sorted = compounds.clone();
                sorted.sort_by_key(|(w, e)| (e.priority_rank, w.chars().count()));
                for (word, entry) in sorted {
                    if entry.priority_rank > 2
                        || word.chars().count() > 4
                        || seen_texts.contains(&word)
                    {
                        continue;
                    }
                    let rd_hira = clean_hira(&entry.reading);
                    let (_, _, c_on, c_kun) = classify(&word, &rd_hira);
                    let fills_gap = (!covered_on && c_on) || (!covered_kun && c_kun);
                    if !fills_gap {
                        continue;
                    }
                    let id = *next_sent_id;
                    *next_sent_id += 1;
                    let comp_sent = ContextualSentence {
                        id,
                        jp_text: word.clone(),
                        en_text: entry.gloss.clone(),
                        target_reading: entry.reading.clone(),
                        target_meaning: entry.gloss.clone(),
                        tokens: vec![SentenceToken {
                            surface: word.clone(),
                            reading: Some(entry.reading),
                            gloss: Some(entry.gloss),
                            is_target: true,
                        }],
                        is_compound_fallback: true,
                    };
                    seen_texts.insert(word);
                    if picked.len() < max_count {
                        picked.push(comp_sent);
                    } else {
                        // Replace the last entry whose normalized target_reading is duplicated.
                        let mut counts: HashMap<String, usize> = HashMap::new();
                        for s in &picked {
                            *counts.entry(clean_hira(&s.target_reading)).or_insert(0) += 1;
                        }
                        if let Some(pos) = picked
                            .iter()
                            .rposition(|s| counts.get(&clean_hira(&s.target_reading)).copied().unwrap_or(0) >= 2)
                        {
                            picked[pos] = comp_sent;
                        }
                    }
                    if c_on {
                        covered_on = true;
                    }
                    if c_kun {
                        covered_kun = true;
                    }
                    if covered_on && covered_kun {
                        break;
                    }
                }
            }
        }

        // Fallback for rare N1 kanji with < 2 full sentences: real JMdict common compounds.
        if picked.len() < 2 {
            if let Some(compounds) = self.compounds_by_kanji.get(&ch) {
                let mut sorted = compounds.clone();
                sorted.sort_by_key(|(w, e)| (e.priority_rank, w.chars().count()));
                for (word, entry) in sorted {
                    if picked.len() >= 4 {
                        break;
                    }
                    if !seen_texts.insert(word.clone()) {
                        continue;
                    }
                    let id = *next_sent_id;
                    *next_sent_id += 1;
                    picked.push(ContextualSentence {
                        id,
                        jp_text: word.clone(),
                        en_text: entry.gloss.clone(),
                        target_reading: entry.reading.clone(),
                        target_meaning: entry.gloss.clone(),
                        tokens: vec![SentenceToken {
                            surface: word,
                            reading: Some(entry.reading),
                            gloss: Some(entry.gloss),
                            is_target: true,
                        }],
                        is_compound_fallback: true,
                    });
                }
            }
        }

        picked
    }

    fn materialize_example(
        &self,
        ex: &RawExample,
        ch: char,
        fallback_reading: &str,
        fallback_meaning: &str,
        next_sent_id: &mut u32,
    ) -> ContextualSentence {
        let id = *next_sent_id;
        *next_sent_id += 1;

        let target_span = if ex.ex_text.contains(ch) && ex.jp.contains(&ex.ex_text) {
            Some(ex.ex_text.as_str())
        } else {
            None
        };

        let tokens = self.tokenize_sentence(&ex.jp, ch, target_span, &ex.target_reading, &ex.target_gloss);
        let (target_reading, target_meaning) = if let Some(t) = tokens.iter().find(|t| t.is_target)
        {
            (
                t.reading
                    .clone()
                    .filter(|r| !r.is_empty())
                    .unwrap_or_else(|| fallback_reading.to_string()),
                t.gloss
                    .clone()
                    .filter(|g| !g.is_empty())
                    .unwrap_or_else(|| fallback_meaning.to_string()),
            )
        } else {
            (fallback_reading.to_string(), fallback_meaning.to_string())
        };

        ContextualSentence {
            id,
            jp_text: ex.jp.clone(),
            en_text: ex.en.clone(),
            target_reading,
            target_meaning,
            tokens,
            is_compound_fallback: false,
        }
    }

    fn materialize_word_example(
        &self,
        ex: &RawExample,
        word: &str,
        reading: &str,
        gloss: &str,
        next_sent_id: &mut u32,
    ) -> ContextualSentence {
        let id = *next_sent_id;
        *next_sent_id += 1;

        let target_span = ex
            .jp
            .contains(word)
            .then_some(word)
            .or_else(|| (!ex.ex_text.is_empty() && ex.jp.contains(&ex.ex_text)).then_some(ex.ex_text.as_str()));

        let norm_reading = if reading.is_empty() {
            kanji_core::katakana_to_hiragana(&ex.target_reading)
        } else {
            kanji_core::katakana_to_hiragana(reading)
        };
        let norm_gloss = if gloss.is_empty() {
            ex.target_gloss.as_str()
        } else {
            gloss
        };

        let mut tokens = self.tokenize_sentence(&ex.jp, '\0', target_span, &norm_reading, norm_gloss);
        if !tokens.iter().any(|t| t.is_target) {
            if let Some(tok) = tokens.iter_mut().find(|t| t.surface.contains(word)) {
                tok.is_target = true;
                if tok.reading.is_none() && !norm_reading.is_empty() {
                    tok.reading = Some(norm_reading.clone());
                }
                if tok.gloss.is_none() && !norm_gloss.is_empty() {
                    tok.gloss = Some(norm_gloss.to_string());
                }
            } else if let Some(tok) = tokens
                .iter_mut()
                .find(|t| !matches!(t.surface.as_str(), "。" | "、" | "！" | "？" | "「" | "」"))
            {
                tok.is_target = true;
            }
        }

        ContextualSentence {
            id,
            jp_text: ex.jp.clone(),
            en_text: ex.en.clone(),
            target_reading: norm_reading,
            target_meaning: norm_gloss.to_string(),
            tokens,
            is_compound_fallback: false,
        }
    }

    /// Selects level-appropriate high-frequency JMdict core vocabulary compounds (`ItemKind::Vocab`),
    /// strictly classified by the hardest constituent kanji's JLPT tier so N5 vocab never leaks
    /// harder kanji. Attaches up to 4 real JMdict example sentences when available.
    pub fn pick_core_vocab_items(
        &self,
        jlpt_map: &HashMap<char, JlptLevel>,
        next_id: &mut u32,
        next_sent_id: &mut u32,
    ) -> Vec<(JlptLevel, kanji_core::StudyItem)> {
        let mut ex_by_word: HashMap<&str, Vec<usize>> = HashMap::new();
        for (idx, ex) in self.examples.iter().enumerate() {
            if !ex.ex_text.is_empty() && ex.jp.contains(&ex.ex_text) {
                ex_by_word.entry(ex.ex_text.as_str()).or_default().push(idx);
            }
        }

        type KanjiVocabCandidate<'a> = (usize, u8, usize, &'a str, &'a LexEntry);
        let mut by_level: HashMap<JlptLevel, Vec<KanjiVocabCandidate<'_>>> = HashMap::new();
        for (word, entry) in &self.lexicon {
            let len = word.chars().count();
            if !(2..=5).contains(&len) || entry.priority_rank > 2 || entry.gloss.is_empty() {
                continue;
            }
            // Require at least 1 kanji and every kanji present in Waller's JLPT map.
            let mut max_lvl: Option<JlptLevel> = None;
            let mut all_valid = true;
            for ch in word.chars() {
                if is_kanji(ch) {
                    if let Some(&l) = jlpt_map.get(&ch) {
                        max_lvl = Some(max_lvl.map_or(l, |cur| cur.max(l)));
                    } else {
                        all_valid = false;
                        break;
                    }
                }
            }
            if !all_valid {
                continue;
            }
            let Some(lvl) = max_lvl else {
                continue;
            };
            let has_ex_missing = usize::from(!ex_by_word.contains_key(word.as_str()));
            by_level
                .entry(lvl)
                .or_default()
                .push((has_ex_missing, entry.priority_rank, len, word.as_str(), entry));
        }

        let mut out = Vec::new();
        for lvl in JlptLevel::ALL {
            let cap = match lvl {
                JlptLevel::N5 => 280usize,
                JlptLevel::N4 => 620usize,
                JlptLevel::N3 | JlptLevel::N2 => 800usize,
                JlptLevel::N1 => 780usize,
            };
            let stage = match lvl {
                JlptLevel::N5 => kanji_core::CurriculumStage::N5Kanji,
                JlptLevel::N4 => kanji_core::CurriculumStage::N4Kanji,
                JlptLevel::N3 => kanji_core::CurriculumStage::N3Kanji,
                JlptLevel::N2 => kanji_core::CurriculumStage::N2Kanji,
                JlptLevel::N1 => kanji_core::CurriculumStage::N1Kanji,
            };
            let Some(mut candidates) = by_level.remove(&lvl) else {
                continue;
            };
            candidates.sort_by(|a, b| {
                a.0.cmp(&b.0)
                    .then_with(|| a.1.cmp(&b.1))
                    .then_with(|| a.2.cmp(&b.2))
                    .then_with(|| a.3.cmp(b.3))
            });

            let mut order_idx = 20_000u16;
            for (_, _, _, word, entry) in candidates.into_iter().take(cap) {
                let mut sentences = Vec::new();
                let mut seen_jp: HashSet<&str> = HashSet::new();
                if let Some(ex_idxs) = ex_by_word.get(word) {
                    for &ei in ex_idxs {
                        if sentences.len() >= 4 {
                            break;
                        }
                        let ex = &self.examples[ei];
                        if seen_jp.insert(ex.jp.as_str()) {
                            sentences.push(self.materialize_word_example(
                                ex,
                                word,
                                &entry.reading,
                                &entry.gloss,
                                next_sent_id,
                            ));
                        }
                    }
                }
                // Top up with boundary-safe real JMdict/Tatoeba sentences containing `word`.
                if sentences.len() < 4 {
                    let seed_kanji = word
                        .chars()
                        .filter(|&c| is_kanji(c))
                        .min_by_key(|c| self.examples_by_kanji.get(c).map_or(usize::MAX, Vec::len));
                    if let Some(ch) = seed_kanji {
                        if let Some(cand_idxs) = self.examples_by_kanji.get(&ch) {
                            let mut ranked: Vec<(u8, u8, usize, usize)> = Vec::new();
                            for &ei in cand_idxs {
                                let ex = &self.examples[ei];
                                if seen_jp.contains(ex.jp.as_str())
                                    || !contains_bounded_kanji_word(&ex.jp, word)
                                {
                                    continue;
                                }
                                let mut lvl_rank = 0u8;
                                for c in ex.jp.chars() {
                                    if is_kanji(c) {
                                        match jlpt_map.get(&c) {
                                            Some(&l) if l <= lvl => {}
                                            Some(_) => lvl_rank = lvl_rank.max(1),
                                            None => lvl_rank = lvl_rank.max(2),
                                        }
                                    }
                                }
                                let common_rank = u8::from(!ex.common);
                                let char_len = ex.jp.chars().count();
                                let len_penalty = if (8..=36).contains(&char_len) {
                                    0
                                } else if char_len < 8 {
                                    8 - char_len
                                } else {
                                    char_len - 36
                                };
                                ranked.push((lvl_rank, common_rank, len_penalty, ei));
                            }
                            ranked.sort();
                            for (_, _, _, ei) in ranked {
                                if sentences.len() >= 4 {
                                    break;
                                }
                                let ex = &self.examples[ei];
                                if seen_jp.insert(ex.jp.as_str()) {
                                    sentences.push(self.materialize_word_example(
                                        ex,
                                        word,
                                        &entry.reading,
                                        &entry.gloss,
                                        next_sent_id,
                                    ));
                                }
                            }
                        }
                    }
                }
                if sentences.is_empty() {
                    let sid = *next_sent_id;
                    *next_sent_id += 1;
                    sentences.push(ContextualSentence {
                        id: sid,
                        jp_text: word.to_string(),
                        en_text: entry.gloss.clone(),
                        target_reading: entry.reading.clone(),
                        target_meaning: entry.gloss.clone(),
                        tokens: vec![SentenceToken {
                            surface: word.to_string(),
                            reading: Some(entry.reading.clone()),
                            gloss: Some(entry.gloss.clone()),
                            is_target: true,
                        }],
                        is_compound_fallback: true,
                    });
                }

                let id = kanji_core::ItemId::new(*next_id);
                *next_id += 1;
                out.push((
                    lvl,
                    kanji_core::StudyItem {
                        id,
                        literal: word.to_string(),
                        stage,
                        kind: kanji_core::ItemKind::Vocab,
                        onyomi: Vec::new(),
                        kunyomi: vec![entry.reading.clone()],
                        meanings: vec![entry.gloss.clone()],
                        radical: None,
                        radical_number: None,
                        components: Vec::new(),
                        stroke_count: 0,
                        frequency: Some(entry.priority_rank as u16),
                        grade: None,
                        strokes: Vec::new(),
                        sentences,
                        confusable_notes: None,
                        formation: None,
                        distractors: Vec::new(),
                        order_index: order_idx,
                    },
                ));
                order_idx = order_idx.saturating_add(1);
            }
        }
        out
    }

    /// Extracts high-frequency pure-kana JLPT vocabulary (hiragana adverbs/onomatopoeia +
    /// katakana loanwords) from JMdict, requiring at least 1 real bilingual Tatoeba/JMdict sentence
    /// and never duplicating any existing literal.
    pub fn pick_kana_vocab_items(
        &self,
        jlpt_map: &HashMap<char, JlptLevel>,
        existing_literals: &HashSet<String>,
        next_id: &mut u32,
        next_sent_id: &mut u32,
    ) -> Vec<(JlptLevel, kanji_core::StudyItem)> {
        let mut ex_by_word: HashMap<&str, Vec<usize>> = HashMap::new();
        let mut kata_ex_idxs: Vec<usize> = Vec::new();
        for (idx, ex) in self.examples.iter().enumerate() {
            if !ex.ex_text.is_empty() && ex.jp.contains(&ex.ex_text) {
                ex_by_word.entry(ex.ex_text.as_str()).or_default().push(idx);
            }
            if ex.jp.chars().any(is_katakana) {
                kata_ex_idxs.push(idx);
            }
        }

        let easiest_kanji_level = |jp: &str| -> Option<JlptLevel> {
            let mut hardest: Option<JlptLevel> = None;
            for ch in jp.chars() {
                if is_kanji(ch) {
                    let lvl = jlpt_map.get(&ch).copied()?;
                    hardest = Some(hardest.map_or(lvl, |cur| cur.max(lvl)));
                }
            }
            Some(hardest.unwrap_or(JlptLevel::N5))
        };

        // Partition candidates by (level, is_katakana) for balanced hiragana & katakana coverage.
        type KanaVocabCandidate<'a> = (u8, usize, &'a str, &'a LexEntry);
        let mut by_bucket: HashMap<(JlptLevel, bool), Vec<KanaVocabCandidate<'_>>> =
            HashMap::new();

        for (word, entry) in &self.lexicon {
            let len = word.chars().count();
            if !(2..=7).contains(&len)
                || entry.priority_rank > 2
                || entry.gloss.is_empty()
                || existing_literals.contains(word.as_str())
                || word.chars().any(is_kanji)
                || !word.chars().all(is_kana_char)
            {
                continue;
            }
            let Some(ex_idxs) = ex_by_word.get(word.as_str()) else {
                continue;
            };
            if ex_idxs.is_empty() {
                continue;
            }

            let best_sent_lvl = ex_idxs
                .iter()
                .filter_map(|&ei| easiest_kanji_level(&self.examples[ei].jp))
                .min();

            let lvl = match best_sent_lvl {
                Some(JlptLevel::N5) if entry.priority_rank == 1 && len <= 5 => JlptLevel::N5,
                Some(JlptLevel::N5) | Some(JlptLevel::N4) => JlptLevel::N4,
                Some(JlptLevel::N3) => JlptLevel::N3,
                Some(JlptLevel::N2) => JlptLevel::N2,
                Some(JlptLevel::N1) => JlptLevel::N1,
                None => match entry.priority_rank {
                    1 => JlptLevel::N3,
                    _ => JlptLevel::N2,
                },
            };

            let is_kata = word.chars().any(is_katakana);
            by_bucket
                .entry((lvl, is_kata))
                .or_default()
                .push((entry.priority_rank, len, word.as_str(), entry));
        }

        let mut out = Vec::new();
        for lvl in JlptLevel::ALL {
            let (hira_cap, kata_cap) = match lvl {
                JlptLevel::N5 => (50usize, 40usize),
                JlptLevel::N4 => (65usize, 65usize),
                JlptLevel::N3 => (75usize, 75usize),
                JlptLevel::N2 => (70usize, 80usize),
                JlptLevel::N1 => (65usize, 75usize),
            };
            let stage = match lvl {
                JlptLevel::N5 => kanji_core::CurriculumStage::N5Kanji,
                JlptLevel::N4 => kanji_core::CurriculumStage::N4Kanji,
                JlptLevel::N3 => kanji_core::CurriculumStage::N3Kanji,
                JlptLevel::N2 => kanji_core::CurriculumStage::N2Kanji,
                JlptLevel::N1 => kanji_core::CurriculumStage::N1Kanji,
            };

            let mut order_idx = 25_000u16;
            for (is_kata, cap) in [(false, hira_cap), (true, kata_cap)] {
                let Some(mut cands) = by_bucket.remove(&(lvl, is_kata)) else {
                    continue;
                };
                cands.sort_by(|a, b| {
                    a.0.cmp(&b.0)
                        .then_with(|| a.1.cmp(&b.1))
                        .then_with(|| a.2.cmp(b.2))
                });
                for (_, _, word, entry) in cands.into_iter().take(cap) {
                    let hira_reading = kanji_core::katakana_to_hiragana(word);
                    let mut sentences = Vec::new();
                    let mut seen_jp: HashSet<&str> = HashSet::new();
                    if let Some(ex_idxs) = ex_by_word.get(word) {
                        // Prefer examples with lower kanji complexity first.
                        let mut ranked_idxs: Vec<(u8, usize)> = ex_idxs
                            .iter()
                            .map(|&ei| {
                                let rank = match easiest_kanji_level(&self.examples[ei].jp) {
                                    Some(l) if l <= lvl => 0,
                                    Some(_) => 1,
                                    None => 2,
                                };
                                (rank, ei)
                            })
                            .collect();
                        ranked_idxs.sort();
                        for (_, ei) in ranked_idxs {
                            if sentences.len() >= 4 {
                                break;
                            }
                            let ex = &self.examples[ei];
                            if seen_jp.insert(ex.jp.as_str()) {
                                sentences.push(self.materialize_word_example(
                                    ex,
                                    word,
                                    &hira_reading,
                                    &entry.gloss,
                                    next_sent_id,
                                ));
                            }
                        }
                    }
                    // For katakana loanwords (len >= 3), top up to 4 real sentences via boundary-safe match.
                    if is_kata && word.chars().count() >= 3 && sentences.len() < 4 {
                        let mut ranked: Vec<(u8, u8, usize)> = Vec::new();
                        for &ei in &kata_ex_idxs {
                            let ex = &self.examples[ei];
                            if seen_jp.contains(ex.jp.as_str())
                                || !contains_bounded_katakana_word(&ex.jp, word)
                            {
                                continue;
                            }
                            let lvl_rank = match easiest_kanji_level(&ex.jp) {
                                Some(l) if l <= lvl => 0,
                                Some(_) => 1,
                                None => 2,
                            };
                            ranked.push((lvl_rank, u8::from(!ex.common), ei));
                        }
                        ranked.sort();
                        for (_, _, ei) in ranked {
                            if sentences.len() >= 4 {
                                break;
                            }
                            let ex = &self.examples[ei];
                            if seen_jp.insert(ex.jp.as_str()) {
                                sentences.push(self.materialize_word_example(
                                    ex,
                                    word,
                                    &hira_reading,
                                    &entry.gloss,
                                    next_sent_id,
                                ));
                            }
                        }
                    }
                    if sentences.is_empty() {
                        continue;
                    }

                    let id = kanji_core::ItemId::new(*next_id);
                    *next_id += 1;
                    out.push((
                        lvl,
                        kanji_core::StudyItem {
                            id,
                            literal: word.to_string(),
                            stage,
                            kind: kanji_core::ItemKind::Vocab,
                            onyomi: Vec::new(),
                            kunyomi: vec![hira_reading],
                            meanings: vec![entry.gloss.clone()],
                            radical: None,
                            radical_number: None,
                            components: vec![if is_kata {
                                "Katakana Vocab".to_string()
                            } else {
                                "Kana Vocab".to_string()
                            }],
                            stroke_count: 0,
                            frequency: Some(entry.priority_rank as u16),
                            grade: None,
                            strokes: Vec::new(),
                            sentences,
                            confusable_notes: None,
                            formation: None,
                            distractors: Vec::new(),
                            order_index: order_idx,
                        },
                    ));
                    order_idx = order_idx.saturating_add(1);
                }
            }
        }
        out
    }

    fn tokenize_sentence(
        &self,
        jp: &str,
        target_kanji: char,
        target_span: Option<&str>,
        target_reading: &str,
        target_gloss: &str,
    ) -> Vec<SentenceToken> {
        let chars: Vec<char> = jp.chars().collect();
        let mut tokens = Vec::new();
        let mut target_marked = false;
        let mut i = 0usize;

        let target_chars: Option<Vec<char>> = target_span.map(|s| s.chars().collect());

        while i < chars.len() {
            // Check exact match with anchored `<ex_text>` target span first.
            if !target_marked {
                if let Some(ref tc) = target_chars {
                    if i + tc.len() <= chars.len() && &chars[i..i + tc.len()] == tc.as_slice() {
                        let surf: String = tc.iter().collect();
                        tokens.push(SentenceToken {
                            surface: surf,
                            reading: (!target_reading.is_empty())
                                .then(|| target_reading.to_string()),
                            gloss: (!target_gloss.is_empty()).then(|| target_gloss.to_string()),
                            is_target: true,
                        });
                        target_marked = true;
                        i += tc.len();
                        continue;
                    }
                }
            }

            // Longest-match offline JMdict lookup (up to 6 chars).
            let max_len = (chars.len() - i).min(6);
            let mut matched: Option<(usize, &LexEntry)> = None;
            for len in (1..=max_len).rev() {
                if len == 1 && !is_kanji(chars[i]) {
                    continue;
                }
                let sub: String = chars[i..i + len].iter().collect();
                if let Some(entry) = self.lexicon.get(&sub) {
                    // Avoid swallowing kanji inside kana-only coincidences unless entry is common.
                    if len >= 2 || is_kanji(chars[i]) {
                        matched = Some((len, entry));
                        break;
                    }
                }
            }

            if let Some((len, entry)) = matched {
                let surf: String = chars[i..i + len].iter().collect();
                let is_tgt = !target_marked && surf.contains(target_kanji);
                if is_tgt {
                    target_marked = true;
                }
                tokens.push(SentenceToken {
                    surface: surf,
                    reading: Some(entry.reading.clone()),
                    gloss: Some(entry.gloss.clone()),
                    is_target: is_tgt,
                });
                i += len;
                continue;
            }

            // Single punctuation/kana/unmatched char.
            let surf = chars[i].to_string();
            let is_tgt = !target_marked && chars[i] == target_kanji;
            if is_tgt {
                target_marked = true;
            }
            let particle_gloss = match surf.as_str() {
                "は" => Some("topic marker"),
                "が" => Some("subject marker"),
                "を" => Some("object marker"),
                "に" => Some("to / at / in"),
                "へ" => Some("toward"),
                "で" => Some("at / by means of"),
                "と" => Some("and / with / quote"),
                "も" => Some("also / too"),
                "の" => Some("of / possessive"),
                "や" => Some("and (non-exhaustive)"),
                "か" => Some("question marker"),
                _ => None,
            };
            // Merge adjacent unglossed non-target, non-particle kana/punctuation cleanly.
            if !is_tgt && particle_gloss.is_none() && !is_kanji(chars[i]) && !is_particle(&surf) {
                if let Some(last) = tokens.last_mut() {
                    if !last.is_target
                        && last.gloss.is_none()
                        && !last.surface.chars().any(is_kanji)
                    {
                        last.surface.push(chars[i]);
                        i += 1;
                        continue;
                    }
                }
            }
            tokens.push(SentenceToken {
                surface: surf,
                reading: None,
                gloss: particle_gloss.map(str::to_string),
                is_target: is_tgt,
            });
            i += 1;
        }

        tokens
    }
}

fn score_example(
    ex: &RawExample,
    target_kanji: char,
    level: JlptLevel,
    jlpt_map: &HashMap<char, JlptLevel>,
) -> i32 {
    let mut score = 0i32;

    if ex.ex_text.contains(target_kanji) && ex.jp.contains(&ex.ex_text) {
        score += 40;
    }
    if ex.common {
        score += 20;
    }

    let len = ex.jp.chars().count();
    let (ideal_min, ideal_max) = match level {
        JlptLevel::N5 | JlptLevel::N4 => (8, 22),
        JlptLevel::N3 => (10, 28),
        JlptLevel::N2 | JlptLevel::N1 => (12, 38),
    };
    if len >= ideal_min && len <= ideal_max {
        score += 25;
    } else if len < ideal_min {
        score -= 5;
    } else {
        score -= (len - ideal_max) as i32 * 2;
    }

    // Strongly penalize sentences containing kanji harder than the target JLPT level.
    for ch in ex.jp.chars() {
        if !is_kanji(ch) || ch == target_kanji {
            continue;
        }
        match jlpt_map.get(&ch) {
            Some(&k_lvl) if k_lvl <= level => score += 2,
            Some(&k_lvl) => {
                let gap = (k_lvl as i32) - (level as i32);
                score -= gap * 18;
            }
            None => score -= 22,
        }
    }

    score
}
