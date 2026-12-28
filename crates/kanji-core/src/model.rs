use serde::{Deserialize, Serialize};
use std::fmt;

/// The 5 official JLPT proficiency tiers (Hiragana & Katakana are folded into N5).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum JlptLevel {
    N5,
    N4,
    N3,
    N2,
    N1,
}

impl JlptLevel {
    pub const ALL: [JlptLevel; 5] = [
        JlptLevel::N5,
        JlptLevel::N4,
        JlptLevel::N3,
        JlptLevel::N2,
        JlptLevel::N1,
    ];

    pub fn code(self) -> &'static str {
        match self {
            JlptLevel::N5 => "N5",
            JlptLevel::N4 => "N4",
            JlptLevel::N3 => "N3",
            JlptLevel::N2 => "N2",
            JlptLevel::N1 => "N1",
        }
    }

    pub fn pack_filename(self) -> &'static str {
        match self {
            JlptLevel::N5 => "pack_n5.bin.gz",
            JlptLevel::N4 => "pack_n4.bin.gz",
            JlptLevel::N3 => "pack_n3.bin.gz",
            JlptLevel::N2 => "pack_n2.bin.gz",
            JlptLevel::N1 => "pack_n1.bin.gz",
        }
    }

    pub fn stages(self) -> &'static [CurriculumStage] {
        match self {
            JlptLevel::N5 => &[
                CurriculumStage::N5Hiragana,
                CurriculumStage::N5Katakana,
                CurriculumStage::N5Kanji,
            ],
            JlptLevel::N4 => &[CurriculumStage::N4Kanji],
            JlptLevel::N3 => &[CurriculumStage::N3Kanji],
            JlptLevel::N2 => &[CurriculumStage::N2Kanji],
            JlptLevel::N1 => &[CurriculumStage::N1Kanji],
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s.trim().to_ascii_uppercase().as_str() {
            "N5" => Some(JlptLevel::N5),
            "N4" => Some(JlptLevel::N4),
            "N3" => Some(JlptLevel::N3),
            "N2" => Some(JlptLevel::N2),
            "N1" => Some(JlptLevel::N1),
            _ => None,
        }
    }
}

impl fmt::Display for JlptLevel {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.code())
    }
}

/// Ordered curriculum stages across the 5 JLPT levels.
/// N5 contains Hiragana and Katakana first, followed by N5 Kanji.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum CurriculumStage {
    N5Hiragana,
    N5Katakana,
    N5Kanji,
    N4Kanji,
    N3Kanji,
    N2Kanji,
    N1Kanji,
}

impl CurriculumStage {
    pub const ALL: [CurriculumStage; 7] = [
        CurriculumStage::N5Hiragana,
        CurriculumStage::N5Katakana,
        CurriculumStage::N5Kanji,
        CurriculumStage::N4Kanji,
        CurriculumStage::N3Kanji,
        CurriculumStage::N2Kanji,
        CurriculumStage::N1Kanji,
    ];

    pub fn level(self) -> JlptLevel {
        match self {
            CurriculumStage::N5Hiragana
            | CurriculumStage::N5Katakana
            | CurriculumStage::N5Kanji => JlptLevel::N5,
            CurriculumStage::N4Kanji => JlptLevel::N4,
            CurriculumStage::N3Kanji => JlptLevel::N3,
            CurriculumStage::N2Kanji => JlptLevel::N2,
            CurriculumStage::N1Kanji => JlptLevel::N1,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            CurriculumStage::N5Hiragana => "Hiragana",
            CurriculumStage::N5Katakana => "Katakana",
            CurriculumStage::N5Kanji => "N5 Kanji",
            CurriculumStage::N4Kanji => "N4 Kanji",
            CurriculumStage::N3Kanji => "N3 Kanji",
            CurriculumStage::N2Kanji => "N2 Kanji",
            CurriculumStage::N1Kanji => "N1 Kanji",
        }
    }

    pub fn full_label(self) -> &'static str {
        match self {
            CurriculumStage::N5Hiragana => "N5 · Hiragana",
            CurriculumStage::N5Katakana => "N5 · Katakana",
            CurriculumStage::N5Kanji => "N5 · Kanji",
            CurriculumStage::N4Kanji => "N4 · Kanji",
            CurriculumStage::N3Kanji => "N3 · Kanji",
            CurriculumStage::N2Kanji => "N2 · Kanji",
            CurriculumStage::N1Kanji => "N1 · Kanji",
        }
    }

    pub fn prerequisite(self) -> Option<CurriculumStage> {
        match self {
            CurriculumStage::N5Hiragana => None,
            CurriculumStage::N5Katakana => Some(CurriculumStage::N5Hiragana),
            CurriculumStage::N5Kanji => Some(CurriculumStage::N5Katakana),
            CurriculumStage::N4Kanji => Some(CurriculumStage::N5Kanji),
            CurriculumStage::N3Kanji => Some(CurriculumStage::N4Kanji),
            CurriculumStage::N2Kanji => Some(CurriculumStage::N3Kanji),
            CurriculumStage::N1Kanji => Some(CurriculumStage::N2Kanji),
        }
    }

    pub fn code(self) -> &'static str {
        match self {
            CurriculumStage::N5Hiragana => "N5_HIRAGANA",
            CurriculumStage::N5Katakana => "N5_KATAKANA",
            CurriculumStage::N5Kanji => "N5_KANJI",
            CurriculumStage::N4Kanji => "N4_KANJI",
            CurriculumStage::N3Kanji => "N3_KANJI",
            CurriculumStage::N2Kanji => "N2_KANJI",
            CurriculumStage::N1Kanji => "N1_KANJI",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s {
            "N5_HIRAGANA" => Some(CurriculumStage::N5Hiragana),
            "N5_KATAKANA" => Some(CurriculumStage::N5Katakana),
            "N5_KANJI" => Some(CurriculumStage::N5Kanji),
            "N4_KANJI" => Some(CurriculumStage::N4Kanji),
            "N3_KANJI" => Some(CurriculumStage::N3Kanji),
            "N2_KANJI" => Some(CurriculumStage::N2Kanji),
            "N1_KANJI" => Some(CurriculumStage::N1Kanji),
            _ => None,
        }
    }

    /// Index 0..=6 in strict curriculum order.
    pub fn order(self) -> usize {
        match self {
            CurriculumStage::N5Hiragana => 0,
            CurriculumStage::N5Katakana => 1,
            CurriculumStage::N5Kanji => 2,
            CurriculumStage::N4Kanji => 3,
            CurriculumStage::N3Kanji => 4,
            CurriculumStage::N2Kanji => 5,
            CurriculumStage::N1Kanji => 6,
        }
    }

    pub fn stages_up_to(target: JlptLevel) -> Vec<CurriculumStage> {
        CurriculumStage::ALL
            .into_iter()
            .filter(|s| s.level() <= target)
            .collect()
    }
}

/// Compact stable item identifier across all data packs and user progress DB.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct ItemId(pub u32);

impl ItemId {
    pub fn new(raw: u32) -> Self {
        Self(raw)
    }

    pub fn raw(self) -> u32 {
        self.0
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum ItemKind {
    Hiragana,
    Katakana,
    /// Reading/discrimination drill (dakuten, handakuten, yoon, sokuon, confusable pairs) in real words.
    KanaDrill,
    Kanji,
    /// Contextual JLPT core vocabulary compound (JMdict + JmdictFurigana).
    Vocab,
    /// Contextual JLPT grammar pattern & particle cloze drill.
    Grammar,
}

impl ItemKind {
    /// Only single-character Hiragana, Katakana, and Kanji items have a stroke-writing track.
    pub fn has_writing_track(self) -> bool {
        matches!(self, ItemKind::Hiragana | ItemKind::Katakana | ItemKind::Kanji)
    }

    /// Primary non-writing recall track for this item kind.
    pub fn primary_track(self) -> SkillTrack {
        match self {
            ItemKind::Grammar => SkillTrack::Grammar,
            _ => SkillTrack::ContextReading,
        }
    }
}

/// Independent memory tracks tracked per item in FSRS.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub enum SkillTrack {
    Writing,
    ContextReading,
    Grammar,
}

impl SkillTrack {
    pub fn code(self) -> &'static str {
        match self {
            SkillTrack::Writing => "writing",
            SkillTrack::ContextReading => "reading",
            SkillTrack::Grammar => "grammar",
        }
    }

    pub fn from_code(s: &str) -> Option<Self> {
        match s {
            "writing" => Some(SkillTrack::Writing),
            "reading" => Some(SkillTrack::ContextReading),
            "grammar" => Some(SkillTrack::Grammar),
            _ => None,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            SkillTrack::Writing => "Writing",
            SkillTrack::ContextReading => "Reading",
            SkillTrack::Grammar => "Grammar",
        }
    }
}

/// Quantized cubic Bezier segment in KanjiVG's 109x109 grid scaled by 100 (`0..=10900`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct QuantizedCubic {
    pub p0: [i16; 2],
    pub p1: [i16; 2],
    pub p2: [i16; 2],
    pub p3: [i16; 2],
}

impl QuantizedCubic {
    pub const GRID_MAX: f64 = 109.0;
    pub const SCALE: f64 = 100.0;

    pub fn from_svg_coords(p0: [f64; 2], p1: [f64; 2], p2: [f64; 2], p3: [f64; 2]) -> Self {
        let q = |v: f64| -> i16 {
            let scaled = (v * Self::SCALE).round();
            scaled.clamp(-2000.0, 12900.0) as i16
        };
        Self {
            p0: [q(p0[0]), q(p0[1])],
            p1: [q(p1[0]), q(p1[1])],
            p2: [q(p2[0]), q(p2[1])],
            p3: [q(p3[0]), q(p3[1])],
        }
    }

    /// Returns coordinates normalized to `[0.0, 1.0]^2`.
    pub fn to_norm(self) -> ([f32; 2], [f32; 2], [f32; 2], [f32; 2]) {
        let norm = |p: [i16; 2]| -> [f32; 2] {
            let denom = (Self::GRID_MAX * Self::SCALE) as f32;
            [p[0] as f32 / denom, p[1] as f32 / denom]
        };
        (norm(self.p0), norm(self.p1), norm(self.p2), norm(self.p3))
    }
}

/// Canonical KanjiVG stroke data stored compactly in level packs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StrokeData {
    pub segments: Vec<QuantizedCubic>,
    /// Optional KanjiVG stroke classification symbol (e.g. `㇐`, `㇑`, `㇒`). Kana often omit this.
    pub stroke_type: Option<String>,
    /// Quantized start point hint in the same `0..=10900` space.
    pub start_hint: [i16; 2],
}

impl StrokeData {
    pub fn start_hint_norm(&self) -> [f32; 2] {
        let denom = (QuantizedCubic::GRID_MAX * QuantizedCubic::SCALE) as f32;
        [
            self.start_hint[0] as f32 / denom,
            self.start_hint[1] as f32 / denom,
        ]
    }
}

/// Token inside a contextual Japanese sentence, enabling instant offline tap-to-gloss.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentenceToken {
    pub surface: String,
    pub reading: Option<String>,
    pub gloss: Option<String>,
    pub is_target: bool,
}

/// Real open-source contextual sentence (from `JMdict_e_examp` / verified vocabulary compound fallback).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ContextualSentence {
    pub id: u32,
    pub jp_text: String,
    pub en_text: String,
    pub target_reading: String,
    pub target_meaning: String,
    pub tokens: Vec<SentenceToken>,
    /// True if derived from a verified JMdict common compound (rare N1 fallback) instead of a full sentence.
    pub is_compound_fallback: bool,
}

/// Complete study item stored inside a per-level `LevelPack`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StudyItem {
    pub id: ItemId,
    pub literal: String,
    pub stage: CurriculumStage,
    pub kind: ItemKind,
    pub onyomi: Vec<String>,
    pub kunyomi: Vec<String>,
    pub meanings: Vec<String>,
    pub radical: Option<String>,
    pub radical_number: Option<u8>,
    pub components: Vec<String>,
    pub stroke_count: u8,
    pub frequency: Option<u16>,
    pub grade: Option<u8>,
    pub strokes: Vec<StrokeData>,
    pub sentences: Vec<ContextualSentence>,
    pub confusable_notes: Option<String>,
    pub formation: Option<String>,
    pub distractors: Vec<String>,
    pub order_index: u16,
}

impl StudyItem {
    pub fn primary_reading(&self) -> String {
        if let Some(k) = self.kunyomi.first() {
            return k.clone();
        }
        if let Some(o) = self.onyomi.first() {
            return o.clone();
        }
        String::new()
    }

    /// Returns all non-empty kun'yomi and on'yomi readings, deduplicated by normalized hiragana.
    pub fn all_valid_readings(&self) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen = Vec::new();
        for r in self.kunyomi.iter().chain(&self.onyomi) {
            let norm = crate::romaji::normalize_reading(r);
            if !norm.is_empty() && !seen.contains(&norm) {
                seen.push(norm);
                out.push(r.clone());
            }
        }
        out
    }

    pub fn primary_meaning(&self) -> &str {
        self.meanings.first().map(String::as_str).unwrap_or("")
    }

    pub fn has_writing_track(&self) -> bool {
        self.kind.has_writing_track() && !self.strokes.is_empty()
    }

    pub fn primary_track(&self) -> SkillTrack {
        self.kind.primary_track()
    }
}

/// Lightweight manifest entry loaded once at startup across all N5–N1 + Kana items.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ManifestEntry {
    pub id: ItemId,
    pub literal: String,
    pub stage: CurriculumStage,
    pub kind: ItemKind,
    pub primary_reading: String,
    pub primary_meaning: String,
    pub stroke_count: u8,
    pub order_index: u16,
    pub frequency: Option<u16>,
}

impl ManifestEntry {
    pub fn has_writing_track(&self) -> bool {
        self.kind.has_writing_track() && self.stroke_count > 0
    }

    pub fn primary_track(&self) -> SkillTrack {
        self.kind.primary_track()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CurriculumManifest {
    pub schema_version: u32,
    pub generated_at: String,
    pub entries: Vec<ManifestEntry>,
    pub total_sentences: u32,
}

impl CurriculumManifest {
    pub const CURRENT_SCHEMA: u32 = 3;

    pub fn entries_in_stage(&self, stage: CurriculumStage) -> Vec<&ManifestEntry> {
        let mut list: Vec<&ManifestEntry> =
            self.entries.iter().filter(|e| e.stage == stage).collect();
        list.sort_by_key(|e| e.order_index);
        list
    }

    pub fn entries_in_level(&self, level: JlptLevel) -> Vec<&ManifestEntry> {
        self.entries
            .iter()
            .filter(|e| e.stage.level() == level)
            .collect()
    }

    pub fn entry_by_id(&self, id: ItemId) -> Option<&ManifestEntry> {
        self.entries.iter().find(|e| e.id == id)
    }

    pub fn count_in_stage(&self, stage: CurriculumStage) -> usize {
        self.entries.iter().filter(|e| e.stage == stage).count()
    }

    pub fn count_in_level(&self, level: JlptLevel) -> usize {
        self.entries
            .iter()
            .filter(|e| e.stage.level() == level)
            .count()
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LevelPack {
    pub schema_version: u32,
    pub level: JlptLevel,
    pub items: Vec<StudyItem>,
}

impl LevelPack {
    pub fn find(&self, id: ItemId) -> Option<&StudyItem> {
        self.items.iter().find(|it| it.id == id)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum ThemeMode {
    WashiLight,
    #[default]
    SumiDark,
}

impl ThemeMode {
    pub fn attr(self) -> &'static str {
        match self {
            ThemeMode::WashiLight => "light",
            ThemeMode::SumiDark => "dark",
        }
    }

    pub fn toggle(self) -> Self {
        match self {
            ThemeMode::WashiLight => ThemeMode::SumiDark,
            ThemeMode::SumiDark => ThemeMode::WashiLight,
        }
    }
}
