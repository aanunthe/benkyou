use chrono::{Duration, NaiveDate, Utc};
use kanji_core::{
    decode_manifest, decode_pack, evaluate_stroke, reading_matches, resample_stroke,
    romaji_to_hiragana, summarize_level, upcoming_jlpt_dates, CardKey, CardProgress,
    CertificationPlan, CurriculumManifest, CurriculumStage, FsrsMemory, ItemKind, JlptLevel,
    ProgressSnapshot, ReviewRating, SkillTrack, SrsEngine, StrokeErrorKind, StudyItem,
    WritingScaffold, GATE_THRESHOLD,
};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

fn data_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../kanji-app/assets/data")
}

fn load_all_items() -> (CurriculumManifest, HashMap<String, StudyItem>) {
    let manifest_bytes = fs::read(data_dir().join("manifest.bin.gz")).expect("manifest exists");
    let manifest = decode_manifest(&manifest_bytes).expect("manifest decodes");
    let mut map = HashMap::new();
    for lvl in JlptLevel::ALL {
        let bytes = fs::read(data_dir().join(lvl.pack_filename())).expect("pack exists");
        let pack = decode_pack(&bytes).expect("pack decodes");
        assert_eq!(pack.level, lvl);
        for it in pack.items {
            map.insert(format!("{:?}:{}", it.stage, it.literal), it);
        }
    }
    (manifest, map)
}

fn jitter_points(pts: &[[f32; 2]], amp: f32) -> Vec<[f32; 2]> {
    // Smooth low-frequency hand drift (realistic finger motion, not 40-Hz sawtooth jitter).
    let n = pts.len().max(1) as f32;
    pts.iter()
        .enumerate()
        .map(|(i, p)| {
            let t = i as f32 / n;
            let dx = amp * (t * std::f32::consts::TAU).sin() * 0.6;
            let dy = amp * (t * std::f32::consts::PI).cos() * 0.6;
            [(p[0] + dx).clamp(0.0, 1.0), (p[1] + dy).clamp(0.0, 1.0)]
        })
        .collect()
}

#[test]
fn romaji_to_kana_comprehensive() {
    assert_eq!(romaji_to_hiragana("taberu"), "たべる");
    assert_eq!(romaji_to_hiragana("katta"), "かった");
    assert_eq!(romaji_to_hiragana("kippu"), "きっぷ");
    assert_eq!(romaji_to_hiragana("sha"), "しゃ");
    assert_eq!(romaji_to_hiragana("chotto"), "ちょっと");
    assert_eq!(romaji_to_hiragana("ryokou"), "りょこう");
    assert_eq!(romaji_to_hiragana("gakkou"), "がっこう");
    assert_eq!(romaji_to_hiragana("konnichiwa"), "こんにちわ");
    assert_eq!(romaji_to_hiragana("shimbun"), "しんぶん");
    assert_eq!(romaji_to_hiragana("n'a"), "んあ");
    assert_eq!(romaji_to_hiragana("wo"), "を");
    assert_eq!(romaji_to_hiragana("sya"), "しゃ");
    assert_eq!(romaji_to_hiragana("ti"), "ち");
    assert_eq!(romaji_to_hiragana("tu"), "つ");
    assert_eq!(romaji_to_hiragana("hu"), "ふ");

    assert!(reading_matches("taberu", "たべる"));
    assert!(reading_matches("TABERU", "タベル"));
    assert!(reading_matches("た.べる", "たべる"));
    assert!(reading_matches("ko-hi-", "コーヒー"));
    assert!(reading_matches("pa-thi-", "パーティー"));
    assert!(reading_matches("dhina-", "ディナー"));
    assert!(reading_matches("who-ta-", "ウォーター"));
    assert!(reading_matches("tsua-", "ツアー"));
    assert!(!reading_matches("nomu", "たべる"));

    let multi = vec!["にち".to_string(), "じつ".to_string(), "ひ".to_string()];
    assert!(kanji_core::reading_matches_any("にち", &multi));
    assert!(kanji_core::reading_matches_any("じつ", &multi));
    assert!(kanji_core::reading_matches_any("hi", &multi));
    assert!(!kanji_core::reading_matches_any("みず", &multi));
    assert!(!kanji_core::reading_matches_any("", &multi));
}

#[test]
fn fsrs_dual_tracks_and_strict_80_gate() {
    let (manifest, _) = load_all_items();
    let now = Utc::now();
    let hira_entries = manifest.entries_in_stage(CurriculumStage::N5Hiragana);
    assert!(hira_entries.len() >= 46);

    let mut snap = ProgressSnapshot::default();
    assert!(snap.is_stage_unlocked(&manifest, CurriculumStage::N5Hiragana));
    assert!(!snap.is_stage_unlocked(&manifest, CurriculumStage::N5Katakana));
    assert!(!snap.is_stage_unlocked(&manifest, CurriculumStage::N5Kanji));
    assert!(!snap.is_stage_unlocked(&manifest, CurriculumStage::N4Kanji));

    // Advance all hiragana items to stability just below 80% gate.
    for e in &hira_entries {
        let low = CardProgress {
            key: CardKey::new(e.id, SkillTrack::ContextReading),
            learned_at: now,
            fsrs_state: Some(FsrsMemory {
                stability: 8.0,
                difficulty: 4.5,
            }),
            due_at: now + Duration::days(8),
            reps: 3,
            lapses: 0,
            last_reviewed_at: Some(now),
        };
        snap.cards.insert(low.key, low);
        if e.has_writing_track() {
            let low_w = CardProgress {
                key: CardKey::new(e.id, SkillTrack::Writing),
                learned_at: now,
                fsrs_state: Some(FsrsMemory {
                    stability: 8.0,
                    difficulty: 4.5,
                }),
                due_at: now + Duration::days(8),
                reps: 3,
                lapses: 0,
                last_reviewed_at: Some(now),
            };
            snap.cards.insert(low_w.key, low_w);
        }
    }
    let r_low = snap.stage_readiness(&manifest, CurriculumStage::N5Hiragana);
    assert!(
        r_low < GATE_THRESHOLD,
        "expected readiness < 80%, got {r_low}"
    );
    assert!(!snap.is_stage_unlocked(&manifest, CurriculumStage::N5Katakana));

    // Boost stability to 16d -> Retained (>= 85% readiness) -> Katakana unlocks strictly.
    for c in snap.cards.values_mut() {
        c.fsrs_state = Some(FsrsMemory {
            stability: 16.0,
            difficulty: 4.0,
        });
    }
    assert!(snap.stage_readiness(&manifest, CurriculumStage::N5Hiragana) >= GATE_THRESHOLD);
    assert!(snap.is_stage_unlocked(&manifest, CurriculumStage::N5Katakana));
    assert!(!snap.is_stage_unlocked(&manifest, CurriculumStage::N5Kanji));

    // Verify FSRS scheduler advances independent tracks cleanly.
    let first = hira_entries[0];
    let engine = SrsEngine::default();
    let w0 = CardProgress::newly_learned(CardKey::new(first.id, SkillTrack::Writing), now);
    let (w1, log1) = engine.review(&w0, ReviewRating::Good, 0, now);
    assert_eq!(w1.reps, 1);
    assert!(w1.stability() > 0.0);
    assert!(w1.due_at > now);
    assert_eq!(log1.key.track, SkillTrack::Writing);

    // Check WritingScaffold progression:
    // unseen -> Trace, newly learned (reps=0) -> StartHint, Again -> Trace,
    // Hard -> StartHint, Good/Easy ("good to go") -> BlankRecall (zero assistance).
    let (w_again, _) = engine.review(&w0, ReviewRating::Again, 3, now);
    let (w_hard, _) = engine.review(&w0, ReviewRating::Hard, 1, now);
    assert_eq!(WritingScaffold::from_progress(None), WritingScaffold::Trace);
    assert_eq!(
        WritingScaffold::from_progress(Some(&w0)),
        WritingScaffold::StartHint
    );
    assert_eq!(
        WritingScaffold::from_progress(Some(&w_again)),
        WritingScaffold::Trace
    );
    assert_eq!(
        WritingScaffold::from_progress(Some(&w_hard)),
        WritingScaffold::StartHint
    );
    assert_eq!(
        WritingScaffold::from_progress(Some(&w1)),
        WritingScaffold::BlankRecall
    );

    let lvl_sum = summarize_level(&manifest, &snap, JlptLevel::N5, now);
    assert_eq!(lvl_sum.stages.len(), 3);
}

#[test]
fn upcoming_exam_dates_are_future() {
    let today = NaiveDate::from_ymd_opt(2026, 12, 28).unwrap();
    let dates = upcoming_jlpt_dates(today, 4);
    assert_eq!(dates.len(), 4);
    assert!(dates.iter().all(|&d| d > today));
    let plan = CertificationPlan::new(
        JlptLevel::N5,
        NaiveDate::from_ymd_opt(2027, 7, 4).unwrap(),
        Utc::now(),
    );
    assert_eq!(plan.target_level, JlptLevel::N5);
}

#[test]
fn real_kanjivg_stroke_matcher_and_pack_integrity() {
    let (manifest, items) = load_all_items();

    // Verify canonical Waller JLPT kanji counts across all 5 tiers.
    let count_kind = |stage, kind| {
        manifest
            .entries_in_stage(stage)
            .into_iter()
            .filter(|e| e.kind == kind)
            .count()
    };
    assert_eq!(count_kind(CurriculumStage::N5Hiragana, ItemKind::Hiragana), 46);
    assert_eq!(count_kind(CurriculumStage::N5Katakana, ItemKind::Katakana), 49); // 46 + ー + ゛ + ゜
    assert_eq!(count_kind(CurriculumStage::N5Kanji, ItemKind::Kanji), 79);
    assert_eq!(count_kind(CurriculumStage::N4Kanji, ItemKind::Kanji), 166);
    assert_eq!(count_kind(CurriculumStage::N3Kanji, ItemKind::Kanji), 367);
    assert_eq!(count_kind(CurriculumStage::N2Kanji, ItemKind::Kanji), 367);
    assert_eq!(count_kind(CurriculumStage::N1Kanji, ItemKind::Kanji), 1232);

    // Verify expanded kana drills & JMdict kanji + kana-only core vocabulary bank.
    let drill_count = manifest
        .entries
        .iter()
        .filter(|e| e.kind == ItemKind::KanaDrill)
        .count();
    assert!(drill_count >= 100, "expected >=100 kana drills, got {drill_count}");

    let vocab_count = manifest
        .entries
        .iter()
        .filter(|e| e.kind == ItemKind::Vocab)
        .count();
    assert!(vocab_count >= 3_800, "expected >=3800 vocab items, got {vocab_count}");
    let is_kanji_char = |c: char| ('\u{4E00}'..='\u{9FFF}').contains(&c) || ('\u{3400}'..='\u{4DBF}').contains(&c);
    let kana_vocab_count = items
        .values()
        .filter(|it| it.kind == ItemKind::Vocab && !it.literal.chars().any(is_kanji_char))
        .count();
    let kanji_vocab_count = items
        .values()
        .filter(|it| it.kind == ItemKind::Vocab && it.literal.chars().any(is_kanji_char))
        .count();
    assert!(
        kana_vocab_count >= 550,
        "expected >=550 pure-kana vocab items, got {kana_vocab_count}"
    );
    assert!(
        kanji_vocab_count >= 3_200,
        "expected >=3200 kanji vocab items, got {kanji_vocab_count}"
    );
    assert!(
        manifest.total_sentences >= 23_000,
        "expected >=23000 contextual examples, got {}",
        manifest.total_sentences
    );
    for v in items.values().filter(|it| it.kind == ItemKind::Vocab) {
        assert!(!v.has_writing_track(), "vocab {} must not have writing track", v.literal);
        assert_eq!(v.primary_track(), SkillTrack::ContextReading);
        assert!(!v.primary_reading().is_empty(), "vocab {} missing reading", v.literal);
        assert!(!v.primary_meaning().is_empty(), "vocab {} missing meaning", v.literal);
        assert!(!v.sentences.is_empty(), "vocab {} missing sentence/gloss", v.literal);
        for s in &v.sentences {
            assert!(
                s.tokens.iter().any(|t| t.is_target),
                "vocab {} sentence missing target token",
                v.literal
            );
            assert!(!s.en_text.is_empty(), "vocab {} sentence missing English", v.literal);
        }
    }

    // Verify all 46 Hiragana and 47 Katakana gojuon items carry >=3 bilingual contexts.
    for k in items.values().filter(|it| {
        it.kind == ItemKind::Hiragana
            || (it.kind == ItemKind::Katakana && it.literal != "゛" && it.literal != "゜")
    }) {
        assert!(
            k.sentences.len() >= 3,
            "kana {} expected >=3 contexts, got {}",
            k.literal,
            k.sentences.len()
        );
        for s in &k.sentences {
            assert!(
                s.tokens.iter().any(|t| t.is_target),
                "kana {} sentence '{}' missing target token",
                k.literal,
                s.jp_text
            );
            assert!(!s.en_text.is_empty(), "kana {} sentence missing English", k.literal);
        }
    }

    // Verify zero duplicate (stage, kind, literal) entries across the entire manifest.
    let mut seen_entries = std::collections::HashSet::new();
    for e in &manifest.entries {
        assert!(
            seen_entries.insert((e.stage, e.kind, e.literal.as_str())),
            "duplicate manifest entry: {:?} {:?} {}",
            e.stage,
            e.kind,
            e.literal
        );
    }

    // Verify open-source JLPT N5-N1 grammar curriculum (500 items, 0 duplicates, 3 distinct cloze examples each).
    let grammar_count = manifest
        .entries
        .iter()
        .filter(|e| e.kind == ItemKind::Grammar)
        .count();
    assert!(grammar_count >= 500, "expected >=500 grammar items, got {grammar_count}");
    let mut seen_patterns = std::collections::HashSet::new();
    for g_entry in manifest.entries.iter().filter(|e| e.kind == ItemKind::Grammar) {
        assert!(
            seen_patterns.insert(g_entry.literal.as_str()),
            "duplicate grammar pattern: {}",
            g_entry.literal
        );
    }
    let grammar_samples: Vec<_> = items
        .values()
        .filter(|it| it.kind == ItemKind::Grammar)
        .collect();
    assert_eq!(grammar_samples.len(), grammar_count);
    let mut total_grammar_sents = 0usize;
    for g in &grammar_samples {
        assert!(!g.has_writing_track(), "grammar {} must not have writing track", g.literal);
        assert_eq!(g.primary_track(), SkillTrack::Grammar);
        assert!(g.formation.is_some(), "grammar {} missing formation", g.literal);
        assert_eq!(g.distractors.len(), 3, "grammar {} needs 3 distractors", g.literal);
        assert_eq!(g.sentences.len(), 3, "grammar {} needs 3 examples", g.literal);
        let mut unique_jp = std::collections::HashSet::new();
        for s in &g.sentences {
            assert!(
                unique_jp.insert(s.jp_text.as_str()),
                "grammar {} has duplicate example sentence: {}",
                g.literal,
                s.jp_text
            );
            assert!(
                s.tokens.iter().any(|t| t.is_target),
                "grammar {} sentence missing cloze target token",
                g.literal
            );
            assert!(!s.en_text.is_empty(), "grammar {} missing English translation", g.literal);
            total_grammar_sents += 1;
        }
    }
    assert!(
        total_grammar_sents >= 1_500,
        "expected >=1500 grammar cloze sentences, got {total_grammar_sents}"
    );

    let targets = [
        ("N5Kanji", "一"),
        ("N5Kanji", "日"),
        ("N5Kanji", "木"),
        ("N5Kanji", "語"),
        ("N5Hiragana", "あ"),
        ("N5Hiragana", "ぬ"),
        ("N5Hiragana", "を"),
        ("N5Katakana", "シ"),
        ("N5Katakana", "ツ"),
        ("N5Katakana", "゛"),
        ("N5Katakana", "゜"),
    ];

    // Also stress-test the highest-stroke-count N1 kanji in the compiled pack.
    let hardest_n1 = items
        .values()
        .filter(|it| it.stage == CurriculumStage::N1Kanji)
        .max_by_key(|it| it.strokes.len())
        .expect("N1 kanji present");
    assert!(hardest_n1.strokes.len() >= 20, "expected >=20 stroke N1 kanji");
    for (idx, stroke) in hardest_n1.strokes.iter().enumerate() {
        let ref_res = resample_stroke(stroke, 40);
        let jittered = jitter_points(&ref_res.points, 0.015);
        let ev = evaluate_stroke(&jittered, &hardest_n1.strokes, idx, WritingScaffold::BlankRecall);
        assert!(
            ev.accepted,
            "hardest N1 {} stroke #{idx} failed: {:?}",
            hardest_n1.literal, ev
        );
    }

    for (stage_name, glyph) in targets {
        let key = format!("{stage_name}:{glyph}");
        let item = items
            .get(&key)
            .unwrap_or_else(|| panic!("missing item {key}"));
        assert!(!item.strokes.is_empty(), "{key} must have strokes");

        // Every canonical stroke (with slight realistic human jitter) must PASS in Trace and BlankRecall.
        for (idx, stroke) in item.strokes.iter().enumerate() {
            let ref_res = resample_stroke(stroke, 40);
            let jittered = jitter_points(&ref_res.points, 0.015);
            let ev_trace =
                evaluate_stroke(&jittered, &item.strokes, idx, WritingScaffold::Trace);
            assert!(
                ev_trace.accepted,
                "{key} stroke #{idx} jittered trace failed: {:?}",
                ev_trace
            );
            let ev_blank =
                evaluate_stroke(&jittered, &item.strokes, idx, WritingScaffold::BlankRecall);
            assert!(
                ev_blank.accepted,
                "{key} stroke #{idx} jittered blank failed: {:?}",
                ev_blank
            );
        }
    }

    // Reversed stroke on `一` must report WrongDirection.
    let ichi = items.get("N5Kanji:一").unwrap();
    let mut rev = resample_stroke(&ichi.strokes[0], 32).points;
    rev.reverse();
    let ev_rev = evaluate_stroke(&rev, &ichi.strokes, 0, WritingScaffold::Trace);
    assert!(!ev_rev.accepted);
    assert_eq!(ev_rev.error, Some(StrokeErrorKind::WrongDirection));

    // Swapped stroke order on `日` (drawing stroke 2 instead of stroke 1) must report WrongOrder.
    let nichi = items.get("N5Kanji:日").unwrap();
    let stroke2 = resample_stroke(&nichi.strokes[1], 32).points;
    let ev_ord = evaluate_stroke(&stroke2, &nichi.strokes, 0, WritingScaffold::Trace);
    assert!(!ev_ord.accepted);
    assert!(
        matches!(
            ev_ord.error,
            Some(StrokeErrorKind::WrongOrder {
                expected_index: 0,
                matched_index: 1
            })
        ),
        "expected WrongOrder on 日 stroke 2 drawn first, got {:?}",
        ev_ord
    );

    // Wild scribble far from stroke must fail.
    let wild = vec![[0.05, 0.95], [0.15, 0.92], [0.25, 0.98], [0.95, 0.05]];
    let ev_wild = evaluate_stroke(&wild, &ichi.strokes, 0, WritingScaffold::BlankRecall);
    assert!(!ev_wild.accepted);

    // Verify kanji reading diversity across iconic multi-reading kanji & overall dual-reading corpus.
    for glyph in ["日", "生", "行", "上", "下", "大", "人", "食", "見", "出"] {
        let k = items
            .values()
            .find(|it| it.kind == ItemKind::Kanji && it.literal == glyph)
            .unwrap_or_else(|| panic!("missing iconic kanji {glyph}"));
        assert!(
            k.all_valid_readings().len() >= 2,
            "iconic kanji {glyph} expected >=2 valid readings"
        );
        let distinct_sent_readings: std::collections::HashSet<String> = k
            .sentences
            .iter()
            .map(|s| kanji_core::normalize_reading(&s.target_reading))
            .filter(|r| !r.is_empty())
            .collect();
        assert!(
            distinct_sent_readings.len() >= 2,
            "iconic kanji {glyph} expected >=2 distinct sentence readings, got {:?}",
            distinct_sent_readings
        );
    }

    let mut dual_total = 0usize;
    let mut dual_diverse = 0usize;
    for k in items.values().filter(|it| {
        it.kind == ItemKind::Kanji
            && !it.onyomi.is_empty()
            && !it.kunyomi.is_empty()
            && it.sentences.len() >= 3
    }) {
        dual_total += 1;
        let distinct: std::collections::HashSet<String> = k
            .sentences
            .iter()
            .map(|s| kanji_core::normalize_reading(&s.target_reading))
            .filter(|r| !r.is_empty())
            .collect();
        if distinct.len() >= 2 {
            dual_diverse += 1;
        }
    }
    let ratio = if dual_total == 0 {
        0.0
    } else {
        dual_diverse as f64 / dual_total as f64
    };
    assert!(
        ratio >= 0.70,
        "expected >=70% dual-reading kanji to cover >=2 distinct readings, got {dual_diverse}/{dual_total} ({:.1}%)",
        ratio * 100.0
    );
}

#[test]
fn adaptive_timing_engine_and_no_skip_gating() {
    use kanji_core::{
        build_adaptive_session, build_intensive_drill, AdaptiveProfile, FluencyTier,
    };

    let (manifest, _) = load_all_items();
    let now = Utc::now();
    let snap = ProgressSnapshot::default();

    // Fast, clean attempts infer Accelerated fluency and silently upgrade Good -> Easy,
    // yet N5Katakana stays strictly locked below 80% readiness (never skipped).
    let mut fast = AdaptiveProfile::default();
    for _ in 0..5 {
        fast.record_attempt(
            CurriculumStage::N5Hiragana,
            SkillTrack::Writing,
            2400,
            3,
            0,
            ReviewRating::Good,
        );
    }
    assert_eq!(
        fast.stage_fluency(CurriculumStage::N5Hiragana),
        FluencyTier::Accelerated
    );
    assert_eq!(fast.new_items_budget(CurriculumStage::N5Hiragana), 24);
    assert_eq!(
        fast.effective_rating(
            CurriculumStage::N5Hiragana,
            SkillTrack::Writing,
            2400,
            3,
            0,
            ReviewRating::Good
        ),
        ReviewRating::Easy
    );
    assert!(!snap.is_stage_unlocked(&manifest, CurriculumStage::N5Katakana));
    let fast_sess = build_adaptive_session(&manifest, &snap, &fast, None, now, 40);
    assert!(!fast_sess.cards.is_empty());
    assert!(fast_sess
        .cards
        .iter()
        .all(|c| c.stage == CurriculumStage::N5Hiragana));

    // Slow, mistake-prone attempts infer Novice fluency with smaller new batch and heavier reinforcement.
    let mut slow = AdaptiveProfile::default();
    for _ in 0..3 {
        slow.record_attempt(
            CurriculumStage::N5Hiragana,
            SkillTrack::Writing,
            22_000,
            3,
            2,
            ReviewRating::Again,
        );
    }
    assert_eq!(
        slow.stage_fluency(CurriculumStage::N5Hiragana),
        FluencyTier::Novice
    );
    assert_eq!(slow.new_items_budget(CurriculumStage::N5Hiragana), 4);
    assert_eq!(slow.reinforcement_budget(CurriculumStage::N5Hiragana), 8);

    // Intensive drill is never empty even for a brand-new learner.
    let drill = build_intensive_drill(&manifest, &snap, &slow, None, now, 12);
    assert_eq!(drill.cards.len(), 12);
    assert!(drill
        .cards
        .iter()
        .all(|c| c.stage == CurriculumStage::N5Hiragana));

    // Multi-angle recall: peer distractors, angle progression, grammar production, weak-spot gauntlet.
    use kanji_core::{build_peer_distractors, build_weak_spot_gauntlet, pick_recall_angle, RecallAngle};
    let hira_entries = manifest.entries_in_stage(CurriculumStage::N5Hiragana);
    let target = hira_entries[0];
    let peers = build_peer_distractors(&manifest, target, 3);
    assert_eq!(peers.len(), 3);
    assert!(peers.iter().all(|p| p != &target.literal));

    let mk_card = |id, track, reps, lapses, stability| CardProgress {
        key: CardKey::new(id, track),
        learned_at: now,
        fsrs_state: Some(FsrsMemory {
            stability,
            difficulty: 5.0,
        }),
        due_at: now + Duration::days(3),
        reps,
        lapses,
        last_reviewed_at: Some(now),
    };
    // Hiragana single-character items must never enter MeaningToReading or leak their own glyph.
    assert_eq!(pick_recall_angle(target, &mk_card(target.id, SkillTrack::ContextReading, 0, 0, 1.0), &fast), RecallAngle::Standard);
    assert_eq!(pick_recall_angle(target, &mk_card(target.id, SkillTrack::ContextReading, 1, 0, 2.0), &fast), RecallAngle::ReadingToCharacter);
    assert_eq!(pick_recall_angle(target, &mk_card(target.id, SkillTrack::ContextReading, 2, 0, 3.0), &fast), RecallAngle::ReadingToCharacter);

    let kanji_target = manifest
        .entries_in_stage(CurriculumStage::N5Kanji)
        .into_iter()
        .find(|e| e.kind == ItemKind::Kanji)
        .unwrap();
    assert_eq!(pick_recall_angle(kanji_target, &mk_card(kanji_target.id, SkillTrack::ContextReading, 0, 0, 1.0), &fast), RecallAngle::Standard);
    assert_eq!(pick_recall_angle(kanji_target, &mk_card(kanji_target.id, SkillTrack::ContextReading, 1, 0, 2.0), &fast), RecallAngle::ReadingToCharacter);
    assert_eq!(pick_recall_angle(kanji_target, &mk_card(kanji_target.id, SkillTrack::ContextReading, 2, 0, 3.0), &fast), RecallAngle::MeaningToReading);

    let g_entry = manifest.entries.iter().find(|e| e.kind == ItemKind::Grammar).unwrap();
    assert_eq!(
        pick_recall_angle(g_entry, &mk_card(g_entry.id, SkillTrack::Grammar, 2, 0, 3.0), &slow),
        RecallAngle::GrammarProduction
    );

    let mut snap_g = ProgressSnapshot::default();
    let weak_id = hira_entries[1].id;
    let strong_id = hira_entries[2].id;
    snap_g.cards.insert(
        CardKey::new(weak_id, SkillTrack::ContextReading),
        mk_card(weak_id, SkillTrack::ContextReading, 3, 4, 1.2),
    );
    snap_g.cards.insert(
        CardKey::new(strong_id, SkillTrack::ContextReading),
        mk_card(strong_id, SkillTrack::ContextReading, 5, 0, 18.0),
    );
    let gauntlet = build_weak_spot_gauntlet(&manifest, &snap_g, &slow, 10);
    assert_eq!(gauntlet.cards.len(), 2);
    assert_eq!(gauntlet.cards[0].item_id, weak_id);
    assert_eq!(gauntlet.cards[0].angle, RecallAngle::ReadingToCharacter);

    // Unlock N5Kanji through real 80% retention of N5Hiragana and N5Katakana.
    let mut snap_k = ProgressSnapshot::default();
    for st in [CurriculumStage::N5Hiragana, CurriculumStage::N5Katakana] {
        for e in manifest.entries_in_stage(st) {
            snap_k.cards.insert(
                CardKey::new(e.id, e.primary_track()),
                mk_card(e.id, e.primary_track(), 5, 0, 20.0),
            );
            if e.has_writing_track() {
                snap_k.cards.insert(
                    CardKey::new(e.id, SkillTrack::Writing),
                    mk_card(e.id, SkillTrack::Writing, 5, 0, 20.0),
                );
            }
        }
    }
    snap_k.cards.insert(
        CardKey::new(kanji_target.id, SkillTrack::ContextReading),
        mk_card(kanji_target.id, SkillTrack::ContextReading, 3, 4, 1.2),
    );
    let k_gauntlet = build_weak_spot_gauntlet(&manifest, &snap_k, &slow, 10);
    assert_eq!(k_gauntlet.cards[0].item_id, kanji_target.id);
    assert_eq!(k_gauntlet.cards[0].angle, RecallAngle::MeaningToReading);

    // Per-tier timing calibration: N1 kanji gets 1.4x headroom over N5 kana.
    assert!((AdaptiveProfile::stage_time_multiplier(CurriculumStage::N5Hiragana) - 1.0).abs() < 1e-4);
    assert!((AdaptiveProfile::stage_time_multiplier(CurriculumStage::N1Kanji) - 1.4).abs() < 1e-4);
    let mut n1_fast = AdaptiveProfile::default();
    let mut n5_same_speed = AdaptiveProfile::default();
    // 2600 ms/stroke is fast for N1 (<= 2200 * 1.4 = 3080) but NOT fast for N5 kana (<= 2200).
    for _ in 0..5 {
        n1_fast.record_attempt(
            CurriculumStage::N1Kanji,
            SkillTrack::Writing,
            26_000,
            10,
            0,
            ReviewRating::Good,
        );
        n5_same_speed.record_attempt(
            CurriculumStage::N5Hiragana,
            SkillTrack::Writing,
            26_000,
            10,
            0,
            ReviewRating::Good,
        );
    }
    assert_eq!(n1_fast.stage_fluency(CurriculumStage::N1Kanji), FluencyTier::Accelerated);
    assert_eq!(n5_same_speed.stage_fluency(CurriculumStage::N5Hiragana), FluencyTier::Proficient);
}

#[test]
fn conjugation_engine_and_confusable_matrix() {
    use kanji_core::{
        build_adaptive_session, build_conjugation_drill, build_peer_distractors, confusable_peers,
        confusable_tip, conjugate, AdaptiveProfile, ConjugationForm, WordClass, LEXEME_BANK,
    };

    let find_lex = |k: &str| {
        LEXEME_BANK
            .iter()
            .copied()
            .find(|l| l.dict_kanji == k)
            .unwrap_or_else(|| panic!("missing lexeme {k}"))
    };

    // Irregular and exception forms.
    let kau = find_lex("買う");
    assert_eq!(conjugate(&kau, ConjugationForm::Negative).unwrap().kana, "かわない");
    let iku = find_lex("行く");
    assert_eq!(conjugate(&iku, ConjugationForm::TeForm).unwrap().kana, "いって");
    assert_eq!(conjugate(&iku, ConjugationForm::Past).unwrap().kana, "いった");
    assert_eq!(conjugate(&iku, ConjugationForm::ConditionalTara).unwrap().kana, "いったら");
    let aru = find_lex("ある");
    assert_eq!(conjugate(&aru, ConjugationForm::Negative).unwrap().kana, "ない");
    assert_eq!(conjugate(&aru, ConjugationForm::PoliteNegative).unwrap().kana, "ありません");
    assert!(conjugate(&aru, ConjugationForm::Passive).is_none());
    let suru = find_lex("する");
    assert_eq!(conjugate(&suru, ConjugationForm::Potential).unwrap().kana, "できる");
    assert_eq!(conjugate(&suru, ConjugationForm::Imperative).unwrap().alt_kana.as_deref(), Some("せよ"));
    let kuru = find_lex("来る");
    assert_eq!(conjugate(&kuru, ConjugationForm::Negative).unwrap().kana, "こない");
    assert_eq!(conjugate(&kuru, ConjugationForm::Past).unwrap().kana, "きた");
    assert_eq!(conjugate(&kuru, ConjugationForm::ConditionalBa).unwrap().kana, "くれば");
    assert_eq!(conjugate(&kuru, ConjugationForm::CausativePassive).unwrap().kana, "こさせられる");
    let ii = find_lex("いい");
    assert_eq!(conjugate(&ii, ConjugationForm::Polite).unwrap().alt_kana.as_deref(), Some("よいです"));
    assert_eq!(conjugate(&ii, ConjugationForm::Negative).unwrap().kana, "よくない");
    assert_eq!(conjugate(&ii, ConjugationForm::Past).unwrap().kana, "よかった");
    assert_eq!(conjugate(&ii, ConjugationForm::TeForm).unwrap().kana, "よくて");
    assert_eq!(conjugate(&ii, ConjugationForm::ConditionalBa).unwrap().kana, "よければ");
    let shizuka = find_lex("静か");
    assert_eq!(conjugate(&shizuka, ConjugationForm::Negative).unwrap().kana, "しずかじゃない");
    assert_eq!(conjugate(&shizuka, ConjugationForm::Negative).unwrap().alt_kana.as_deref(), Some("しずかではない"));

    // Causative-passive contracted form for non-す godan.
    let write_v = find_lex("書く");
    let cp = conjugate(&write_v, ConjugationForm::CausativePassive).unwrap();
    assert_eq!(cp.kana, "かかせられる");
    assert_eq!(cp.alt_kana.as_deref(), Some("かかされる"));

    // N5 drill strictly scopes lexemes and forms.
    let n5_drill = build_conjugation_drill(JlptLevel::N5, 12345, 20);
    assert_eq!(n5_drill.len(), 20);
    assert!(n5_drill.iter().all(|p| p.level == JlptLevel::N5 && p.form.min_level() == JlptLevel::N5));
    let sample = &n5_drill[0];
    assert!(sample.matches_input(&sample.expected_kana));
    assert!(sample.matches_input(&sample.expected_kanji));
    assert!(!sample.matches_input("ぜんぜんちがう"));

    // Every lexeme x applicable form produces non-empty output (except inanimate ある impossible forms).
    assert!(
        LEXEME_BANK.len() >= 180,
        "expected >=180 lexemes in LEXEME_BANK, got {}",
        LEXEME_BANK.len()
    );
    let mut seen_lex = std::collections::HashSet::new();
    let mut lex_levels = std::collections::HashSet::new();
    for l in LEXEME_BANK {
        assert!(
            seen_lex.insert(l.dict_kanji),
            "duplicate lexeme in LEXEME_BANK: {}",
            l.dict_kanji
        );
        lex_levels.insert(l.level);
        for f in ConjugationForm::ALL {
            let res = conjugate(l, f);
            let aru_na = l.dict_kana == "ある"
                && matches!(
                    f,
                    ConjugationForm::Desiderative
                        | ConjugationForm::TeNegative
                        | ConjugationForm::Passive
                        | ConjugationForm::Causative
                        | ConjugationForm::CausativePassive
                );
            if !f.applicable_to(l.class) || aru_na {
                assert!(res.is_none(), "expected None for {:?} on {}", f, l.dict_kanji);
            } else {
                let r = res.unwrap_or_else(|| panic!("missing {:?} for {}", f, l.dict_kanji));
                assert!(!r.kanji.is_empty() && !r.kana.is_empty());
            }
        }
        if l.class == WordClass::Godan {
            assert!(l.dict_kana.ends_with(|c| "うくぐすつぬぶむる".contains(c)));
        }
    }
    assert_eq!(lex_levels.len(), 5, "expected all 5 JLPT tiers in LEXEME_BANK");

    // Exact outputs for all 5 new forms across godan/ichidan/irregular/ある/いい/い-adj/な-adj.
    let taberu = find_lex("食べる");
    let takai = find_lex("高い");
    assert_eq!(conjugate(&kau, ConjugationForm::PolitePast).unwrap().kana, "かいました");
    assert_eq!(conjugate(&kau, ConjugationForm::NegativePast).unwrap().kana, "かわなかった");
    assert_eq!(conjugate(&kau, ConjugationForm::PoliteNegativePast).unwrap().kana, "かいませんでした");
    assert_eq!(conjugate(&kau, ConjugationForm::Desiderative).unwrap().kana, "かいたい");
    assert_eq!(conjugate(&kau, ConjugationForm::TeNegative).unwrap().kana, "かわないで");
    assert_eq!(conjugate(&aru, ConjugationForm::NegativePast).unwrap().kana, "なかった");
    assert_eq!(conjugate(&aru, ConjugationForm::PoliteNegativePast).unwrap().kana, "ありませんでした");
    assert!(conjugate(&aru, ConjugationForm::Desiderative).is_none());
    assert!(conjugate(&aru, ConjugationForm::TeNegative).is_none());
    assert_eq!(conjugate(&taberu, ConjugationForm::PolitePast).unwrap().kana, "たべました");
    assert_eq!(conjugate(&taberu, ConjugationForm::NegativePast).unwrap().kana, "たべなかった");
    assert_eq!(conjugate(&taberu, ConjugationForm::PoliteNegativePast).unwrap().kana, "たべませんでした");
    assert_eq!(conjugate(&taberu, ConjugationForm::Desiderative).unwrap().kana, "たべたい");
    assert_eq!(conjugate(&taberu, ConjugationForm::TeNegative).unwrap().kana, "たべないで");
    assert_eq!(conjugate(&suru, ConjugationForm::PolitePast).unwrap().kana, "しました");
    assert_eq!(conjugate(&suru, ConjugationForm::NegativePast).unwrap().kana, "しなかった");
    assert_eq!(conjugate(&suru, ConjugationForm::PoliteNegativePast).unwrap().kana, "しませんでした");
    assert_eq!(conjugate(&suru, ConjugationForm::Desiderative).unwrap().kana, "したい");
    assert_eq!(conjugate(&suru, ConjugationForm::TeNegative).unwrap().kana, "しないで");
    assert_eq!(conjugate(&kuru, ConjugationForm::PolitePast).unwrap().kana, "きました");
    assert_eq!(conjugate(&kuru, ConjugationForm::NegativePast).unwrap().kana, "こなかった");
    assert_eq!(conjugate(&kuru, ConjugationForm::PoliteNegativePast).unwrap().kana, "きませんでした");
    assert_eq!(conjugate(&kuru, ConjugationForm::Desiderative).unwrap().kana, "きたい");
    assert_eq!(conjugate(&kuru, ConjugationForm::TeNegative).unwrap().kana, "こないで");
    assert_eq!(conjugate(&ii, ConjugationForm::PolitePast).unwrap().kana, "よかったです");
    assert_eq!(conjugate(&ii, ConjugationForm::NegativePast).unwrap().kana, "よくなかった");
    assert_eq!(conjugate(&ii, ConjugationForm::PoliteNegativePast).unwrap().kana, "よくなかったです");
    assert_eq!(conjugate(&ii, ConjugationForm::PoliteNegativePast).unwrap().alt_kana.as_deref(), Some("よくありませんでした"));
    assert_eq!(conjugate(&takai, ConjugationForm::PolitePast).unwrap().kana, "たかかったです");
    assert_eq!(conjugate(&takai, ConjugationForm::NegativePast).unwrap().kana, "たかくなかった");
    assert_eq!(conjugate(&takai, ConjugationForm::PoliteNegativePast).unwrap().alt_kana.as_deref(), Some("たかくありませんでした"));
    assert_eq!(conjugate(&shizuka, ConjugationForm::PolitePast).unwrap().kana, "しずかでした");
    assert_eq!(conjugate(&shizuka, ConjugationForm::NegativePast).unwrap().alt_kana.as_deref(), Some("しずかではなかった"));
    assert_eq!(conjugate(&shizuka, ConjugationForm::PoliteNegativePast).unwrap().alt_kana.as_deref(), Some("しずかではありませんでした"));

    // Per-form weakness memory & adaptive drill boosting "te_form" without duplicate cards.
    use kanji_core::{
        build_conjugation_drill_adaptive, build_keigo_drill, build_transitivity_drill,
        KEIGO_BANK, TRANSITIVITY_PAIRS,
    };
    let mut weak_prof = AdaptiveProfile::default();
    for _ in 0..12 {
        weak_prof.record_conjugation_form_outcome("te_form", false);
    }
    assert_eq!(weak_prof.conjugation_weakness.get("te_form").copied(), Some(10));
    let mut te_base = 0usize;
    let mut te_boosted = 0usize;
    let empty_weak = std::collections::BTreeMap::new();
    for s in 1..=20u64 {
        let base_set = build_conjugation_drill_adaptive(JlptLevel::N5, s * 97, 16, &empty_weak);
        let boost_set = build_conjugation_drill_adaptive(
            JlptLevel::N5,
            s * 97,
            16,
            &weak_prof.conjugation_weakness,
        );
        let mut uniq = std::collections::HashSet::new();
        for p in &boost_set {
            assert!(
                uniq.insert((p.dict_kanji.clone(), p.form)),
                "duplicate card in adaptive conjugation set"
            );
        }
        te_base += base_set.iter().filter(|p| p.form == ConjugationForm::TeForm).count();
        te_boosted += boost_set.iter().filter(|p| p.form == ConjugationForm::TeForm).count();
    }
    assert!(
        te_boosted > te_base,
        "expected weakness boost for te_form: boosted={te_boosted} vs base={te_base}"
    );
    for _ in 0..10 {
        weak_prof.record_conjugation_form_outcome("te_form", true);
    }
    assert!(!weak_prof.conjugation_weakness.contains_key("te_form"));

    // Transitivity pairs (>=55 unique pairs, balanced answers, alternate clozes, exact matching).
    assert!(
        TRANSITIVITY_PAIRS.len() >= 75,
        "expected >=75 transitivity pairs, got {}",
        TRANSITIVITY_PAIRS.len()
    );
    let mut seen_pairs = std::collections::HashSet::new();
    let mut trans_true = 0usize;
    let mut trans_false = 0usize;
    let mut alt_count = 0usize;
    for p in TRANSITIVITY_PAIRS {
        assert!(seen_pairs.insert((p.intransitive_kanji, p.transitive_kanji)));
        assert!(p.cloze_jp.contains("＿＿"));
        assert!(!p.cloze_en.is_empty());
        if p.answer_is_transitive {
            trans_true += 1;
        } else {
            trans_false += 1;
        }
        if let Some((aj, ae, _, an)) = p.alt_cloze {
            assert!(aj.contains("＿＿") && !ae.is_empty() && !an.is_empty());
            alt_count += 1;
        }
    }
    assert!(trans_true >= 24 && trans_false >= 24);
    assert!(alt_count >= 12, "expected >=12 alternate clozes, got {alt_count}");
    let t_drill = build_transitivity_drill(JlptLevel::N5, 42, 16);
    assert!(t_drill.len() >= 8);
    assert!(t_drill.iter().all(|p| p.level == JlptLevel::N5 && p.matches_choice(p.expected_index)));
    assert!(t_drill.iter().all(|p| !p.matches_choice(1 - p.expected_index)));

    // Keigo bank (>=60 entries across all 4 registers & >=38 distinct verbs/nouns).
    assert!(
        KEIGO_BANK.len() >= 60,
        "expected >=60 keigo entries, got {}",
        KEIGO_BANK.len()
    );
    let keigo_verbs: std::collections::HashSet<&str> =
        KEIGO_BANK.iter().map(|e| e.base_kanji).collect();
    assert!(
        keigo_verbs.len() >= 38,
        "expected >=38 distinct keigo verbs/nouns, got {}",
        keigo_verbs.len()
    );
    let mut seen_keigo = std::collections::HashSet::new();
    for e in KEIGO_BANK {
        assert!(
            seen_keigo.insert((e.register, e.base_kanji, e.plain_kanji)),
            "duplicate keigo entry: {:?} {} {}",
            e.register,
            e.base_kanji,
            e.plain_kanji
        );
        assert!(!e.base_kana.is_empty() && !e.meaning.is_empty() && !e.note.is_empty());
        assert!(!e.plain_kana.is_empty() && !e.polite_kanji.is_empty() && !e.polite_kana.is_empty());
    }
    let keigo_regs: std::collections::HashSet<_> =
        KEIGO_BANK.iter().map(|e| e.register).collect();
    assert_eq!(keigo_regs.len(), 4, "expected all 4 keigo registers (Honorific/Humble/Teichou/Bikago)");
    let k_all = build_keigo_drill(JlptLevel::N1, 99, 100);
    assert_eq!(k_all.len(), KEIGO_BANK.len());
    for kp in &k_all {
        assert!(kp.matches_input(&kp.expected_plain_kanji));
        assert!(kp.matches_input(&kp.expected_plain_kana));
        assert!(kp.matches_input(&kp.expected_polite_kanji));
        assert!(kp.matches_input(&kp.expected_polite_kana));
        assert!(!kp.matches_input("でたらめ"));
    }
    let k_n5 = build_keigo_drill(JlptLevel::N5, 77, 16);
    assert!(!k_n5.is_empty());
    assert!(k_n5.iter().all(|p| p.level <= JlptLevel::N4));

    // Confusable matrix & distractor priority + adaptive queue scheduling.
    let (manifest, _) = load_all_items();
    let ne_entry = manifest
        .entries_in_stage(CurriculumStage::N5Hiragana)
        .into_iter()
        .find(|e| e.literal == "ね")
        .expect("hiragana ね");
    let re_entry = manifest
        .entries_in_stage(CurriculumStage::N5Hiragana)
        .into_iter()
        .find(|e| e.literal == "れ")
        .expect("hiragana れ");
    assert!(confusable_peers("ね").contains(&"れ"));
    assert!(!confusable_peers("ね").contains(&"ね"));
    assert!(confusable_tip("シ").is_some());
    assert!(confusable_tip("微").is_some());
    {
        use kanji_core::CONFUSABLE_GROUPS;
        assert!(
            CONFUSABLE_GROUPS.len() >= 180,
            "expected >=180 confusable groups, got {}",
            CONFUSABLE_GROUPS.len()
        );
        let mut seen_sets = std::collections::HashSet::new();
        for g in CONFUSABLE_GROUPS {
            assert!(g.literals.len() >= 2, "confusable group needs >=2 literals");
            assert!(!g.tip.trim().is_empty(), "confusable group missing tip");
            let mut sorted: Vec<&str> = g.literals.to_vec();
            for &lit in &sorted {
                assert!(!lit.is_empty());
                assert!(!confusable_peers(lit).contains(&lit));
            }
            sorted.sort_unstable();
            let orig_len = sorted.len();
            sorted.dedup();
            assert_eq!(sorted.len(), orig_len, "duplicate literal within confusable group {:?}", g.literals);
            assert!(
                seen_sets.insert(sorted.clone()),
                "duplicate confusable group literal set: {:?}",
                sorted
            );
        }
        assert!(confusable_peers("リ").contains(&"ル"));
        assert!(confusable_peers("名").contains(&"各"));
        assert!(confusable_peers("母").contains(&"毎"));
        assert!(confusable_peers("職").contains(&"識"));
        assert!(confusable_peers("暦").contains(&"歴"));
        assert!(confusable_peers("競").contains(&"境"));
    }
    let ne_distractors = build_peer_distractors(&manifest, ne_entry, 3);
    assert_eq!(ne_distractors[0], "れ");
    assert!(ne_distractors.contains(&"わ".to_string()));

    let now = Utc::now();
    let mut snap = ProgressSnapshot::default();
    for e in [ne_entry, re_entry] {
        for track in [SkillTrack::ContextReading, SkillTrack::Writing] {
            snap.cards.insert(
                CardKey::new(e.id, track),
                CardProgress {
                    key: CardKey::new(e.id, track),
                    learned_at: now,
                    fsrs_state: Some(FsrsMemory {
                        stability: 12.0,
                        difficulty: 4.0,
                    }),
                    due_at: now + Duration::days(10),
                    reps: 3,
                    lapses: 0,
                    last_reviewed_at: Some(now),
                },
            );
        }
    }
    let mut profile = AdaptiveProfile::default();
    profile.queue_confusable_twins(&manifest, &snap, ne_entry.id);
    assert!(profile.confusable_queue.contains(&re_entry.id));
    let sess = build_adaptive_session(&manifest, &snap, &profile, None, now, 20);
    assert!(sess.cards.iter().any(|c| {
        c.item_id == re_entry.id && c.angle == kanji_core::RecallAngle::ReadingToCharacter
    }));
    profile.clear_confusable_item(re_entry.id);
    assert!(!profile.confusable_queue.contains(&re_entry.id));
}

#[test]
fn adaptive_interleaving_weakness_and_carryover() {
    use kanji_core::{build_adaptive_session, AdaptiveProfile, FluencyTier, SessionCardKind};

    let (manifest, _) = load_all_items();
    let now = Utc::now();

    let retain_entry = |snap: &mut ProgressSnapshot, e: &kanji_core::ManifestEntry, stab: f32, days: i64| {
        let mut tracks = vec![e.primary_track()];
        if e.has_writing_track() {
            tracks.push(SkillTrack::Writing);
        }
        for track in tracks {
            snap.cards.insert(
                CardKey::new(e.id, track),
                CardProgress {
                    key: CardKey::new(e.id, track),
                    learned_at: now - Duration::days(30),
                    fsrs_state: Some(FsrsMemory {
                        stability: stab,
                        difficulty: 4.5,
                    }),
                    due_at: now + Duration::days(days),
                    reps: 4,
                    lapses: 0,
                    last_reviewed_at: Some(now - Duration::days(1)),
                },
            );
        }
    };

    // 1. Unlock N5Kanji via retained N5Hiragana + N5Katakana; verify mixed Kanji/Vocab/Grammar Learn batch.
    let mut snap = ProgressSnapshot::default();
    for stage in [CurriculumStage::N5Hiragana, CurriculumStage::N5Katakana] {
        for e in manifest.entries_in_stage(stage) {
            retain_entry(&mut snap, e, 24.0, 14);
        }
    }
    assert!(snap.is_stage_unlocked(&manifest, CurriculumStage::N5Kanji));

    let neutral = AdaptiveProfile::default();
    let sess = build_adaptive_session(&manifest, &snap, &neutral, None, now, 30);
    let learn_kinds: std::collections::HashSet<ItemKind> = sess
        .cards
        .iter()
        .filter(|c| c.kind == SessionCardKind::Learn)
        .filter_map(|c| manifest.entry_by_id(c.item_id).map(|e| e.kind))
        .collect();
    assert!(learn_kinds.contains(&ItemKind::Kanji), "expected Kanji in interleaved Learn batch");
    assert!(learn_kinds.contains(&ItemKind::Vocab), "expected Vocab in interleaved Learn batch");
    assert!(learn_kinds.contains(&ItemKind::Grammar), "expected Grammar in interleaved Learn batch");

    // 2. Slow/inaccurate Grammar raises weakness score and boosts reinforcement priority above clean ContextReading.
    let mut profile = AdaptiveProfile::default();
    for _ in 0..4 {
        profile.record_attempt(
            CurriculumStage::N5Kanji,
            SkillTrack::Grammar,
            12_000,
            1,
            1,
            ReviewRating::Again,
        );
        profile.record_attempt(
            CurriculumStage::N5Kanji,
            SkillTrack::ContextReading,
            1_600,
            1,
            0,
            ReviewRating::Good,
        );
    }
    let g_weak = profile.section_weakness_score(CurriculumStage::N5Kanji, SkillTrack::Grammar);
    let r_weak = profile.section_weakness_score(CurriculumStage::N5Kanji, SkillTrack::ContextReading);
    assert!(g_weak > r_weak, "expected Grammar weakness ({g_weak}) > ContextReading ({r_weak})");

    let n5_kanji_entries = manifest.entries_in_stage(CurriculumStage::N5Kanji);
    let vocab_entry = n5_kanji_entries
        .iter()
        .copied()
        .find(|e| e.kind == ItemKind::Vocab)
        .expect("N5 vocab entry");
    let grammar_entry = n5_kanji_entries
        .iter()
        .copied()
        .find(|e| e.kind == ItemKind::Grammar)
        .expect("N5 grammar entry");
    retain_entry(&mut snap, vocab_entry, 5.0, 5);
    retain_entry(&mut snap, grammar_entry, 5.0, 5);

    let boosted_sess = build_adaptive_session(&manifest, &snap, &profile, None, now, 20);
    let first_n5k_review = boosted_sess
        .cards
        .iter()
        .find(|c| {
            c.stage == CurriculumStage::N5Kanji && matches!(c.kind, SessionCardKind::Review(_))
        })
        .expect("expected N5Kanji reinforcement review");
    assert_eq!(first_n5k_review.item_id, grammar_entry.id);
    assert_eq!(first_n5k_review.kind, SessionCardKind::Review(SkillTrack::Grammar));

    // 3. Cross-stage velocity carryover (no stage skipping) + immediate drop on struggle.
    let mut profile_carry = AdaptiveProfile::default();
    for _ in 0..5 {
        profile_carry.record_attempt(
            CurriculumStage::N5Hiragana,
            SkillTrack::Writing,
            1_500,
            1,
            0,
            ReviewRating::Good,
        );
    }
    assert_eq!(
        profile_carry.stage_fluency(CurriculumStage::N5Hiragana),
        FluencyTier::Accelerated
    );
    assert_eq!(
        profile_carry.stage_fluency(CurriculumStage::N5Katakana),
        FluencyTier::Proficient
    );
    let empty_snap = ProgressSnapshot::default();
    assert!(!empty_snap.is_stage_unlocked(&manifest, CurriculumStage::N5Katakana));

    for _ in 0..2 {
        profile_carry.record_attempt(
            CurriculumStage::N5Katakana,
            SkillTrack::Writing,
            9_000,
            1,
            2,
            ReviewRating::Again,
        );
    }
    assert_eq!(
        profile_carry.stage_fluency(CurriculumStage::N5Katakana),
        FluencyTier::Novice
    );
}

#[test]
fn summarize_all_levels_matches_summarize_level() {
    use kanji_core::summarize_all_levels;

    let (manifest, _) = load_all_items();
    let now = Utc::now();

    let empty = ProgressSnapshot::default();
    let all_empty = summarize_all_levels(&manifest, &empty, now);
    let expected_empty = JlptLevel::ALL.map(|l| summarize_level(&manifest, &empty, l, now));
    assert_eq!(all_empty, expected_empty);

    let mut pop = ProgressSnapshot::default();
    for (i, e) in manifest.entries_in_stage(CurriculumStage::N5Hiragana).into_iter().enumerate() {
        let (stab, due) = if i % 5 == 0 {
            (2.5, now - Duration::hours(2))
        } else {
            (22.0, now + Duration::days(12))
        };
        let mut tracks = vec![e.primary_track()];
        if e.has_writing_track() {
            tracks.push(SkillTrack::Writing);
        }
        for track in tracks {
            pop.cards.insert(
                CardKey::new(e.id, track),
                CardProgress {
                    key: CardKey::new(e.id, track),
                    learned_at: now - Duration::days(15),
                    fsrs_state: Some(FsrsMemory {
                        stability: stab,
                        difficulty: 5.0,
                    }),
                    due_at: due,
                    reps: 3,
                    lapses: 0,
                    last_reviewed_at: Some(now - Duration::days(2)),
                },
            );
        }
    }
    for e in manifest.entries_in_stage(CurriculumStage::N5Katakana).into_iter().take(12) {
        pop.cards.insert(
            CardKey::new(e.id, e.primary_track()),
            CardProgress {
                key: CardKey::new(e.id, e.primary_track()),
                learned_at: now - Duration::days(2),
                fsrs_state: Some(FsrsMemory {
                    stability: 1.5,
                    difficulty: 5.5,
                }),
                due_at: now - Duration::minutes(5),
                reps: 1,
                lapses: 0,
                last_reviewed_at: Some(now - Duration::days(1)),
            },
        );
    }

    let all_pop = summarize_all_levels(&manifest, &pop, now);
    let expected_pop = JlptLevel::ALL.map(|l| summarize_level(&manifest, &pop, l, now));
    assert_eq!(all_pop, expected_pop);
}

#[test]
fn sentence_order_puzzle_and_adaptive_angle() {
    use kanji_core::{build_sentence_order_puzzle, pick_recall_angle, AdaptiveProfile, RecallAngle};

    let (manifest, items) = load_all_items();
    let now = Utc::now();

    // Verify >=90% of all 352 grammar items yield valid, non-trivial, lossless puzzles.
    let mut g_total = 0usize;
    let mut g_ok = 0usize;
    for g in items.values().filter(|it| it.kind == ItemKind::Grammar) {
        g_total += 1;
        let sent = &g.sentences[0];
        if let Some(p) = build_sentence_order_puzzle(sent, g.id.raw() as u64) {
            assert!(
                (3..=4).contains(&p.scrambled_chunks.len()),
                "grammar {} produced {} chunks",
                g.literal,
                p.scrambled_chunks.len()
            );
            assert_eq!(p.full_expected_sentence(), sent.jp_text);
            assert!(
                p.scrambled_chunks.iter().all(|c| !c.ends_with('。')),
                "grammar {} leaked trailing period into chip: {:?}",
                g.literal,
                p.scrambled_chunks
            );
            let identity: Vec<usize> = (0..p.scrambled_chunks.len()).collect();
            assert!(
                !p.matches_order(&identity),
                "grammar {} puzzle started already solved: {:?}",
                g.literal,
                p.scrambled_chunks
            );
            assert!(!p.matches_order(&[0]));
            assert!(p.star_index < p.scrambled_chunks.len());
            g_ok += 1;
        }
    }
    let ratio = g_ok as f64 / g_total.max(1) as f64;
    assert!(
        ratio >= 0.90,
        "expected >=90% grammar puzzle coverage, got {g_ok}/{g_total} ({:.1}%)",
        ratio * 100.0
    );

    // Spot-checkKanji & Vocab real Tatoeba sentences produce lossless non-trivial puzzles.
    let mut kv_ok = 0usize;
    for it in items.values().filter(|it| matches!(it.kind, ItemKind::Kanji | ItemKind::Vocab)) {
        if let Some(sent) = it.sentences.iter().find(|s| !s.is_compound_fallback) {
            if let Some(p) = build_sentence_order_puzzle(sent, it.id.raw() as u64) {
                assert_eq!(p.full_expected_sentence(), sent.jp_text);
                let identity: Vec<usize> = (0..p.scrambled_chunks.len()).collect();
                assert!(!p.matches_order(&identity));
                kv_ok += 1;
                if kv_ok >= 40 {
                    break;
                }
            }
        }
    }
    assert_eq!(kv_ok, 40, "expected >=40 valid Kanji/Vocab sentence-order puzzles");

    // Verify exact order validation works cleanly (including duplicate chip tolerance).
    let puzzle = items
        .values()
        .filter(|it| it.kind == ItemKind::Grammar)
        .find_map(|it| build_sentence_order_puzzle(&it.sentences[0], 7))
        .expect("at least one grammar item yields a sentence-order puzzle");
    let n = puzzle.scrambled_chunks.len();
    let perms: Vec<Vec<usize>> = if n == 3 {
        vec![
            vec![0, 1, 2], vec![0, 2, 1], vec![1, 0, 2],
            vec![1, 2, 0], vec![2, 0, 1], vec![2, 1, 0],
        ]
    } else {
        let mut out = Vec::new();
        for a in 0..4 {
            for b in 0..4 {
                if b == a { continue; }
                for c in 0..4 {
                    if c == a || c == b { continue; }
                    let d = 6 - a - b - c;
                    out.push(vec![a, b, c, d]);
                }
            }
        }
        out
    };
    assert!(
        perms.iter().any(|ord| puzzle.matches_order(ord)),
        "expected at least one permutation to solve {:?}",
        puzzle
    );

    // Verify AdaptiveProfile schedules SentenceOrder silently for Grammar & Kanji/Vocab.
    let profile = AdaptiveProfile::default();
    let mk_card = |id, track, reps, stab| CardProgress {
        key: CardKey::new(id, track),
        learned_at: now - Duration::days(10),
        fsrs_state: Some(FsrsMemory {
            stability: stab,
            difficulty: 5.0,
        }),
        due_at: now,
        reps,
        lapses: 0,
        last_reviewed_at: Some(now - Duration::days(1)),
    };
    let g_entry = manifest.entries.iter().find(|e| e.kind == ItemKind::Grammar).unwrap();
    assert_eq!(
        pick_recall_angle(g_entry, &mk_card(g_entry.id, SkillTrack::Grammar, 3, 4.0), &profile),
        RecallAngle::SentenceOrder
    );
    let k_entry = manifest.entries.iter().find(|e| e.kind == ItemKind::Kanji).unwrap();
    assert_eq!(
        pick_recall_angle(k_entry, &mk_card(k_entry.id, SkillTrack::ContextReading, 3, 4.0), &profile),
        RecallAngle::SentenceOrder
    );
}

#[test]
fn reading_comprehension_passages_and_speed_tracking() {
    use kanji_core::{build_reading_drill, tokenize_passage, AdaptiveProfile, READING_PASSAGES};

    assert_eq!(READING_PASSAGES.len(), 100);
    let mut seen_ids = std::collections::HashSet::new();
    let mut per_level: std::collections::BTreeMap<JlptLevel, usize> =
        std::collections::BTreeMap::new();

    for p in READING_PASSAGES {
        assert!(seen_ids.insert(p.id), "duplicate passage id: {}", p.id);
        *per_level.entry(p.level).or_insert(0) += 1;
        assert!(!p.title.is_empty() && !p.jp_text.is_empty() && !p.en_summary.is_empty());
        assert!(!p.question.is_empty() && !p.explanation.is_empty());
        assert!(p.correct_index < 4);
        let uniq_choices: std::collections::HashSet<&str> = p.choices.iter().copied().collect();
        assert_eq!(uniq_choices.len(), 4, "passage {} has duplicate choices", p.id);
        assert!(p.vocab.len() >= 4, "passage {} needs >=4 gloss tokens", p.id);

        for tok in p.vocab {
            assert!(
                p.jp_text.contains(tok.surface),
                "passage {} gloss token '{}' not found in jp_text",
                p.id,
                tok.surface
            );
            assert!(!tok.reading.is_empty() && !tok.gloss.is_empty());
        }

        let segs = tokenize_passage(p.jp_text, p.vocab);
        let rebuilt: String = segs.iter().map(|s| s.surface.as_str()).collect();
        assert_eq!(rebuilt, p.jp_text, "passage {} tokenization was lossy", p.id);
        let glossed_count = segs.iter().filter(|s| s.gloss.is_some()).count();
        assert!(
            glossed_count >= 4,
            "passage {} expected >=4 glossed segments, got {glossed_count}",
            p.id
        );
    }

    for lvl in JlptLevel::ALL {
        assert_eq!(
            per_level.get(&lvl).copied(),
            Some(20),
            "expected 20 passages for {lvl}"
        );
    }

    let n5_drill = build_reading_drill(JlptLevel::N5, 2026, 25);
    assert_eq!(n5_drill.len(), 20);
    for prompt in &n5_drill {
        assert_eq!(prompt.level, JlptLevel::N5);
        assert!(prompt.matches_choice(prompt.correct_index));
        assert!(!prompt.matches_choice((prompt.correct_index + 1) % 4));
        let orig = READING_PASSAGES.iter().find(|p| p.id == prompt.id).unwrap();
        assert_eq!(prompt.choices[prompt.correct_index], orig.choices[orig.correct_index]);
    }

    let mut prof = AdaptiveProfile::default();
    prof.record_reading_attempt(CurriculumStage::N5Kanji, 20_000, 100, true);
    assert_eq!(prof.reading_samples, 1);
    assert_eq!(prof.reading_total_chars, 100);
    assert!((prof.reading_ema_ms_per_char - 200.0).abs() < 1e-3);
    let r_stats = prof
        .section_stats(CurriculumStage::N5Kanji, SkillTrack::ContextReading)
        .expect("reading updates ContextReading stats");
    assert!((r_stats.ema_duration_ms - 3200.0).abs() < 1.0);
    prof.record_reading_attempt(CurriculumStage::N5Kanji, 40_000, 100, false);
    assert_eq!(prof.reading_samples, 2);
    assert_eq!(prof.reading_total_chars, 200);
    assert!((prof.reading_ema_ms_per_char - 250.0).abs() < 1e-3);
}

#[test]
fn counter_drill_euphony_and_scoping() {
    use kanji_core::{build_counter_drill, CounterKind, COUNTER_ENTRIES};

    assert!(
        COUNTER_ENTRIES.len() >= 155,
        "expected >=155 counter entries, got {}",
        COUNTER_ENTRIES.len()
    );
    let mut seen = std::collections::HashSet::new();
    let mut covered_kinds = std::collections::HashSet::new();
    for e in COUNTER_ENTRIES {
        assert!(
            seen.insert((e.kind, e.number)),
            "duplicate counter entry: {:?} {}",
            e.kind,
            e.number
        );
        covered_kinds.insert(e.kind);
        assert!(!e.display.is_empty() && !e.kana.is_empty() && !e.note.is_empty());
    }
    assert_eq!(covered_kinds.len(), CounterKind::ALL.len());

    // Exact sound-change euphony checks.
    let find_kana = |kind, num| {
        COUNTER_ENTRIES
            .iter()
            .find(|e| e.kind == kind && e.number == num)
            .unwrap()
            .kana
    };
    assert_eq!(find_kana(CounterKind::Hon, 1), "いっぽん");
    assert_eq!(find_kana(CounterKind::Hon, 3), "さんぼん");
    assert_eq!(find_kana(CounterKind::Hon, 6), "ろっぽん");
    assert_eq!(find_kana(CounterKind::Hon, 10), "じゅっぽん");
    assert_eq!(find_kana(CounterKind::Hiki, 1), "いっぴき");
    assert_eq!(find_kana(CounterKind::Hiki, 3), "さんびき");
    assert_eq!(find_kana(CounterKind::Hiki, 6), "ろっぴき");
    assert_eq!(find_kana(CounterKind::Hai, 1), "いっぱい");
    assert_eq!(find_kana(CounterKind::Hai, 3), "さんばい");
    assert_eq!(find_kana(CounterKind::Nin, 4), "よにん");
    assert_eq!(find_kana(CounterKind::Ji, 4), "よじ");
    assert_eq!(find_kana(CounterKind::Ji, 9), "くじ");
    assert_eq!(find_kana(CounterKind::Fun, 1), "いっぷん");
    assert_eq!(find_kana(CounterKind::Fun, 3), "さんぷん");
    assert_eq!(find_kana(CounterKind::En, 300), "さんびゃくえん");
    assert_eq!(find_kana(CounterKind::En, 600), "ろっぴゃくえん");
    assert_eq!(find_kana(CounterKind::En, 3000), "さんぜんえん");
    assert_eq!(find_kana(CounterKind::KaiFloor, 3), "さんがい");
    assert_eq!(find_kana(CounterKind::KaiTimes, 3), "さんかい");
    assert_eq!(find_kana(CounterKind::Nichi, 1), "ついたち");
    assert_eq!(find_kana(CounterKind::Nichi, 2), "ふつか");
    assert_eq!(find_kana(CounterKind::Nichi, 14), "じゅうよっか");
    assert_eq!(find_kana(CounterKind::Nichi, 20), "はつか");
    assert_eq!(find_kana(CounterKind::Nichi, 24), "にじゅうよっか");
    assert_eq!(find_kana(CounterKind::Sai, 1), "いっさい");
    assert_eq!(find_kana(CounterKind::Sai, 20), "はたち");
    assert_eq!(find_kana(CounterKind::Chaku, 1), "いっちゃく");
    assert_eq!(find_kana(CounterKind::Soku, 3), "さんぞく");
    assert_eq!(find_kana(CounterKind::Wa, 3), "さんわ");
    assert_eq!(find_kana(CounterKind::Ken, 3), "さんげん");
    assert_eq!(find_kana(CounterKind::Haku, 1), "いっぱく");
    assert_eq!(find_kana(CounterKind::Haku, 3), "さんぱく");

    // N5 scoping & romaji/hiragana/alt matching.
    let n5 = build_counter_drill(JlptLevel::N5, 101, 20);
    assert_eq!(n5.len(), 20);
    assert!(n5.iter().all(|p| p.level == JlptLevel::N5));
    let n4 = build_counter_drill(JlptLevel::N4, 202, 200);
    assert_eq!(n4.len(), COUNTER_ENTRIES.len());
    let sample_hon1 = n4
        .iter()
        .find(|p| p.kind == CounterKind::Hon && p.number == 1)
        .unwrap();
    assert!(sample_hon1.matches_input("ippon"));
    assert!(sample_hon1.matches_input("いっぽん"));
    assert!(!sample_hon1.matches_input("ichihon"));
    let sample_floor3 = n4
        .iter()
        .find(|p| p.kind == CounterKind::KaiFloor && p.number == 3)
        .unwrap();
    assert!(sample_floor3.matches_input("sangai"));
    assert!(sample_floor3.matches_input("sankai"));
}

#[test]
fn edge_cases_sentence_order_reading_and_counters() {
    use kanji_core::{
        build_counter_drill_adaptive, build_reading_drill, build_sentence_order_puzzle,
        tokenize_passage, AdaptiveProfile, ContextualSentence, CounterKind, FluencyTier,
        GlossToken, SentenceToken,
    };

    let mk_sent = |id, jp: &str, en: &str, is_comp, toks: Vec<&str>| ContextualSentence {
        id,
        jp_text: jp.to_string(),
        en_text: en.to_string(),
        target_reading: String::new(),
        target_meaning: String::new(),
        is_compound_fallback: is_comp,
        tokens: toks
            .into_iter()
            .map(|s| SentenceToken {
                surface: s.to_string(),
                reading: None,
                gloss: None,
                is_target: false,
            })
            .collect(),
    };

    // sentence_order edge cases
    assert!(build_sentence_order_puzzle(&mk_sent(1, "毎日公園で本を読む。", "Read.", true, vec![]), 1).is_none());
    assert!(build_sentence_order_puzzle(&mk_sent(2, "毎日公園で本を読む。", "  ", false, vec![]), 1).is_none());
    assert!(build_sentence_order_puzzle(&mk_sent(3, "本を読む。", "Read a book.", false, vec!["本", "を", "読む", "。"]), 1).is_none());

    for punct in ["。", "！", "？", "!", "?"] {
        let jp = format!("私は毎日図書館で日本語を勉強する{punct}");
        let p = build_sentence_order_puzzle(
            &mk_sent(10, &jp, "I study Japanese at the library every day.", false, vec!["私", "は", "毎日", "図書館", "で", "日本語", "を", "勉強する", punct]),
            99,
        )
        .expect("valid punctuation sentence");
        assert_eq!(p.trailing_punct, punct);
        assert_eq!(p.full_expected_sentence(), jp);
        assert_eq!(p.scrambled_chunks.len(), 4);
        assert_eq!(p.star_index, 2);
        // Reject duplicate indices, out-of-bounds, and wrong length.
        assert!(!p.matches_order(&[0, 0, 1, 2]));
        assert!(!p.matches_order(&[0, 1, 2, 9]));
        assert!(!p.matches_order(&[0, 1, 2]));
    }

    // reading.rs tokenize_passage edge cases (longest match, repeats, empty inputs)
    assert!(tokenize_passage("", &[]).is_empty());
    let plain_only = tokenize_passage("あいう", &[]);
    assert_eq!(plain_only.len(), 1);
    assert_eq!(plain_only[0].surface, "あいう");
    assert!(plain_only[0].gloss.is_none());

    let overlap_vocab = [
        GlossToken { surface: "東京", reading: "とうきょう", gloss: "Tokyo" },
        GlossToken { surface: "東京都", reading: "とうきょうと", gloss: "Tokyo Metropolis" },
    ];
    let segs = tokenize_passage("東京都と東京は広い", &overlap_vocab);
    let rebuilt: String = segs.iter().map(|s| s.surface.as_str()).collect();
    assert_eq!(rebuilt, "東京都と東京は広い");
    assert_eq!(segs[0].surface, "東京都");
    assert_eq!(segs[0].gloss.as_deref(), Some("Tokyo Metropolis"));
    assert_eq!(segs[2].surface, "東京");
    assert_eq!(segs[3].surface, "は広い");

    // build_reading_drill scoping & zero-count
    assert!(build_reading_drill(JlptLevel::N5, 1, 0).is_empty());
    for (lvl, expected) in [
        (JlptLevel::N5, 20),
        (JlptLevel::N4, 40),
        (JlptLevel::N3, 60),
        (JlptLevel::N2, 80),
        (JlptLevel::N1, 100),
    ] {
        assert_eq!(build_reading_drill(lvl, 42, 120).len(), expected);
    }

    // Silent reading_speed_tier calibration (N1 gets 1.40x headroom vs N5 kanji 1.05x)
    let mut prof = AdaptiveProfile::default();
    assert_eq!(prof.reading_speed_tier(CurriculumStage::N5Kanji), None);
    prof.record_reading_attempt(CurriculumStage::N1Kanji, 25_000, 100, true); // 250 ms/char
    assert_eq!(prof.reading_speed_tier(CurriculumStage::N1Kanji), Some(FluencyTier::Accelerated)); // <= 280
    assert_eq!(prof.reading_speed_tier(CurriculumStage::N5Kanji), Some(FluencyTier::Proficient)); // > 210, <= 336

    // counters.rs adaptive boosting & whitespace/empty rejection
    assert!(build_counter_drill_adaptive(JlptLevel::N5, 1, 0, &std::collections::BTreeMap::new()).is_empty());
    let mut c_weak = std::collections::BTreeMap::new();
    c_weak.insert("counter_hon".to_string(), 8);
    let empty_weak = std::collections::BTreeMap::new();
    let mut hon_base = 0usize;
    let mut hon_boost = 0usize;
    for s in 1..=20u64 {
        let base = build_counter_drill_adaptive(JlptLevel::N5, s * 53, 12, &empty_weak);
        let boost = build_counter_drill_adaptive(JlptLevel::N5, s * 53, 12, &c_weak);
        let mut uniq = std::collections::HashSet::new();
        for p in &boost {
            assert!(uniq.insert((p.kind, p.number)), "duplicate counter card in adaptive drill");
        }
        hon_base += base.iter().filter(|p| p.kind == CounterKind::Hon).count();
        hon_boost += boost.iter().filter(|p| p.kind == CounterKind::Hon).count();
    }
    assert!(hon_boost > hon_base, "expected counter_hon boost: {hon_boost} vs {hon_base}");
    let hon1 = build_counter_drill_adaptive(JlptLevel::N5, 7, 100, &empty_weak)
        .into_iter()
        .find(|p| p.kind == CounterKind::Hon && p.number == 1)
        .unwrap();
    assert!(!hon1.matches_input(""));
    assert!(!hon1.matches_input("   "));
    assert!(hon1.matches_input("  ippon  "));
    assert_eq!(prof.mode_weakness("nonexistent"), 0);
    prof.record_conjugation_form_outcome("counter_hon", false);
    assert_eq!(prof.mode_weakness("counter_hon"), 1);
}

#[test]
fn semantic_radicals_lookup_search_and_corpus_coverage() {
    use kanji_core::{
        format_radical_summary, radical_by_glyph, radical_by_number, radical_matches_query,
        CORE_RADICALS,
    };

    assert!(
        CORE_RADICALS.len() >= 100,
        "expected >=100 core radicals, got {}",
        CORE_RADICALS.len()
    );
    let mut seen_nums = std::collections::HashSet::new();
    let mut seen_glyphs = std::collections::HashSet::new();
    let mut prev_num = 0u8;
    for r in CORE_RADICALS {
        assert!((1..=214).contains(&r.number), "invalid Kangxi number: {}", r.number);
        assert!(r.number > prev_num, "radicals must be strictly sorted by Kangxi number: {} after {}", r.number, prev_num);
        prev_num = r.number;
        assert!(seen_nums.insert(r.number), "duplicate radical number: {}", r.number);
        assert!(seen_glyphs.insert(r.glyph), "duplicate canonical radical glyph: {}", r.glyph);
        assert!(!r.name_jp.is_empty() && !r.name_romaji.is_empty() && !r.meaning.is_empty());
        assert!(r.strokes > 0 && !r.note.is_empty() && !r.examples.is_empty());
    }

    // Lookup by number, canonical glyph, and positional variant.
    let water = radical_by_number(85).expect("water radical #85");
    assert_eq!(water.glyph, "水");
    assert_eq!(radical_by_glyph("氵"), Some(water));
    assert_eq!(radical_by_glyph("水"), Some(water));
    assert_eq!(radical_by_glyph("   "), None);
    assert_eq!(radical_by_number(0), None);
    assert_eq!(radical_by_number(215), None);

    // Search matching across glyph, variant, kana, katakana, romaji, English, and #number.
    assert!(radical_matches_query(water, "水"));
    assert!(radical_matches_query(water, "氵"));
    assert!(radical_matches_query(water, "さんずい"));
    assert!(radical_matches_query(water, "サンズイ"));
    assert!(radical_matches_query(water, "sanzui"));
    assert!(radical_matches_query(water, "liquid"));
    assert!(radical_matches_query(water, "#85"));
    assert!(!radical_matches_query(water, "#86"));
    assert!(!radical_matches_query(water, "fire"));
    assert!(!radical_matches_query(water, "   "));

    // Formatted summary & fallback for rare radical outside CORE_RADICALS.
    let summary = format_radical_summary(Some(85), Some("水")).unwrap();
    assert!(summary.contains("水/氵") && summary.contains("さんずい") && summary.contains("#85"));
    let fallback = format_radical_summary(Some(214), Some("龠")).unwrap();
    assert_eq!(fallback, "Radical 龠 (#214)");
    assert_eq!(format_radical_summary(None, None), None);

    // Corpus coverage across all 2,211 JLPT N5-N1 kanji in data packs.
    let (_, items) = load_all_items();
    let mut total_kanji = 0usize;
    let mut covered_kanji = 0usize;
    for it in items.values().filter(|it| it.kind == ItemKind::Kanji) {
        total_kanji += 1;
        if it
            .radical_number
            .and_then(radical_by_number)
            .or_else(|| it.radical.as_deref().and_then(radical_by_glyph))
            .is_some()
        {
            covered_kanji += 1;
        }
    }
    assert!(total_kanji >= 2_200);
    let pct = covered_kanji as f32 / total_kanji as f32;
    assert!(
        pct >= 0.95,
        "expected >=95% JLPT kanji covered by CORE_RADICALS, got {covered_kanji}/{total_kanji} ({:.1}%)",
        pct * 100.0
    );
}

#[test]
fn nuances_homophones_and_synonyms_drill_scoping() {
    use kanji_core::{build_nuance_drill_adaptive, NuanceKind, NUANCE_BANK};

    assert!(
        NUANCE_BANK.len() >= 110,
        "expected >=110 nuance entries, got {}",
        NUANCE_BANK.len()
    );
    let mut ids = std::collections::HashSet::new();
    let mut per_level = [0usize; 5];
    let mut hom_count = 0usize;
    let mut syn_count = 0usize;
    for e in NUANCE_BANK {
        assert!(ids.insert(e.id), "duplicate nuance id: {}", e.id);
        assert!(e.cloze_jp.contains("＿＿"), "missing blank in {}", e.id);
        assert!(!e.cloze_en.trim().is_empty() && !e.note.trim().is_empty());
        assert_ne!(e.correct, e.distractor, "identical options on {}", e.id);
        match e.kind {
            NuanceKind::Homophone => hom_count += 1,
            NuanceKind::Synonym => syn_count += 1,
        }
        let idx = match e.level {
            JlptLevel::N5 => 0,
            JlptLevel::N4 => 1,
            JlptLevel::N3 => 2,
            JlptLevel::N2 => 3,
            JlptLevel::N1 => 4,
        };
        per_level[idx] += 1;
    }
    assert!(hom_count >= 55 && syn_count >= 50);
    assert!(per_level.iter().all(|&c| c >= 20), "uneven level counts: {per_level:?}");

    let empty = std::collections::BTreeMap::new();
    assert!(build_nuance_drill_adaptive(JlptLevel::N5, 1, 0, &empty).is_empty());
    let n5 = build_nuance_drill_adaptive(JlptLevel::N5, 77, 100, &empty);
    assert_eq!(n5.len(), per_level[0]);
    assert!(n5.iter().all(|p| p.level == JlptLevel::N5));
    for p in &n5 {
        assert!(p.matches_choice(p.expected_index));
        assert!(!p.matches_choice(1 - p.expected_index));
        assert_eq!(p.options[p.expected_index], p.expected);
    }

    // Adaptive weakness boosting favors homophones when nuance_homophone weakness is elevated.
    let mut weak = std::collections::BTreeMap::new();
    weak.insert(NuanceKind::Homophone.code().to_string(), 8);
    let mut base_hom = 0usize;
    let mut boost_hom = 0usize;
    for s in 1..=20u64 {
        base_hom += build_nuance_drill_adaptive(JlptLevel::N2, s * 41, 16, &empty)
            .iter()
            .filter(|p| p.kind == NuanceKind::Homophone)
            .count();
        boost_hom += build_nuance_drill_adaptive(JlptLevel::N2, s * 41, 16, &weak)
            .iter()
            .filter(|p| p.kind == NuanceKind::Homophone)
            .count();
    }
    assert!(boost_hom > base_hom, "expected homophone boost: {boost_hom} vs {base_hom}");
}

#[test]
fn onomatopoeia_mimetics_drill_scoping_and_uniqueness() {
    use kanji_core::{build_mimetic_drill_adaptive, MimeticKind, MIMETIC_BANK};

    assert!(
        MIMETIC_BANK.len() >= 80,
        "expected >=80 mimetic entries, got {}",
        MIMETIC_BANK.len()
    );
    let mut ids = std::collections::HashSet::new();
    let mut words = std::collections::HashSet::new();
    let mut kind_counts = [0usize; 4];
    for e in MIMETIC_BANK {
        assert!(ids.insert(e.id), "duplicate mimetic id: {}", e.id);
        assert!(words.insert(e.word), "duplicate mimetic word: {}", e.word);
        assert!(e.cloze_jp.contains("＿＿"), "missing blank in {}", e.id);
        assert!(!e.meaning.trim().is_empty() && !e.cloze_en.trim().is_empty() && !e.note.trim().is_empty());
        assert_ne!(e.word, e.near_miss, "identical near_miss on {}", e.id);
        assert_ne!(e.level, JlptLevel::N5, "mimetics bank starts at N4");
        let ki = match e.kind {
            MimeticKind::Giongo => 0,
            MimeticKind::Giseigo => 1,
            MimeticKind::Gitaigo => 2,
            MimeticKind::Gijougo => 3,
        };
        kind_counts[ki] += 1;
    }
    assert!(kind_counts.iter().all(|&c| c >= 10), "expected >=10 per mimetic kind: {kind_counts:?}");

    let empty = std::collections::BTreeMap::new();
    assert!(build_mimetic_drill_adaptive(JlptLevel::N5, 1, 0, &empty).is_empty());
    let n5 = build_mimetic_drill_adaptive(JlptLevel::N5, 99, 100, &empty);
    assert!(n5.iter().all(|p| p.level == JlptLevel::N4));
    for p in &n5 {
        let mut uniq = std::collections::HashSet::new();
        for c in &p.choices {
            assert!(uniq.insert(c.as_str()), "duplicate choice in {}", p.id);
        }
        assert!(p.matches_choice(p.correct_index));
        assert!(!p.matches_choice((p.correct_index + 1) % 4));
        assert_eq!(p.choices[p.correct_index], p.expected);
    }

    let mut weak = std::collections::BTreeMap::new();
    weak.insert(MimeticKind::Gijougo.code().to_string(), 8);
    let mut base_gijou = 0usize;
    let mut boost_gijou = 0usize;
    for s in 1..=20u64 {
        base_gijou += build_mimetic_drill_adaptive(JlptLevel::N2, s * 59, 16, &empty)
            .iter()
            .filter(|p| p.kind == MimeticKind::Gijougo)
            .count();
        boost_gijou += build_mimetic_drill_adaptive(JlptLevel::N2, s * 59, 16, &weak)
            .iter()
            .filter(|p| p.kind == MimeticKind::Gijougo)
            .count();
    }
    assert!(boost_gijou > base_gijou, "expected gijougo boost: {boost_gijou} vs {base_gijou}");
}

#[test]
fn idioms_kanyouku_and_yojijukugo_drill_tests() {
    use kanji_core::{build_idiom_drill_adaptive, IdiomKind, IDIOM_BANK};

    assert!(
        IDIOM_BANK.len() >= 110,
        "expected >=110 idiom entries, got {}",
        IDIOM_BANK.len()
    );
    let mut ids = std::collections::HashSet::new();
    let mut exprs = std::collections::HashSet::new();
    let mut kan_count = 0usize;
    let mut yoj_count = 0usize;
    for e in IDIOM_BANK {
        assert!(ids.insert(e.id), "duplicate idiom id: {}", e.id);
        assert!(exprs.insert(e.expression), "duplicate idiom expr: {}", e.expression);
        assert!(e.cloze_jp.contains("＿＿"), "missing blank in {}", e.id);
        assert!(
            !e.reading.trim().is_empty()
                && !e.meaning.trim().is_empty()
                && !e.cloze_en.trim().is_empty()
                && !e.note.trim().is_empty()
        );
        assert_ne!(e.expression, e.near_miss, "identical near_miss on {}", e.id);
        assert_ne!(e.level, JlptLevel::N5, "idioms bank starts at N4");
        match e.kind {
            IdiomKind::Kanyouku => kan_count += 1,
            IdiomKind::Yojijukugo => yoj_count += 1,
        }
    }
    assert!(kan_count >= 60 && yoj_count >= 44);

    let empty = std::collections::BTreeMap::new();
    assert!(build_idiom_drill_adaptive(JlptLevel::N5, 1, 0, &empty).is_empty());
    let n5 = build_idiom_drill_adaptive(JlptLevel::N5, 123, 100, &empty);
    assert!(n5.iter().all(|p| p.level == JlptLevel::N4));
    for p in &n5 {
        let mut uniq = std::collections::HashSet::new();
        for c in &p.choices {
            assert!(uniq.insert(c.as_str()), "duplicate choice in {}", p.id);
        }
        assert!(p.matches_choice(p.correct_index));
        assert!(!p.matches_choice((p.correct_index + 1) % 4));
        assert_eq!(p.choices[p.correct_index], p.expected);
    }

    let mut weak = std::collections::BTreeMap::new();
    weak.insert(IdiomKind::Yojijukugo.code().to_string(), 8);
    let mut base_yoj = 0usize;
    let mut boost_yoj = 0usize;
    for s in 1..=20u64 {
        base_yoj += build_idiom_drill_adaptive(JlptLevel::N2, s * 67, 16, &empty)
            .iter()
            .filter(|p| p.kind == IdiomKind::Yojijukugo)
            .count();
        boost_yoj += build_idiom_drill_adaptive(JlptLevel::N2, s * 67, 16, &weak)
            .iter()
            .filter(|p| p.kind == IdiomKind::Yojijukugo)
            .count();
    }
    assert!(boost_yoj > base_yoj, "expected yojijukugo boost: {boost_yoj} vs {base_yoj}");
}

#[test]
fn full_corpus_stress_and_legacy_backup_compat() {
    use kanji_core::{AdaptiveProfile, BackupSnapshot};

    // 1. Compressed data pack size budget (< 5 MiB) and manifest/pack parity.
    let manifest_bytes = fs::read(data_dir().join("manifest.bin.gz")).expect("manifest exists");
    let manifest = decode_manifest(&manifest_bytes).expect("manifest decodes");
    let mut total_pack_bytes = manifest_bytes.len();
    let mut seen_ids = std::collections::HashSet::new();
    let mut seen_sent_ids = std::collections::HashSet::new();
    let mut total_loaded_items = 0usize;
    let mut total_loaded_sents = 0usize;
    let mut total_strokes = 0usize;
    let mut n1_empty_kanji = 0usize;

    for lvl in JlptLevel::ALL {
        let bytes = fs::read(data_dir().join(lvl.pack_filename())).expect("pack exists");
        total_pack_bytes += bytes.len();
        let pack = decode_pack(&bytes).expect("pack decodes");
        let manifest_lvl_count = manifest
            .entries
            .iter()
            .filter(|e| e.stage.level() == lvl)
            .count();
        assert_eq!(pack.items.len(), manifest_lvl_count, "manifest/pack parity mismatch for {lvl}");
        for it in pack.items {
            assert!(seen_ids.insert(it.id), "duplicate ItemId across packs: {:?}", it.id);
            assert!(
                manifest.entry_by_id(it.id).is_some(),
                "item {:?} missing from manifest",
                it.id
            );
            assert!(
                !it.primary_meaning().trim().is_empty(),
                "item {:?} ({}) missing primary meaning",
                it.id,
                it.literal
            );
            if matches!(it.kind, ItemKind::Vocab | ItemKind::Grammar)
                || (it.kind == ItemKind::Kanji && it.stage != CurriculumStage::N1Kanji)
            {
                assert!(
                    !it.sentences.is_empty(),
                    "item {} ({:?}) missing contextual sentences",
                    it.literal,
                    it.kind
                );
            } else if it.kind == ItemKind::Kanji && it.sentences.is_empty() {
                n1_empty_kanji += 1;
            }
            for s in &it.sentences {
                assert!(
                    seen_sent_ids.insert(s.id),
                    "duplicate sentence id {} on {}",
                    s.id,
                    it.literal
                );
                total_loaded_sents += 1;
            }
            if it.has_writing_track() {
                assert!(!it.strokes.is_empty(), "drawable item {} has 0 strokes", it.literal);
                for st in &it.strokes {
                    assert!(!st.segments.is_empty(), "stroke on {} has 0 segments", it.literal);
                    for seg in &st.segments {
                        for p in [seg.p0, seg.p1, seg.p2, seg.p3] {
                            assert!(
                                (-2000..=12900).contains(&p[0]) && (-2000..=12900).contains(&p[1]),
                                "out-of-bounds control point {:?} on {}",
                                p,
                                it.literal
                            );
                        }
                    }
                    total_strokes += 1;
                }
            }
            total_loaded_items += 1;
        }
    }
    assert_eq!(total_loaded_items, manifest.entries.len());
    assert_eq!(total_loaded_sents, manifest.total_sentences as usize);
    assert!(n1_empty_kanji <= 25, "too many N1 kanji missing sentences: {n1_empty_kanji}");
    assert!(total_strokes >= 20_000, "expected >=20k stroke vectors, got {total_strokes}");
    assert!(
        total_pack_bytes < 5 * 1024 * 1024,
        "compressed data packs exceeded 5 MiB: {total_pack_bytes} bytes"
    );

    // 2. Legacy v1 backup JSON without adaptive_profile deserializes cleanly with defaults.
    let legacy_backup_json = r#"{
        "schema_version": 1,
        "exported_at": "2026-12-28T00:00:00Z",
        "plan": null,
        "theme": "SumiDark",
        "cards": [],
        "review_logs": [],
        "exam_records": [],
        "exam_unlocked_stages": []
    }"#;
    let legacy_snap = BackupSnapshot::import_json(legacy_backup_json).expect("legacy backup parses");
    assert_eq!(legacy_snap.adaptive_profile, AdaptiveProfile::default());

    // 3. Legacy AdaptiveProfile JSON without new #[serde(default)] fields deserializes cleanly.
    let legacy_adaptive_json = r#"{
        "sections": {},
        "total_practice_ms": 4200
    }"#;
    let legacy_adaptive: AdaptiveProfile =
        serde_json::from_str(legacy_adaptive_json).expect("legacy adaptive parses");
    assert_eq!(legacy_adaptive.total_practice_ms, 4200);
    assert!(legacy_adaptive.confusable_queue.is_empty());
    assert!(legacy_adaptive.conjugation_weakness.is_empty());
    assert_eq!(legacy_adaptive.reading_samples, 0);
    assert_eq!(legacy_adaptive.reading_total_chars, 0);
    assert!((legacy_adaptive.reading_ema_ms_per_char - 0.0).abs() < 1e-6);

    // 4. Corrupted AdaptiveProfile values are rejected by BackupSnapshot::validate().
    let mut bad_reading = legacy_snap.clone();
    bad_reading.adaptive_profile.reading_ema_ms_per_char = -10.0;
    assert!(bad_reading.validate().is_err());

    let mut bad_acc = legacy_snap.clone();
    bad_acc.adaptive_profile.sections.insert(
        "N5_HIRAGANA:writing".to_string(),
        kanji_core::SectionTimingStats {
            samples: 2,
            ema_duration_ms: 1500.0,
            ema_accuracy: 1.5,
            fast_clean_streak: 0,
            struggle_streak: 0,
            total_time_ms: 3000,
        },
    );
    assert!(bad_acc.validate().is_err());

    let mut bad_weak = legacy_snap.clone();
    bad_weak
        .adaptive_profile
        .conjugation_weakness
        .insert("te_form".to_string(), 99);
    assert!(bad_weak.validate().is_err());
}

#[test]
fn all_wave6_drill_engines_smoke_and_invariants() {
    use kanji_core::{
        build_adverb_drill_adaptive, build_conjugation_drill_adaptive,
        build_counter_drill_adaptive, build_idiom_drill_adaptive, build_keigo_drill,
        build_mimetic_drill_adaptive, build_nuance_drill_adaptive, build_particle_drill_adaptive,
        build_reading_drill, build_transitivity_drill, confusable_peers, radical_by_number,
        AdaptiveProfile, BackupSnapshot, CurriculumStage,
    };

    let mut weak = std::collections::BTreeMap::new();
    weak.insert("te_form".to_string(), 3);
    weak.insert("counter_sai".to_string(), 4);
    weak.insert("nuance_homophone".to_string(), 3);
    weak.insert("mimetic_gijougo".to_string(), 3);
    weak.insert("idiom_yojijukugo".to_string(), 4);
    weak.insert("particle_case".to_string(), 4);
    weak.insert("adverb_correlative".to_string(), 4);

    for lvl in JlptLevel::ALL {
        let seed = 20261229u64 ^ ((lvl as u64 + 1) * 97);
        // Deterministic seed reproducibility across every Wave 6 drill engine.
        assert_eq!(
            build_conjugation_drill_adaptive(lvl, seed, 10, &weak),
            build_conjugation_drill_adaptive(lvl, seed, 10, &weak)
        );
        assert_eq!(
            build_transitivity_drill(lvl, seed, 10),
            build_transitivity_drill(lvl, seed, 10)
        );
        assert_eq!(build_keigo_drill(lvl, seed, 8), build_keigo_drill(lvl, seed, 8));
        assert_eq!(
            build_counter_drill_adaptive(lvl, seed, 12, &weak),
            build_counter_drill_adaptive(lvl, seed, 12, &weak)
        );
        assert_eq!(
            build_reading_drill(lvl, seed, 6),
            build_reading_drill(lvl, seed, 6)
        );
        assert_eq!(
            build_nuance_drill_adaptive(lvl, seed, 10, &weak),
            build_nuance_drill_adaptive(lvl, seed, 10, &weak)
        );
        assert_eq!(
            build_mimetic_drill_adaptive(lvl, seed, 10, &weak),
            build_mimetic_drill_adaptive(lvl, seed, 10, &weak)
        );
        assert_eq!(
            build_idiom_drill_adaptive(lvl, seed, 10, &weak),
            build_idiom_drill_adaptive(lvl, seed, 10, &weak)
        );
        assert_eq!(
            build_particle_drill_adaptive(lvl, seed, 10, &weak),
            build_particle_drill_adaptive(lvl, seed, 10, &weak)
        );
        assert_eq!(
            build_adverb_drill_adaptive(lvl, seed, 10, &weak),
            build_adverb_drill_adaptive(lvl, seed, 10, &weak)
        );

        // Zero-count safety.
        assert!(build_conjugation_drill_adaptive(lvl, seed, 0, &weak).is_empty());
        assert!(build_transitivity_drill(lvl, seed, 0).is_empty());
        assert!(build_keigo_drill(lvl, seed, 0).is_empty());
        assert!(build_counter_drill_adaptive(lvl, seed, 0, &weak).is_empty());
        assert!(build_reading_drill(lvl, seed, 0).is_empty());
        assert!(build_nuance_drill_adaptive(lvl, seed, 0, &weak).is_empty());
        assert!(build_mimetic_drill_adaptive(lvl, seed, 0, &weak).is_empty());
        assert!(build_idiom_drill_adaptive(lvl, seed, 0, &weak).is_empty());
        assert!(build_particle_drill_adaptive(lvl, seed, 0, &weak).is_empty());
        assert!(build_adverb_drill_adaptive(lvl, seed, 0, &weak).is_empty());
    }

    assert!(radical_by_number(85).is_some());
    assert!(!confusable_peers("未").is_empty());

    // Backup round-trip carrying all Wave 6 weakness keys + reading speed stats.
    let mut profile = AdaptiveProfile::default();
    for k in weak.keys() {
        profile.record_conjugation_form_outcome(k, false);
    }
    profile.record_reading_attempt(CurriculumStage::N4Kanji, 16_000, 80, true);
    let snap = BackupSnapshot {
        schema_version: kanji_core::backup::BACKUP_SCHEMA_VERSION,
        exported_at: Utc::now(),
        plan: None,
        cards: Vec::new(),
        review_logs: Vec::new(),
        adaptive_profile: profile,
        reminders: Default::default(),
        preferences: Default::default(),
    };
    let json = snap.export_json().expect("wave 6 backup export");
    let parsed = BackupSnapshot::import_json(&json).expect("wave 6 backup import");
    for k in weak.keys() {
        assert_eq!(parsed.adaptive_profile.mode_weakness(k), 1);
    }
    assert_eq!(parsed.adaptive_profile.reading_samples, 1);
}

#[test]
fn hot_path_latency_regression_guard() {
    use kanji_core::{
        build_adaptive_session, build_intensive_drill, build_weak_spot_gauntlet,
        summarize_all_levels, AdaptiveProfile, CardKey, CardProgress, FsrsMemory,
        ProgressSnapshot, SkillTrack,
    };
    use std::time::Instant;

    let (manifest, _) = load_all_items();
    let now = Utc::now();
    let mut snap = ProgressSnapshot::default();
    let mut profile = AdaptiveProfile::default();

    // Seed 2,800+ learned items across N5-N2 (retained through N3 so N2 is unlocked).
    let mut learned_cards = 0usize;
    for entry in &manifest.entries {
        if entry.stage <= CurriculumStage::N3Kanji
            || (entry.stage == CurriculumStage::N2Kanji && learned_cards < 3_500)
        {
            let stab = if entry.stage <= CurriculumStage::N3Kanji {
                20.0
            } else {
                3.5
            };
            let due = if entry.id.raw().is_multiple_of(5) {
                now - Duration::hours(2)
            } else {
                now + Duration::days(6)
            };
            let mk = |track: SkillTrack| CardProgress {
                key: CardKey::new(entry.id, track),
                learned_at: now - Duration::days(20),
                fsrs_state: Some(FsrsMemory {
                    stability: stab,
                    difficulty: 5.0,
                }),
                due_at: due,
                reps: 4,
                lapses: u32::from(entry.id.raw().is_multiple_of(7)),
                last_reviewed_at: Some(now - Duration::days(4)),
            };
            snap.cards.insert(CardKey::new(entry.id, entry.primary_track()), mk(entry.primary_track()));
            learned_cards += 1;
            if entry.has_writing_track() {
                snap.cards.insert(CardKey::new(entry.id, SkillTrack::Writing), mk(SkillTrack::Writing));
                learned_cards += 1;
            }
        }
    }
    assert!(learned_cards >= 2_800, "expected >=2800 seeded cards, got {learned_cards}");
    profile.record_conjugation_form_outcome("te_form", false);
    profile.record_reading_attempt(CurriculumStage::N3Kanji, 18_000, 90, true);

    let t0 = Instant::now();
    for _ in 0..5 {
        let levels = summarize_all_levels(&manifest, &snap, now);
        assert_eq!(levels.len(), 5);
        assert!(levels[0].is_unlocked);
        let adaptive = build_adaptive_session(&manifest, &snap, &profile, None, now, 30);
        assert!(!adaptive.cards.is_empty());
        let intensive = build_intensive_drill(&manifest, &snap, &profile, None, now, 25);
        assert!(!intensive.cards.is_empty());
        let gauntlet = build_weak_spot_gauntlet(&manifest, &snap, &profile, 20);
        assert!(!gauntlet.cards.is_empty());
    }
    let elapsed_ms = t0.elapsed().as_millis();
    assert!(
        elapsed_ms < 5_000,
        "O(N) hot-path regression detected: 5x full-corpus batch took {elapsed_ms}ms (budget 5000ms debug)"
    );
}

#[test]
fn year_long_fsrs_adaptive_simulation_and_convergence() {
    use kanji_core::{
        build_adaptive_session, AdaptiveProfile, BackupSnapshot, CardKey, CardProgress,
        FluencyTier, ProgressSnapshot, ReviewLogEntry, ReviewRating, SessionCardKind, SkillTrack,
        SrsEngine, GATE_THRESHOLD,
    };

    fn splitmix64(state: &mut u64) -> u64 {
        *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = *state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    struct SimResult {
        unlocked_stages: usize,
        learned_items: usize,
        retained_cards: usize,
        avg_stability: f32,
        easy_upgrades: u32,
        snap: ProgressSnapshot,
        profile: AdaptiveProfile,
        logs: Vec<ReviewLogEntry>,
    }

    let (manifest, _) = load_all_items();
    let entry_map: std::collections::HashMap<_, _> =
        manifest.entries.iter().map(|e| (e.id, e)).collect();
    let engine = SrsEngine::default();
    let start = Utc::now();

    let run_sim = |accelerated: bool, max_cards: usize, seed: u64| -> SimResult {
        let mut rng = seed;
        let mut snap = ProgressSnapshot::default();
        let mut profile = AdaptiveProfile::default();
        let mut logs = Vec::new();
        let mut unlocked_seen = [false; 7];
        unlocked_seen[0] = true;
        let mut easy_upgrades = 0u32;

        // Mandatory N5 start on day 0 + exact parity check against single-pass unlock helper.
        let (_, day0_unlocked) = snap.all_stage_readiness_and_unlocks(&manifest);
        assert!(snap.is_stage_unlocked(&manifest, CurriculumStage::N5Hiragana));
        assert!(day0_unlocked[0]);
        for &st in &CurriculumStage::ALL[1..] {
            assert!(!snap.is_stage_unlocked(&manifest, st));
            assert!(!day0_unlocked[st.order()]);
        }
        let day0 = build_adaptive_session(&manifest, &snap, &profile, None, start, max_cards);
        assert!(!day0.cards.is_empty());
        assert!(day0.cards.iter().all(|c| c.stage == CurriculumStage::N5Hiragana));

        for day in 0..365i64 {
            let now = start + Duration::days(day);
            let (_, cur_unlocked) = snap.all_stage_readiness_and_unlocks(&manifest);
            let session = build_adaptive_session(&manifest, &snap, &profile, None, now, max_cards);
            for card_plan in &session.cards {
                assert!(
                    cur_unlocked[card_plan.stage.order()],
                    "scheduled locked stage {:?} on day {day}",
                    card_plan.stage
                );
                let Some(entry) = entry_map.get(&card_plan.item_id) else {
                    continue;
                };
                match card_plan.kind {
                    SessionCardKind::Learn => {
                        let p_key = CardKey::new(entry.id, entry.primary_track());
                        snap.cards
                            .entry(p_key)
                            .or_insert_with(|| CardProgress::newly_learned(p_key, now));
                        if entry.has_writing_track() {
                            let w_key = CardKey::new(entry.id, SkillTrack::Writing);
                            snap.cards
                                .entry(w_key)
                                .or_insert_with(|| CardProgress::newly_learned(w_key, now));
                        }
                    }
                    SessionCardKind::Review(track) => {
                        let key = CardKey::new(entry.id, track);
                        let Some(cur_card) = snap.cards.get(&key).cloned() else {
                            continue;
                        };
                        let mult = AdaptiveProfile::stage_time_multiplier(entry.stage);
                        let strokes = entry.stroke_count.max(1);
                        let r = splitmix64(&mut rng) % 100;
                        let (chosen, mistakes, dur_ms) = if accelerated {
                            let base_ms = match track {
                                SkillTrack::Writing => 1150.0 * mult * strokes as f32,
                                SkillTrack::ContextReading => 1650.0 * mult,
                                SkillTrack::Grammar => 1850.0 * mult,
                            };
                            (ReviewRating::Good, 0u32, base_ms.round() as u32)
                        } else if r < 22 {
                            let base_ms = match track {
                                SkillTrack::Writing => 6000.0 * mult * strokes as f32,
                                SkillTrack::ContextReading => 9800.0 * mult,
                                SkillTrack::Grammar => 10800.0 * mult,
                            };
                            (ReviewRating::Again, 2u32, base_ms.round() as u32)
                        } else if r < 45 {
                            let base_ms = match track {
                                SkillTrack::Writing => 5200.0 * mult * strokes as f32,
                                SkillTrack::ContextReading => 8600.0 * mult,
                                SkillTrack::Grammar => 9400.0 * mult,
                            };
                            (ReviewRating::Hard, 1u32, base_ms.round() as u32)
                        } else {
                            let base_ms = match track {
                                SkillTrack::Writing => 4200.0 * mult * strokes as f32,
                                SkillTrack::ContextReading => 6800.0 * mult,
                                SkillTrack::Grammar => 7400.0 * mult,
                            };
                            (ReviewRating::Good, 0u32, base_ms.round() as u32)
                        };

                        let eff = profile.effective_rating(
                            entry.stage,
                            track,
                            dur_ms,
                            entry.stroke_count,
                            mistakes,
                            chosen,
                        );
                        if chosen == ReviewRating::Good && eff == ReviewRating::Easy {
                            easy_upgrades += 1;
                        }
                        profile.record_attempt(
                            entry.stage,
                            track,
                            dur_ms,
                            entry.stroke_count,
                            mistakes,
                            chosen,
                        );
                        let (next_card, log) =
                            engine.review_timed(&cur_card, eff, mistakes, dur_ms, now);
                        assert!(next_card.stability().is_finite() && next_card.stability() > 0.0);
                        if let Some(ms) = next_card.fsrs_state {
                            assert!(ms.difficulty.is_finite() && ms.difficulty > 0.0);
                        }
                        snap.cards.insert(key, next_card);
                        if logs.len() < 200 {
                            logs.push(log);
                        }
                    }
                }
            }

            if day % 7 == 0 {
                let stage = CurriculumStage::ALL
                    .into_iter()
                    .rev()
                    .find(|&s| unlocked_seen[s.order()])
                    .unwrap_or(CurriculumStage::N5Hiragana);
                let (dur, ok) = if accelerated {
                    (11_000u32, true)
                } else {
                    (46_000u32, splitmix64(&mut rng) % 100 >= 30)
                };
                profile.record_reading_attempt(stage, dur, 80, ok);
                profile.record_conjugation_form_outcome("te_form", ok);
            }

            // Strictly enforce 80% non-skip gate on every newly unlocked stage.
            let (end_readiness, end_unlocked) = snap.all_stage_readiness_and_unlocks(&manifest);
            for st in CurriculumStage::ALL {
                let idx = st.order();
                if !unlocked_seen[idx] && end_unlocked[idx] {
                    if let Some(prereq) = st.prerequisite() {
                        let prereq_r = end_readiness[prereq.order()];
                        assert!(
                            prereq_r >= GATE_THRESHOLD,
                            "stage {:?} unlocked while {:?} readiness was {:.3} < 0.80 on day {day}",
                            st,
                            prereq,
                            prereq_r
                        );
                    }
                    unlocked_seen[idx] = true;
                }
            }
        }

        // Verify exact parity between O(N) helper and single-stage API on day 365.
        let (_, final_unlocked) = snap.all_stage_readiness_and_unlocks(&manifest);
        for st in CurriculumStage::ALL {
            assert_eq!(
                final_unlocked[st.order()],
                snap.is_stage_unlocked(&manifest, st),
                "unlock parity mismatch on {:?}",
                st
            );
        }

        // Verify finite timing stats across every section.
        for stats in profile.sections.values() {
            assert!(stats.ema_duration_ms.is_finite() && stats.ema_duration_ms >= 0.0);
            assert!(stats.ema_accuracy.is_finite() && (0.0..=1.0).contains(&stats.ema_accuracy));
        }
        assert!(profile.reading_ema_ms_per_char.is_finite() && profile.reading_ema_ms_per_char > 0.0);

        let learned_items = manifest
            .entries
            .iter()
            .filter(|e| snap.is_item_learned(e))
            .count();
        let retained_cards = snap
            .cards
            .values()
            .filter(|c| c.stability() >= kanji_core::RETAINED_STABILITY_DAYS)
            .count();
        let avg_stability = snap.cards.values().map(|c| c.stability()).sum::<f32>()
            / snap.cards.len().max(1) as f32;
        SimResult {
            unlocked_stages: unlocked_seen.into_iter().filter(|&u| u).count(),
            learned_items,
            retained_cards,
            avg_stability,
            easy_upgrades,
            snap,
            profile,
            logs,
        }
    };

    let fast = run_sim(true, 160, 0xBEEF_2026);
    let novice = run_sim(false, 40, 0xCAFE_2026);

    assert!(fast.easy_upgrades > 0, "expected silent Good -> Easy upgrades for accelerated learner");
    assert_eq!(fast.profile.stage_fluency(CurriculumStage::N5Hiragana), FluencyTier::Accelerated);
    assert!(
        fast.unlocked_stages >= 4,
        "expected accelerated learner to unlock >=4 stages in 365 days, got {}",
        fast.unlocked_stages
    );
    assert!(
        fast.unlocked_stages >= novice.unlocked_stages,
        "fast ({}) should unlock at least as many stages as novice ({})",
        fast.unlocked_stages,
        novice.unlocked_stages
    );
    assert!(
        fast.learned_items > novice.learned_items,
        "fast ({}) should learn more items than novice ({})",
        fast.learned_items,
        novice.learned_items
    );
    assert!(
        fast.retained_cards > novice.retained_cards,
        "fast ({}) should retain more cards than novice ({})",
        fast.retained_cards,
        novice.retained_cards
    );
    assert!(
        fast.avg_stability > novice.avg_stability,
        "fast avg stability ({:.2}) should exceed novice ({:.2})",
        fast.avg_stability,
        novice.avg_stability
    );

    // Full BackupSnapshot validation & JSON round-trip after 365 simulated days.
    for res in [&fast, &novice] {
        let backup = BackupSnapshot {
            schema_version: kanji_core::backup::BACKUP_SCHEMA_VERSION,
            exported_at: start + Duration::days(365),
            plan: None,
            adaptive_profile: res.profile.clone(),
            cards: res.snap.cards.values().cloned().collect(),
            review_logs: res.logs.clone(),
            reminders: Default::default(),
            preferences: Default::default(),
        };
        backup.validate().expect("simulated 365-day backup validates");
        let json = backup.export_json().expect("export JSON");
        let roundtrip = BackupSnapshot::import_json(&json).expect("import JSON");
        assert_eq!(roundtrip.cards.len(), backup.cards.len());
        assert_eq!(
            roundtrip.adaptive_profile.total_practice_ms,
            backup.adaptive_profile.total_practice_ms
        );
        assert_eq!(
            roundtrip.adaptive_profile.reading_samples,
            backup.adaptive_profile.reading_samples
        );
        assert_eq!(
            roundtrip.adaptive_profile.sections.len(),
            backup.adaptive_profile.sections.len()
        );
    }
}

#[cfg(feature = "sqlite")]
#[test]
fn sqlite_store_and_json_backup_round_trip() {
    use kanji_core::storage::sqlite::SqliteUserStore;
    use kanji_core::{AdaptiveProfile, BackupSnapshot, UserStore};
    let mut store = SqliteUserStore::open_in_memory().expect("sqlite in-memory");
    let now = Utc::now();
    let plan = CertificationPlan::new(
        JlptLevel::N3,
        NaiveDate::from_ymd_opt(2027, 12, 5).unwrap(),
        now,
    );
    store.save_plan(&plan).unwrap();

    let mut adaptive = AdaptiveProfile::default();
    adaptive.record_attempt(
        CurriculumStage::N5Hiragana,
        SkillTrack::ContextReading,
        1800,
        1,
        0,
        ReviewRating::Good,
    );
    adaptive.confusable_queue.push(kanji_core::ItemId::new(99));
    adaptive.record_conjugation_form_outcome("te_form", false);
    adaptive.record_conjugation_form_outcome("te_form", false);
    adaptive.record_conjugation_form_outcome("keigo", false);
    adaptive.record_reading_attempt(CurriculumStage::N5Kanji, 15_000, 75, true);
    let card = CardProgress {
        key: CardKey::new(kanji_core::ItemId::new(42), SkillTrack::Writing),
        learned_at: now,
        fsrs_state: Some(FsrsMemory {
            stability: 12.5,
            difficulty: 5.1,
        }),
        due_at: now + Duration::days(10),
        reps: 4,
        lapses: 1,
        last_reviewed_at: Some(now),
    };
    let engine = SrsEngine::default();
    let (_, timed_log) = engine.review_timed(&card, ReviewRating::Good, 0, 3450, now);
    store.record_review(&card, &timed_log, &adaptive).unwrap();

    let backup = store.export_backup().unwrap();
    let json = backup.export_json().unwrap();
    let parsed = BackupSnapshot::import_json(&json).unwrap();
    assert_eq!(parsed.cards.len(), 1);
    assert_eq!(parsed.plan.as_ref().unwrap().target_level, JlptLevel::N3);
    assert_eq!(parsed.adaptive_profile.total_practice_ms, 5000); // 1800 + 3200 normalized reading equiv
    assert_eq!(parsed.adaptive_profile.sections.len(), 2);
    assert_eq!(parsed.adaptive_profile.confusable_queue, vec![kanji_core::ItemId::new(99)]);
    assert_eq!(parsed.adaptive_profile.conjugation_weakness.get("te_form").copied(), Some(2));
    assert_eq!(parsed.adaptive_profile.conjugation_weakness.get("keigo").copied(), Some(1));
    assert_eq!(parsed.adaptive_profile.reading_samples, 1);
    assert_eq!(parsed.adaptive_profile.reading_total_chars, 75);
    assert!((parsed.adaptive_profile.reading_ema_ms_per_char - 200.0).abs() < 1e-3);
    assert_eq!(parsed.review_logs[0].duration_ms, 3450);

    // Reject corrupted stability.
    let mut bad = parsed.clone();
    bad.cards[0].fsrs_state = Some(FsrsMemory {
        stability: -5.0,
        difficulty: 5.0,
    });
    assert!(bad.validate().is_err());

    let mut store2 = SqliteUserStore::open_in_memory().unwrap();
    store2.import_backup(&parsed).unwrap();
    let snap2 = store2.load_snapshot().unwrap();
    assert_eq!(snap2.cards.len(), 1);
    assert_eq!(store2.load_plan().unwrap().unwrap().target_level, JlptLevel::N3);
    assert_eq!(store2.load_adaptive_profile().unwrap().total_practice_ms, 5000); // 1800 + 3200 normalized reading equiv
    assert_eq!(store2.load_adaptive_profile().unwrap().sections.len(), 2);
    assert_eq!(store2.load_adaptive_profile().unwrap().confusable_queue, vec![kanji_core::ItemId::new(99)]);
    assert_eq!(store2.load_adaptive_profile().unwrap().conjugation_weakness.get("te_form").copied(), Some(2));
    assert_eq!(store2.load_adaptive_profile().unwrap().conjugation_weakness.get("keigo").copied(), Some(1));
    assert_eq!(store2.load_adaptive_profile().unwrap().reading_samples, 1);
    assert_eq!(store2.load_adaptive_profile().unwrap().reading_total_chars, 75);
    assert!((store2.load_adaptive_profile().unwrap().reading_ema_ms_per_char - 200.0).abs() < 1e-3);
    assert_eq!(store2.load_review_logs(10).unwrap()[0].duration_ms, 3450);
}

#[test]
fn non_finite_stroke_start_and_web_corrupt_rescue() {
    use kanji_core::{load_web_snapshot_or_rescue, resample_user_polyline, UserStore};

    // Leading NaN point must be skipped instead of poisoning the whole polyline.
    let pts = [[f32::NAN, 0.5], [0.1, 0.5], [0.5, 0.5], [0.9, 0.5]];
    let resampled = resample_user_polyline(&pts, 16).expect("valid stroke after NaN");
    assert!(resampled.arc_length > 0.7);
    assert!(resample_user_polyline(&[[f32::NAN, f32::INFINITY]], 16).is_none());

    // Corrupt localStorage JSON must be returned verbatim for rescue + produce a warning.
    let corrupt = "{not valid json";
    let (empty_store, rescued, warning) = load_web_snapshot_or_rescue(Some(corrupt));
    assert!(empty_store.load_snapshot().unwrap().cards.is_empty());
    assert_eq!(rescued.as_deref(), Some(corrupt));
    assert!(warning.is_some());

    let (clean_store, rescued_none, warn_none) = load_web_snapshot_or_rescue(None);
    assert!(clean_store.load_snapshot().unwrap().cards.is_empty());
    assert!(rescued_none.is_none());
    assert!(warn_none.is_none());
}

#[test]
fn pack_decoders_accept_both_gzip_and_raw_postcard_and_reject_corrupt() {
    use std::io::Read;

    let manifest_gz = fs::read(data_dir().join("manifest.bin.gz")).expect("manifest exists");
    let mut manifest_raw = Vec::new();
    flate2::read::GzDecoder::new(&manifest_gz[..])
        .read_to_end(&mut manifest_raw)
        .expect("gunzip manifest");
    let m_from_gz = decode_manifest(&manifest_gz).expect("manifest from gz");
    let m_from_raw = decode_manifest(&manifest_raw).expect("manifest from raw");
    assert_eq!(m_from_gz.entries.len(), m_from_raw.entries.len());
    assert_eq!(m_from_gz.total_sentences, m_from_raw.total_sentences);

    let pack_gz = fs::read(data_dir().join(JlptLevel::N5.pack_filename())).expect("n5 pack exists");
    let mut pack_raw = Vec::new();
    flate2::read::GzDecoder::new(&pack_gz[..])
        .read_to_end(&mut pack_raw)
        .expect("gunzip n5 pack");
    let p_from_gz = decode_pack(&pack_gz).expect("pack from gz");
    let p_from_raw = decode_pack(&pack_raw).expect("pack from raw");
    assert_eq!(p_from_gz.level, p_from_raw.level);
    assert_eq!(p_from_gz.items.len(), p_from_raw.items.len());

    assert!(decode_manifest(b"not valid data").is_err());
    assert!(decode_pack(b"not valid data").is_err());
}

#[test]
fn particles_and_connectors_drill_scoping_uniqueness_and_adaptive() {
    use kanji_core::{build_particle_drill_adaptive, ParticleKind, PARTICLE_BANK};
    use std::collections::{BTreeMap, HashSet};

    assert!(PARTICLE_BANK.len() >= 90, "expected >= 90 particle entries");
    assert_eq!(PARTICLE_BANK.len(), 96);

    let mut seen_ids = HashSet::new();
    let mut by_level: BTreeMap<JlptLevel, usize> = BTreeMap::new();
    let mut by_kind: BTreeMap<ParticleKind, usize> = BTreeMap::new();

    for entry in PARTICLE_BANK {
        assert!(
            seen_ids.insert(entry.id),
            "duplicate particle entry id: {}",
            entry.id
        );
        assert_eq!(
            entry.cloze_jp.matches("＿＿").count(),
            1,
            "cloze_jp must contain exactly one blank for {}",
            entry.id
        );
        assert!(!entry.meaning.trim().is_empty(), "empty meaning: {}", entry.id);
        assert!(!entry.cloze_en.trim().is_empty(), "empty cloze_en: {}", entry.id);
        assert!(!entry.note.trim().is_empty(), "empty note: {}", entry.id);

        let mut opts = HashSet::new();
        assert!(!entry.expected.trim().is_empty());
        assert!(opts.insert(entry.expected), "duplicate expected in {}", entry.id);
        for d in entry.distractors {
            assert!(!d.trim().is_empty(), "empty distractor in {}", entry.id);
            assert!(
                opts.insert(d),
                "duplicate choice '{d}' in particle entry {}",
                entry.id
            );
        }
        assert_eq!(opts.len(), 4);
        *by_level.entry(entry.level).or_insert(0) += 1;
        *by_kind.entry(entry.kind).or_insert(0) += 1;
    }

    for lvl in JlptLevel::ALL {
        assert!(
            by_level.get(&lvl).copied().unwrap_or(0) >= 15,
            "expected >= 15 particle entries at {lvl}"
        );
    }
    for kind in [
        ParticleKind::CaseParticle,
        ParticleKind::ClauseConnector,
        ParticleKind::DiscourseConnector,
    ] {
        assert!(
            by_kind.get(&kind).copied().unwrap_or(0) >= 20,
            "expected >= 20 entries for {:?}",
            kind
        );
    }

    let empty_weak = BTreeMap::new();
    for lvl in JlptLevel::ALL {
        let a = build_particle_drill_adaptive(lvl, 20261229, 20, &empty_weak);
        let b = build_particle_drill_adaptive(lvl, 20261229, 20, &empty_weak);
        assert_eq!(a, b);
        assert_eq!(a.len(), 20);
        assert!(build_particle_drill_adaptive(lvl, 42, 0, &empty_weak).is_empty());
        for p in &a {
            assert!(p.level <= lvl, "level leak: {} > {}", p.level, lvl);
            assert!(p.matches_choice(p.correct_index));
            assert_eq!(p.choices[p.correct_index], p.expected);
            let uniq: HashSet<&str> = p.choices.iter().map(|s| s.as_str()).collect();
            assert_eq!(uniq.len(), 4);
        }
    }

    // Weak category prioritization check across multiple seeds.
    let mut weak = BTreeMap::new();
    weak.insert(ParticleKind::CaseParticle.code().to_string(), 6);
    let mut boosted_hits = 0usize;
    let mut baseline_hits = 0usize;
    for seed in 1u64..=12 {
        boosted_hits += build_particle_drill_adaptive(JlptLevel::N1, seed, 16, &weak)
            .iter()
            .filter(|p| p.kind == ParticleKind::CaseParticle)
            .count();
        baseline_hits += build_particle_drill_adaptive(JlptLevel::N1, seed, 16, &empty_weak)
            .iter()
            .filter(|p| p.kind == ParticleKind::CaseParticle)
            .count();
    }
    assert!(
        boosted_hits > baseline_hits,
        "weakness boost failed: boosted={boosted_hits} baseline={baseline_hits}"
    );
}

#[test]
fn adverbs_correlative_and_degree_drill_tests() {
    use kanji_core::{build_adverb_drill_adaptive, AdverbKind, ADVERB_BANK};
    use std::collections::{BTreeMap, HashSet};

    assert_eq!(ADVERB_BANK.len(), 90);
    let mut seen_ids = HashSet::new();
    let mut seen_expected = HashSet::new();
    let mut by_level: BTreeMap<JlptLevel, usize> = BTreeMap::new();
    let mut by_kind: BTreeMap<AdverbKind, usize> = BTreeMap::new();

    for entry in ADVERB_BANK {
        assert!(seen_ids.insert(entry.id), "duplicate adverb id: {}", entry.id);
        assert!(
            seen_expected.insert(entry.expected),
            "duplicate expected adverb '{}' ({})",
            entry.expected,
            entry.id
        );
        assert_eq!(
            entry.cloze_jp.matches("＿＿").count(),
            1,
            "cloze_jp must contain exactly one blank for {}",
            entry.id
        );
        assert!(!entry.reading.trim().is_empty(), "empty reading: {}", entry.id);
        assert!(!entry.meaning.trim().is_empty(), "empty meaning: {}", entry.id);
        assert!(!entry.cloze_en.trim().is_empty(), "empty cloze_en: {}", entry.id);
        assert!(!entry.note.trim().is_empty(), "empty note: {}", entry.id);

        let mut opts = HashSet::new();
        assert!(opts.insert(entry.expected), "dup expected: {}", entry.id);
        for d in entry.distractors {
            assert!(!d.trim().is_empty(), "empty distractor: {}", entry.id);
            assert!(opts.insert(d), "dup choice '{d}' in {}", entry.id);
        }
        assert_eq!(opts.len(), 4);
        *by_level.entry(entry.level).or_insert(0) += 1;
        *by_kind.entry(entry.kind).or_insert(0) += 1;
    }

    for lvl in JlptLevel::ALL {
        assert_eq!(by_level.get(&lvl).copied(), Some(18), "expected 18 adverbs at {lvl}");
    }
    for kind in [
        AdverbKind::Correlative,
        AdverbKind::DegreeFrequency,
        AdverbKind::StanceManner,
    ] {
        assert!(
            by_kind.get(&kind).copied().unwrap_or(0) >= 25,
            "expected >= 25 entries for {:?}",
            kind
        );
    }

    let empty_weak = BTreeMap::new();
    for lvl in JlptLevel::ALL {
        let a = build_adverb_drill_adaptive(lvl, 20261229, 18, &empty_weak);
        let b = build_adverb_drill_adaptive(lvl, 20261229, 18, &empty_weak);
        assert_eq!(a, b);
        assert_eq!(a.len(), 18);
        assert!(build_adverb_drill_adaptive(lvl, 7, 0, &empty_weak).is_empty());
        for p in &a {
            assert!(p.level <= lvl);
            assert!(p.matches_choice(p.correct_index));
            assert_eq!(p.choices[p.correct_index], p.expected);
            let uniq: HashSet<&str> = p.choices.iter().map(|s| s.as_str()).collect();
            assert_eq!(uniq.len(), 4);
        }
    }

    let mut weak = BTreeMap::new();
    weak.insert(AdverbKind::Correlative.code().to_string(), 6);
    let mut boosted_hits = 0usize;
    let mut baseline_hits = 0usize;
    for seed in 1u64..=12 {
        boosted_hits += build_adverb_drill_adaptive(JlptLevel::N1, seed, 16, &weak)
            .iter()
            .filter(|p| p.kind == AdverbKind::Correlative)
            .count();
        baseline_hits += build_adverb_drill_adaptive(JlptLevel::N1, seed, 16, &empty_weak)
            .iter()
            .filter(|p| p.kind == AdverbKind::Correlative)
            .count();
    }
    assert!(
        boosted_hits > baseline_hits,
        "adverb weakness boost failed: boosted={boosted_hits} baseline={baseline_hits}"
    );
}

#[test]
fn kana_to_romaji_hepburn_comprehensive() {
    use kanji_core::{clean_kana_reading, kana_to_romaji};

    assert_eq!(clean_kana_reading("た.べる"), "たべる");
    assert_eq!(clean_kana_reading(" -ご・ "), "ご");
    assert_eq!(kana_to_romaji("べんきょう"), "benkyou");
    assert_eq!(kana_to_romaji("がっこう"), "gakkou");
    assert_eq!(kana_to_romaji("た.べる"), "taberu");
    assert_eq!(kana_to_romaji("きって"), "kitte");
    assert_eq!(kana_to_romaji("まっちゃ"), "matcha");
    assert_eq!(kana_to_romaji("ざっし"), "zasshi");
    assert_eq!(kana_to_romaji("しんよう"), "shin'you");
    assert_eq!(kana_to_romaji("けんい"), "ken'i");
    assert_eq!(kana_to_romaji("コーヒー"), "koohii");
    assert_eq!(kana_to_romaji("テーブル"), "teeburu");
    assert_eq!(kana_to_romaji("パーティー"), "paatii");
    assert_eq!(kana_to_romaji("しゃしん"), "shashin");
    assert_eq!(kana_to_romaji("じゅぎょう"), "jugyou");
    assert_eq!(kana_to_romaji("ふぁいる"), "fairu");
    assert_eq!(kana_to_romaji("てぃーしゃつ"), "tiishatsu");
    assert_eq!(kana_to_romaji("を"), "o");
}

#[test]
fn reminder_settings_persistence_and_backup_round_trip() {
    use chrono::NaiveDate;
    use kanji_core::{
        build_native_reminder_payload, BackupSnapshot, CertificationPlan, InMemoryUserStore,
        JlptLevel, ReminderSettings, UserStore, ALL_WEEKDAYS_MASK, MAX_REMINDER_SLOTS,
    };

    let mut settings = ReminderSettings::default();
    assert!(!settings.enabled);
    assert_eq!(settings.slots.len(), 1);
    assert!(settings.add_slot(8, 15, 0b001_1111));
    settings.enabled = true;
    settings.toggle_slot_day(1, 0);
    assert!(!settings.slots[0].is_day_enabled(0));
    // Toggling off the last remaining day is prevented.
    let mut single_day = ReminderSettings::default();
    single_day.slots[0].weekdays_mask = 0b000_0001;
    single_day.toggle_slot_day(1, 0);
    assert_eq!(single_day.slots[0].weekdays_mask, 0b000_0001);
    // Max slot cap.
    for i in 0..10 {
        settings.add_slot((10 + i) % 24, 0, ALL_WEEKDAYS_MASK);
    }
    assert_eq!(settings.slots.len(), MAX_REMINDER_SLOTS);
    settings.remove_slot(2);
    assert_eq!(settings.slots.len(), MAX_REMINDER_SLOTS - 1);
    assert!(settings.validate().is_ok());

    // Payload with & without exam countdown.
    let payload_no_exam = build_native_reminder_payload(&settings, JlptLevel::N5, None);
    assert!(payload_no_exam.enabled);
    assert_eq!(payload_no_exam.slots.len(), settings.slots.len());
    let payload_with_exam = build_native_reminder_payload(&settings, JlptLevel::N4, Some(42));
    assert_eq!(payload_with_exam.messages.len(), payload_no_exam.messages.len() + 3);
    assert!(payload_with_exam
        .messages
        .iter()
        .any(|m| m.title.contains("42 days until N4")));

    // InMemory round-trip including clear_plan.
    let mut mem = InMemoryUserStore::default();
    let plan = CertificationPlan::new(
        JlptLevel::N5,
        NaiveDate::from_ymd_opt(2027, 7, 4).unwrap(),
        Utc::now(),
    );
    mem.save_plan(&plan).unwrap();
    mem.save_reminders(&settings).unwrap();
    let exported = mem.export_backup().unwrap().export_json().unwrap();
    let restored_snap = BackupSnapshot::import_json(&exported).unwrap();
    assert_eq!(restored_snap.reminders, settings);
    assert_eq!(restored_snap.plan.as_ref().unwrap().target_date, plan.target_date);
    mem.clear_plan().unwrap();
    assert!(mem.load_plan().unwrap().is_none());

    // Legacy backup JSON without "reminders" field still imports cleanly.
    let mut val: serde_json::Value = serde_json::from_str(&exported).unwrap();
    val.as_object_mut().unwrap().remove("reminders");
    let legacy_snap = BackupSnapshot::import_json(&serde_json::to_string(&val).unwrap()).unwrap();
    assert_eq!(legacy_snap.reminders, ReminderSettings::default());

    #[cfg(feature = "sqlite")]
    {
        use kanji_core::storage::sqlite::SqliteUserStore;
        let mut sq = SqliteUserStore::open_in_memory().unwrap();
        sq.save_plan(&plan).unwrap();
        sq.save_reminders(&settings).unwrap();
        assert_eq!(sq.load_reminders().unwrap(), settings);
        assert_eq!(sq.load_plan().unwrap().unwrap().target_date, plan.target_date);
        let sq_json = sq.export_backup().unwrap().export_json().unwrap();
        let mut sq2 = SqliteUserStore::open_in_memory().unwrap();
        sq2.import_backup(&BackupSnapshot::import_json(&sq_json).unwrap())
            .unwrap();
        assert_eq!(sq2.load_reminders().unwrap(), settings);
        sq2.clear_plan().unwrap();
        assert!(sq2.load_plan().unwrap().is_none());
    }
}

#[test]
fn word_of_day_pool_real_corpus_all_levels_and_4h_rotation() {
    use chrono::TimeZone;
    use kanji_core::{
        active_unlocked_level, build_word_of_day_pool, pick_word_for_time, rotation_slot_4h,
        ProgressSnapshot,
    };

    let (manifest, _) = load_all_items();
    let now = Utc.with_ymd_and_hms(2026, 12, 30, 12, 0, 0).unwrap();
    let empty = ProgressSnapshot::default();
    assert_eq!(active_unlocked_level(&manifest, &empty, now), JlptLevel::N5);

    let pool = build_word_of_day_pool(&manifest, &empty, now, 240);
    assert_eq!(pool.active_level, JlptLevel::N5);
    assert_eq!(pool.rotation_hours, 4);
    assert!(pool.words.len() >= 100 && pool.words.len() <= 240);
    for w in &pool.words {
        assert_eq!(w.level, JlptLevel::N5);
        assert!(!w.word.is_empty());
        assert!(!w.kana.is_empty());
        assert!(!w.romaji.is_empty() && w.romaji.is_ascii());
        assert!(!w.english.is_empty());
    }

    // Same 4-hour block -> same word; +4 hours -> next word.
    let same_slot = now + Duration::hours(3);
    let next_slot = now + Duration::hours(4);
    assert_eq!(rotation_slot_4h(now), rotation_slot_4h(same_slot));
    assert_eq!(rotation_slot_4h(now) + 1, rotation_slot_4h(next_slot));
    let w0 = pick_word_for_time(&pool.words, now, 0).unwrap();
    let w_same = pick_word_for_time(&pool.words, same_slot, 0).unwrap();
    let w_next = pick_word_for_time(&pool.words, next_slot, 0).unwrap();
    let w_manual = pick_word_for_time(&pool.words, now, 1).unwrap();
    assert_eq!(w0, w_same);
    assert_ne!(w0.item_id, w_next.item_id);
    assert_eq!(w_next, w_manual);

    // Every JLPT tier produces a clean word pool when unlocked.
    let mut all_retained = ProgressSnapshot::default();
    for lvl in JlptLevel::ALL {
        let lvl_pool = build_word_of_day_pool(&manifest, &all_retained, now, 50);
        assert_eq!(lvl_pool.active_level, lvl);
        assert!(!lvl_pool.words.is_empty());
        for w in &lvl_pool.words {
            assert_eq!(w.level, lvl);
            assert!(!w.kana.is_empty() && !w.romaji.is_empty() && !w.english.is_empty());
        }
        for e in manifest.entries_in_level(lvl) {
            let mut tracks = vec![e.primary_track()];
            if e.has_writing_track() {
                tracks.push(SkillTrack::Writing);
            }
            for track in tracks {
                all_retained.cards.insert(
                    CardKey::new(e.id, track),
                    CardProgress {
                        key: CardKey::new(e.id, track),
                        learned_at: now - Duration::days(30),
                        fsrs_state: Some(FsrsMemory {
                            stability: 20.0,
                            difficulty: 4.0,
                        }),
                        due_at: now + Duration::days(15),
                        reps: 4,
                        lapses: 0,
                        last_reviewed_at: Some(now - Duration::days(2)),
                    },
                );
            }
        }
    }
}

#[test]
fn prompt_cues_never_leak_target_across_all_packs() {
    use kanji_core::{match_prompt_cues, meaning_to_reading_cue, writing_prompt_cues};

    let has_kanji = |s: &str| {
        s.chars()
            .any(|c| matches!(c, '\u{4E00}'..='\u{9FFF}' | '\u{3400}'..='\u{4DBF}' | '々'))
    };
    let has_jp = |s: &str| {
        s.chars().any(|c| {
            matches!(
                c,
                '\u{3040}'..='\u{309F}'
                    | '\u{30A0}'..='\u{30FF}'
                    | '\u{4E00}'..='\u{9FFF}'
                    | '\u{3400}'..='\u{4DBF}'
                    | '々'
            )
        })
    };

    let mut all_items = Vec::new();
    for lvl in JlptLevel::ALL {
        let bytes = fs::read(data_dir().join(lvl.pack_filename())).expect("pack exists");
        let pack = decode_pack(&bytes).expect("pack decodes");
        all_items.extend(pack.items);
    }
    assert!(all_items.len() >= 6000);

    for item in &all_items {
        let mc = match_prompt_cues(item);
        assert!(
            !mc.primary.trim().is_empty(),
            "empty match primary for {:?} {} ({})",
            item.kind,
            item.literal,
            item.primary_reading()
        );
        assert!(
            !mc.primary.contains(&item.literal),
            "match primary leaks literal for {:?} {}: primary={:?}",
            item.kind,
            item.literal,
            mc.primary
        );
        if let Some(sub) = &mc.secondary {
            assert!(
                !sub.contains(&item.literal),
                "match secondary leaks literal for {:?} {}: sub={:?}",
                item.kind,
                item.literal,
                sub
            );
        }

        let is_kana_item = matches!(
            item.kind,
            ItemKind::Hiragana | ItemKind::Katakana | ItemKind::KanaDrill
        ) || (item.kind == ItemKind::Vocab && !has_kanji(&item.literal));
        if is_kana_item {
            assert!(
                !mc.is_japanese_primary,
                "kana item should use romaji primary: {:?} {} -> {:?}",
                item.kind,
                item.literal,
                mc
            );
            assert!(
                !has_jp(&mc.primary),
                "kana match primary contains JP script: {:?} {} reading={:?} -> {:?}",
                item.kind,
                item.literal,
                item.primary_reading(),
                mc
            );
            if let Some(sub) = &mc.secondary {
                assert!(
                    !has_jp(sub),
                    "kana match secondary contains JP script: {:?} {} meaning={:?} -> {:?}",
                    item.kind,
                    item.literal,
                    item.primary_meaning(),
                    mc
                );
            }
        }

        if item.has_writing_track() {
            let wc = writing_prompt_cues(item);
            assert!(
                !wc.primary.trim().is_empty(),
                "empty writing primary for {:?} {}",
                item.kind,
                item.literal
            );
            assert!(
                !wc.primary.contains(&item.literal),
                "writing primary leaks literal for {:?} {}: {:?}",
                item.kind,
                item.literal,
                wc
            );
            if let Some(sub) = &wc.secondary {
                assert!(
                    !sub.contains(&item.literal),
                    "writing secondary leaks literal for {:?} {}: {:?}",
                    item.kind,
                    item.literal,
                    wc
                );
            }
            if matches!(item.kind, ItemKind::Hiragana | ItemKind::Katakana) {
                assert!(
                    !has_jp(&wc.primary),
                    "kana writing primary contains JP script: {:?} {} -> {:?}",
                    item.kind,
                    item.literal,
                    wc
                );
                if let Some(sub) = &wc.secondary {
                    assert!(
                        !has_jp(sub),
                        "kana writing secondary contains JP script: {:?} {} -> {:?}",
                        item.kind,
                        item.literal,
                        wc
                    );
                }
            }
        }

        let mtr = meaning_to_reading_cue(item);
        if matches!(item.kind, ItemKind::Hiragana | ItemKind::Katakana) {
            assert!(
                mtr.is_none(),
                "single kana must not produce MeaningToReading cue: {:?}",
                item.literal
            );
        } else if let Some(cue) = mtr {
            assert!(!cue.trim().is_empty());
            assert!(
                !has_jp(&cue),
                "MTR cue contains JP script for {:?} {}: {:?}",
                item.kind,
                item.literal,
                cue
            );
            assert!(
                !cue.contains(&item.literal),
                "MTR cue leaks literal for {:?} {}: {:?}",
                item.kind,
                item.literal,
                cue
            );
        }
    }

    let find = |stage: CurriculumStage, lit: &str| {
        all_items
            .iter()
            .find(|it| it.stage == stage && it.literal == lit)
            .unwrap_or_else(|| panic!("missing {stage:?}:{lit}"))
    };

    let h_a = match_prompt_cues(find(CurriculumStage::N5Hiragana, "あ"));
    assert_eq!(h_a.primary, "a");
    assert!(!h_a.is_japanese_primary);
    let h_wo = match_prompt_cues(find(CurriculumStage::N5Hiragana, "を"));
    assert_eq!(h_wo.primary, "wo");
    let k_a = match_prompt_cues(find(CurriculumStage::N5Katakana, "ア"));
    assert_eq!(k_a.primary, "a");
    let k_wo = match_prompt_cues(find(CurriculumStage::N5Katakana, "ヲ"));
    assert_eq!(k_wo.primary, "wo");
    let k_dash = match_prompt_cues(find(CurriculumStage::N5Katakana, "ー"));
    assert_eq!(k_dash.primary, "long vowel mark");
    let k_dak = match_prompt_cues(find(CurriculumStage::N5Katakana, "゛"));
    assert_eq!(k_dak.primary, "dakuten voicing mark");
    let k_handak = match_prompt_cues(find(CurriculumStage::N5Katakana, "゜"));
    assert_eq!(k_handak.primary, "handakuten semi-voicing mark");
    let d_gakkou = match_prompt_cues(find(CurriculumStage::N5Hiragana, "がっこう"));
    assert_eq!(d_gakkou.primary, "gakkou");
    let d_numeri = match_prompt_cues(find(CurriculumStage::N5Hiragana, "ぬめり"));
    assert_eq!(d_numeri.primary, "numeri");
    assert_eq!(d_numeri.secondary.as_deref(), Some("Hiragana · confusable pair"));
    let d_sheets = match_prompt_cues(find(CurriculumStage::N5Katakana, "シーツ"));
    assert_eq!(d_sheets.primary, "shiitsu");
    assert_eq!(d_sheets.secondary.as_deref(), Some("sheets"));
    let d_rest = match_prompt_cues(find(CurriculumStage::N5Katakana, "レストラン"));
    assert_eq!(d_rest.primary, "resutoran");
    assert_eq!(d_rest.secondary.as_deref(), Some("restaurant"));
    let kanji_nichi = match_prompt_cues(find(CurriculumStage::N5Kanji, "日"));
    assert!(kanji_nichi.is_japanese_primary);
    assert!(!kanji_nichi.primary.contains('日'));
    if let Some(sub) = &kanji_nichi.secondary {
        assert!(!sub.contains('日'));
    }
}

#[test]
fn update_checker_semver_parsing_and_preferences_roundtrip() {
    use kanji_core::{
        is_allowed_release_url, is_newer_version, parse_github_release_status, AppPreferences,
        ReleasePlatform,
    };

    assert!(is_newer_version("0.1.0", "v0.1.1"));
    assert!(is_newer_version("0.1.0", "0.2"));
    assert!(is_newer_version("0.1.0", "1.0.0+build.5"));
    assert!(is_newer_version("0.2.0-beta.1", "0.2.0"));
    assert!(!is_newer_version("0.1.1", "v0.1.1"));
    assert!(!is_newer_version("0.2.0", "v0.1.9"));
    assert!(!is_newer_version("0.1.0", "0.1.0-alpha.1"));
    assert!(!is_newer_version("0.1.0", "invalid"));
    assert!(is_allowed_release_url(
        "https://github.com/aanunthe/benkyou/releases/tag/v0.1.1"
    ));
    assert!(!is_allowed_release_url("https://evil.example/benkyou.apk"));

    let valid_json = r#"{
        "tag_name": "v0.2.0",
        "draft": false,
        "prerelease": false,
        "html_url": "https://github.com/aanunthe/benkyou/releases/tag/v0.2.0",
        "body": "Faster drills and cleaner widget scaling.",
        "assets": [
            {
                "name": "Benkyou-android.apk",
                "browser_download_url": "https://github.com/aanunthe/benkyou/releases/download/v0.2.0/Benkyou-android.apk"
            },
            {
                "name": "Benkyou-ios-unsigned.ipa",
                "browser_download_url": "https://github.com/aanunthe/benkyou/releases/download/v0.2.0/Benkyou-ios-unsigned.ipa"
            }
        ]
    }"#;
    let android_info = parse_github_release_status(valid_json, "0.1.1", ReleasePlatform::Android)
        .unwrap()
        .expect("android update expected");
    assert_eq!(android_info.version, "0.2.0");
    assert!(android_info.download_url.ends_with(".apk"));

    let ios_info = parse_github_release_status(valid_json, "0.1.1", ReleasePlatform::Ios)
        .unwrap()
        .expect("ios update expected");
    assert!(ios_info.download_url.ends_with(".ipa"));

    let other_info = parse_github_release_status(valid_json, "0.1.1", ReleasePlatform::Other)
        .unwrap()
        .expect("other update expected");
    assert_eq!(other_info.download_url, other_info.release_url);

    assert!(
        parse_github_release_status(valid_json, "0.2.0", ReleasePlatform::Android)
            .unwrap()
            .is_none()
    );

    let draft_json = r#"{"tag_name": "v0.9.0", "draft": true, "prerelease": false}"#;
    assert!(
        parse_github_release_status(draft_json, "0.1.0", ReleasePlatform::Android)
            .unwrap()
            .is_none()
    );
    let pre_json = r#"{"tag_name": "v0.9.0", "draft": false, "prerelease": true}"#;
    assert!(
        parse_github_release_status(pre_json, "0.1.0", ReleasePlatform::Android)
            .unwrap()
            .is_none()
    );

    let hostile_json = r#"{
        "tag_name": "v0.3.0",
        "html_url": "https://evil.example/fake",
        "assets": [
            {
                "name": "Benkyou-android.apk",
                "browser_download_url": "https://evil.example/Benkyou-android.apk"
            }
        ]
    }"#;
    let safe_info = parse_github_release_status(hostile_json, "0.1.0", ReleasePlatform::Android)
        .unwrap()
        .expect("safe fallback update expected");
    assert_eq!(
        safe_info.release_url,
        "https://github.com/aanunthe/benkyou/releases/latest"
    );
    assert_eq!(safe_info.download_url, safe_info.release_url);

    // Web fallback JSON from github.com/.../releases/latest (no html_url or assets).
    let web_fallback_json =
        r#"{"id":504207080,"tag_name":"v0.1.2","update_url":"/aanunthe/benkyou/releases/tag/v0.1.2"}"#;
    let fallback_info =
        parse_github_release_status(web_fallback_json, "0.1.1", ReleasePlatform::Android)
            .unwrap()
            .expect("web fallback update expected");
    assert_eq!(
        fallback_info.release_url,
        "https://github.com/aanunthe/benkyou/releases/tag/v0.1.2"
    );
    assert_eq!(fallback_info.download_url, fallback_info.release_url);

    // In-memory and SQLite round-trip + backward-compatible backup import when `preferences` is absent.
    use kanji_core::{BackupSnapshot, InMemoryUserStore, UserStore};
    let custom_prefs = AppPreferences {
        onboarding_completed: true,
        auto_check_updates: false,
    };
    let mut mem_store = InMemoryUserStore::default();
    assert_eq!(mem_store.load_preferences().unwrap(), AppPreferences::default());
    mem_store.save_preferences(&custom_prefs).unwrap();
    let exported = mem_store.export_backup().unwrap().export_json().unwrap();

    #[cfg(feature = "sqlite")]
    {
        let mut store = kanji_core::storage::sqlite::SqliteUserStore::open_in_memory().unwrap();
        assert_eq!(store.load_preferences().unwrap(), AppPreferences::default());
        store.save_preferences(&custom_prefs).unwrap();
        assert_eq!(store.load_preferences().unwrap(), custom_prefs);

        let sq_exported = store.export_backup().unwrap().export_json().unwrap();
        let mut restored_store =
            kanji_core::storage::sqlite::SqliteUserStore::open_in_memory().unwrap();
        restored_store
            .import_backup(&BackupSnapshot::import_json(&sq_exported).unwrap())
            .unwrap();
        assert_eq!(restored_store.load_preferences().unwrap(), custom_prefs);
    }

    let mut legacy_val: serde_json::Value = serde_json::from_str(&exported).unwrap();
    legacy_val.as_object_mut().unwrap().remove("preferences");
    let legacy_snap = BackupSnapshot::import_json(&legacy_val.to_string()).unwrap();
    assert_eq!(legacy_snap.preferences, AppPreferences::default());
}

#[test]
fn exam_goal_changes_pace_by_date_level_and_novice_throttle() {
    use chrono::Duration;
    use kanji_core::{
        build_adaptive_session, build_intensive_drill, AdaptiveProfile, CardKey, CardProgress,
        CertificationPlan, CurriculumStage, FluencyTier, JlptLevel, ProgressSnapshot, SkillTrack,
    };

    let manifest_bytes = fs::read(data_dir().join("manifest.bin.gz")).expect("manifest exists");
    let manifest = decode_manifest(&manifest_bytes).expect("manifest decodes");
    let now = Utc::now();
    let today = now.date_naive();
    let empty = ProgressSnapshot::default();
    let steady = AdaptiveProfile::default();

    let n1_185 = CertificationPlan::new(JlptLevel::N1, today + Duration::days(185), now);
    let n1_339 = CertificationPlan::new(JlptLevel::N1, today + Duration::days(339), now);
    let n5_185 = CertificationPlan::new(JlptLevel::N5, today + Duration::days(185), now);
    let n1_14 = CertificationPlan::new(JlptLevel::N1, today + Duration::days(14), now);
    let n1_past = CertificationPlan::new(JlptLevel::N1, today - Duration::days(1), now);

    // Day 0 N1 goal still strictly enforces N5Hiragana-only unlock gate.
    let s_n1_185 = build_adaptive_session(&manifest, &empty, &steady, Some(&n1_185), now, 40);
    let s_n1_339 = build_adaptive_session(&manifest, &empty, &steady, Some(&n1_339), now, 40);
    let s_n5_185 = build_adaptive_session(&manifest, &empty, &steady, Some(&n5_185), now, 40);
    assert!(s_n1_185.cards.iter().all(|c| c.stage == CurriculumStage::N5Hiragana));
    assert!(s_n1_185.quota.new_items_target > s_n1_339.quota.new_items_target);
    assert!(s_n1_339.quota.new_items_target > s_n5_185.quota.new_items_target);

    // Print concrete targets so verification output records real July/Dec 2027 figures.
    println!(
        "PACE_TARGETS: N1+185d={} N1+339d={} N5+185d={}",
        s_n1_185.quota.new_items_target,
        s_n1_339.quota.new_items_target,
        s_n5_185.quota.new_items_target
    );

    // Loaded due queue confirms total session & intensive drill sizes scale up with goal urgency.
    let mut loaded = ProgressSnapshot::default();
    let due_past = now - Duration::days(3);
    for e in manifest.entries_in_stage(CurriculumStage::N5Hiragana) {
        let mut cp = CardProgress::newly_learned(CardKey::new(e.id, SkillTrack::ContextReading), due_past);
        cp.due_at = due_past;
        loaded.cards.insert(cp.key, cp);
        if e.has_writing_track() {
            let mut wp = CardProgress::newly_learned(CardKey::new(e.id, SkillTrack::Writing), due_past);
            wp.due_at = due_past;
            loaded.cards.insert(wp.key, wp);
        }
    }
    let l_n1_185 = build_adaptive_session(&manifest, &loaded, &steady, Some(&n1_185), now, 40);
    let l_n1_339 = build_adaptive_session(&manifest, &loaded, &steady, Some(&n1_339), now, 40);
    let l_n5_185 = build_adaptive_session(&manifest, &loaded, &steady, Some(&n5_185), now, 40);
    assert!(l_n1_185.cards.len() > l_n1_339.cards.len());
    assert!(l_n1_339.cards.len() > l_n5_185.cards.len());

    let i_n1_185 = build_intensive_drill(&manifest, &loaded, &steady, Some(&n1_185), now, 30);
    let i_n5_185 = build_intensive_drill(&manifest, &loaded, &steady, Some(&n5_185), now, 30);
    assert!(i_n1_185.cards.len() > i_n5_185.cards.len());

    // Tight 14-day N1 deadline stays capped at (50 new, 140 cards) for Steady.
    let s_n1_14 = build_adaptive_session(&manifest, &loaded, &steady, Some(&n1_14), now, 40);
    assert!(s_n1_14.quota.new_items_target <= 50);
    assert!(s_n1_14.cards.len() <= 140);
    assert_eq!(s_n1_14.quota.new_items_target, 50);

    // Novice profile under tight 14-day N1 deadline throttles to (12 new, 56 cards), above base 4.
    let mut novice = AdaptiveProfile::default();
    for _ in 0..4 {
        novice.record_attempt(
            CurriculumStage::N5Hiragana,
            SkillTrack::ContextReading,
            12_000,
            1,
            2,
            ReviewRating::Again,
        );
    }
    assert_eq!(novice.stage_fluency(CurriculumStage::N5Hiragana), FluencyTier::Novice);
    let s_novice = build_adaptive_session(&manifest, &loaded, &novice, Some(&n1_14), now, 40);
    assert!(s_novice.quota.new_items_target > 4);
    assert!(s_novice.quota.new_items_target <= 12);
    assert!(s_novice.cards.len() <= 56);

    // Passed exam date falls back cleanly to base adaptive pace.
    let s_past = build_adaptive_session(&manifest, &empty, &steady, Some(&n1_past), now, 40);
    let s_none = build_adaptive_session(&manifest, &empty, &steady, None, now, 40);
    assert_eq!(s_past.quota.new_items_target, s_none.quota.new_items_target);
    assert_eq!(s_past.cards.len(), s_none.cards.len());
}

#[test]
fn kana_breakdown_covers_hiragana_katakana_digraphs_and_marks() {
    use kanji_core::{format_kana_breakdown, kana_breakdown_for};

    assert_eq!(format_kana_breakdown("あさ"), "あ(a) · さ(sa)");
    assert_eq!(
        kana_breakdown_for("アイス", "あいす"),
        "ア(a) · イ(i) · ス(su)"
    );
    assert_eq!(
        kana_breakdown_for("学校", "がっこう"),
        "が(ga) · っ(pause) · こ(ko) · う(u)"
    );
    assert_eq!(kana_breakdown_for("水", "みず, すい"), "み(mi) · ず(zu)");
    assert_eq!(format_kana_breakdown("きゃく"), "きゃ(kya) · く(ku)");
    assert_eq!(
        format_kana_breakdown("シーツ"),
        "シ(shi) · ー(long) · ツ(tsu)"
    );
    assert_eq!(
        format_kana_breakdown("パーティー"),
        "パ(pa) · ー(long) · ティ(ti) · ー(long)"
    );
    assert_eq!(
        format_kana_breakdown("ファッション"),
        "ファ(fa) · ッ(pause) · ショ(sho) · ン(n)"
    );
    assert_eq!(
        format_kana_breakdown("みずをのむ"),
        "み(mi) · ず(zu) · を(wo) · の(no) · む(mu)"
    );
    assert_eq!(
        format_kana_breakdown("ガ・ザ・ダ・バ"),
        "ガ(ga) · ザ(za) · ダ(da) · バ(ba)"
    );
    assert_eq!(format_kana_breakdown("゛"), "゛(dakuten)");
    assert_eq!(format_kana_breakdown("゜"), "゜(handakuten)");
    assert_eq!(kana_breakdown_for("school", ""), "");
}
