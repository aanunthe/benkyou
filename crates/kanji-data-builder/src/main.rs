mod grammar_curriculum;
mod grammar_extra;
mod grammar_third_examples;
mod grammar_wave4;
mod grammar_wave6;
mod jlpt;
mod kana_curriculum;
mod kanjidic;
mod kanjivg;
mod sentences;

use chrono::Utc;
use kanji_core::{
    encode_manifest, encode_pack, CurriculumManifest, CurriculumStage, ItemId, ItemKind, JlptLevel,
    LevelPack, ManifestEntry, StudyItem,
};
use std::collections::{BTreeSet, HashMap, HashSet};
use std::fs;
use std::path::PathBuf;

fn main() {
    if let Err(err) = run() {
        eprintln!("kanji-data-builder failed: {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), String> {
    let cache_dir = PathBuf::from(".data-cache");
    let out_dir = PathBuf::from("crates/kanji-app/assets/data");
    fs::create_dir_all(&out_dir).map_err(|e| format!("mkdir {}: {e}", out_dir.display()))?;

    println!("1/5 Parsing KanjiVG stroke vectors...");
    let kvg = kanjivg::parse_kanjivg(&cache_dir.join("kanjivg.xml.gz"))?;
    println!("    loaded {} KanjiVG glyphs", kvg.len());

    println!("2/5 Parsing KANJIDIC2...");
    let kanjidic = kanjidic::parse_kanjidic2(&cache_dir.join("kanjidic2.xml.gz"))?;
    println!("    loaded {} KANJIDIC2 entries", kanjidic.len());

    println!("3/5 Parsing Waller JLPT N5-N1 mapping...");
    let jlpt_map = jlpt::parse_jlpt_levels(&cache_dir.join("kanji.json"))?;
    println!("    loaded {} JLPT-mapped kanji", jlpt_map.len());

    let target_kanji: HashSet<char> = jlpt_map.keys().copied().collect();

    println!("4/5 Parsing JMdict_e_examp + JmdictFurigana...");
    let corpus = sentences::build_sentence_corpus(
        &cache_dir.join("JMdict_e_examp.gz"),
        &cache_dir.join("JmdictFurigana.json.tar.gz"),
        &target_kanji,
    )?;
    println!("    built offline lexicon with {} entries", corpus.lexicon.len());

    println!("5/5 Building 5 level packs + manifest...");
    let mut next_id = 1u32;
    let mut next_sent_id = 1u32;

    let kana_items = kana_curriculum::build_kana_items(&kvg, &mut next_id, &mut next_sent_id)?;
    println!("    built {} kana & drill items for N5", kana_items.len());

    let mut items_by_level: HashMap<JlptLevel, Vec<StudyItem>> = HashMap::new();
    for lvl in JlptLevel::ALL {
        items_by_level.insert(lvl, Vec::new());
    }
    items_by_level
        .get_mut(&JlptLevel::N5)
        .unwrap()
        .extend(kana_items);

    let mut missing_strokes = Vec::new();
    let mut missing_dict = Vec::new();

    for lvl in JlptLevel::ALL {
        let mut chars: Vec<char> = jlpt_map
            .iter()
            .filter_map(|(&ch, &l)| (l == lvl).then_some(ch))
            .collect();
        // Order deterministically by newspaper frequency, then stroke count, then codepoint.
        chars.sort_by_key(|&ch| {
            let d = kanjidic.get(&ch);
            let freq = d.and_then(|e| e.frequency).unwrap_or(9999);
            let strokes = d.map(|e| e.stroke_count).unwrap_or(99);
            (freq, strokes, ch)
        });

        let stage = match lvl {
            JlptLevel::N5 => CurriculumStage::N5Kanji,
            JlptLevel::N4 => CurriculumStage::N4Kanji,
            JlptLevel::N3 => CurriculumStage::N3Kanji,
            JlptLevel::N2 => CurriculumStage::N2Kanji,
            JlptLevel::N1 => CurriculumStage::N1Kanji,
        };

        let mut order_idx = 0u16;
        for ch in chars {
            let Some(kvg_entry) = kvg.get(&ch) else {
                missing_strokes.push((lvl, ch));
                continue;
            };
            let Some(dict) = kanjidic.get(&ch) else {
                missing_dict.push((lvl, ch));
                continue;
            };

            let fallback_reading = dict
                .kunyomi
                .first()
                .or_else(|| dict.onyomi.first())
                .map(String::as_str)
                .unwrap_or("");
            let fallback_meaning = dict.meanings.first().map(String::as_str).unwrap_or("");

            let sents = corpus.pick_sentences_for_kanji(
                ch,
                lvl,
                &jlpt_map,
                &dict.onyomi,
                &dict.kunyomi,
                fallback_reading,
                fallback_meaning,
                &mut next_sent_id,
            );

            let radical = dict
                .radical_number
                .and_then(kanjivg::kangxi_radical_char)
                .map(str::to_string)
                .or_else(|| kvg_entry.radical_char.clone());

            let id = ItemId::new(next_id);
            next_id += 1;

            let item = StudyItem {
                id,
                literal: ch.to_string(),
                stage,
                kind: ItemKind::Kanji,
                onyomi: dict.onyomi.clone(),
                kunyomi: dict.kunyomi.clone(),
                meanings: dict.meanings.clone(),
                radical,
                radical_number: dict.radical_number,
                components: kvg_entry.components.clone(),
                stroke_count: kvg_entry.strokes.len() as u8,
                frequency: dict.frequency,
                grade: dict.grade,
                strokes: kvg_entry.strokes.clone(),
                sentences: sents,
                confusable_notes: None,
                formation: None,
                distractors: Vec::new(),
                order_index: order_idx,
            };
            order_idx += 1;
            items_by_level.get_mut(&lvl).unwrap().push(item);
        }
    }

    let grammar_items = grammar_curriculum::build_grammar_items(&mut next_id, &mut next_sent_id)?;
    println!(
        "    built {} originally authored JLPT N5-N1 grammar items",
        grammar_items.len()
    );
    for (lvl, item) in grammar_items {
        items_by_level.get_mut(&lvl).unwrap().push(item);
    }

    let vocab_items = corpus.pick_core_vocab_items(&jlpt_map, &mut next_id, &mut next_sent_id);
    println!(
        "    built {} JLPT N5-N1 core kanji vocabulary items from JMdict",
        vocab_items.len()
    );
    for (lvl, item) in vocab_items {
        items_by_level.get_mut(&lvl).unwrap().push(item);
    }

    let mut existing_literals = HashSet::new();
    for list in items_by_level.values() {
        for it in list {
            existing_literals.insert(it.literal.clone());
        }
    }
    let kana_vocab_items = corpus.pick_kana_vocab_items(
        &jlpt_map,
        &existing_literals,
        &mut next_id,
        &mut next_sent_id,
    );
    println!(
        "    built {} JLPT N5-N1 kana-only vocabulary items from JMdict",
        kana_vocab_items.len()
    );
    for (lvl, item) in kana_vocab_items {
        items_by_level.get_mut(&lvl).unwrap().push(item);
    }

    if !missing_strokes.is_empty() {
        eprintln!(
            "WARNING: {} kanji lacked KanjiVG strokes: {:?}",
            missing_strokes.len(),
            &missing_strokes[..missing_strokes.len().min(20)]
        );
    }
    if !missing_dict.is_empty() {
        eprintln!(
            "WARNING: {} kanji lacked KANJIDIC2 entries: {:?}",
            missing_dict.len(),
            &missing_dict[..missing_dict.len().min(20)]
        );
    }

    // Collect charset for Klee One subsetting and build manifest.
    let mut charset = BTreeSet::<char>::new();
    for c in ' '..='~' {
        charset.insert(c);
    }
    for c in ['。', '、', '・', 'ー', '「', '」', '（', '）', '？', '！', '゛', '゜', '々', '〜', '書'] {
        charset.insert(c);
    }

    let mut manifest_entries = Vec::new();
    let mut total_bytes = 0usize;
    let mut total_sentences = 0u32;

    for lvl in JlptLevel::ALL {
        let items = items_by_level.remove(&lvl).unwrap_or_default();
        let mut kanji_count = 0usize;
        let mut sentence_items = 0usize;
        for it in &items {
            for c in it.literal.chars() {
                charset.insert(c);
            }
            for r in it.onyomi.iter().chain(&it.kunyomi) {
                for c in r.chars() {
                    charset.insert(c);
                }
            }
            if let Some(rad) = &it.radical {
                for c in rad.chars() {
                    charset.insert(c);
                }
            }
            for comp in &it.components {
                for c in comp.chars() {
                    charset.insert(c);
                }
            }
            if let Some(f) = &it.formation {
                for c in f.chars() {
                    charset.insert(c);
                }
            }
            for d in &it.distractors {
                for c in d.chars() {
                    charset.insert(c);
                }
            }
            for s in &it.sentences {
                for c in s.jp_text.chars() {
                    charset.insert(c);
                }
                for tok in &s.tokens {
                    if let Some(r) = &tok.reading {
                        for c in r.chars() {
                            charset.insert(c);
                        }
                    }
                }
            }
            if it.kind == ItemKind::Kanji {
                kanji_count += 1;
            }
            if !it.sentences.is_empty() {
                sentence_items += 1;
            }
            total_sentences += it.sentences.len() as u32;

            manifest_entries.push(ManifestEntry {
                id: it.id,
                literal: it.literal.clone(),
                stage: it.stage,
                kind: it.kind,
                primary_reading: it.primary_reading(),
                primary_meaning: it.primary_meaning().to_string(),
                stroke_count: it.stroke_count,
                order_index: it.order_index,
                frequency: it.frequency,
            });
        }

        let pack = LevelPack {
            schema_version: CurriculumManifest::CURRENT_SCHEMA,
            level: lvl,
            items,
        };
        let encoded = encode_pack(&pack).map_err(|e| format!("encode {lvl}: {e}"))?;
        let pack_path = out_dir.join(lvl.pack_filename());
        fs::write(&pack_path, &encoded)
            .map_err(|e| format!("write {}: {e}", pack_path.display()))?;
        total_bytes += encoded.len();
        println!(
            "    {lvl}: {} total items ({kanji_count} kanji, {sentence_items} with contexts) -> {:.1} KB",
            pack.items.len(),
            encoded.len() as f64 / 1024.0
        );
    }

    let manifest = CurriculumManifest {
        schema_version: CurriculumManifest::CURRENT_SCHEMA,
        generated_at: Utc::now().to_rfc3339(),
        entries: manifest_entries,
        total_sentences,
    };
    let m_bytes = encode_manifest(&manifest).map_err(|e| format!("encode manifest: {e}"))?;
    let m_path = out_dir.join("manifest.bin.gz");
    fs::write(&m_path, &m_bytes).map_err(|e| format!("write {}: {e}", m_path.display()))?;
    total_bytes += m_bytes.len();
    println!(
        "    manifest: {} entries, {} contexts -> {:.1} KB",
        manifest.entries.len(),
        manifest.total_sentences,
        m_bytes.len() as f64 / 1024.0
    );
    println!(
        "TOTAL compressed offline curriculum size: {:.2} MB",
        total_bytes as f64 / (1024.0 * 1024.0)
    );

    let charset_str: String = charset.into_iter().collect();
    fs::write(cache_dir.join("charset.txt"), charset_str)
        .map_err(|e| format!("write charset.txt: {e}"))?;
    println!("    wrote .data-cache/charset.txt for font subsetting");

    Ok(())
}
