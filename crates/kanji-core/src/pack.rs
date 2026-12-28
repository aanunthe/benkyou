use crate::model::{CurriculumManifest, ItemId, JlptLevel, LevelPack, StudyItem};
use flate2::read::GzDecoder;
use flate2::write::GzEncoder;
use flate2::Compression;
use std::borrow::Cow;
use std::collections::HashMap;
use std::io::{Read, Write};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum PackError {
    #[error("serialization error: {0}")]
    Encode(#[from] postcard::Error),
    #[error("compression I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("incompatible pack schema version: expected {expected}, found {found}")]
    SchemaMismatch { expected: u32, found: u32 },
}

pub fn encode_manifest(manifest: &CurriculumManifest) -> Result<Vec<u8>, PackError> {
    let raw = postcard::to_allocvec(manifest)?;
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&raw)?;
    Ok(encoder.finish()?)
}

fn maybe_gunzip(bytes: &[u8]) -> Result<Cow<'_, [u8]>, PackError> {
    if bytes.len() >= 2 && bytes[0] == 0x1f && bytes[1] == 0x8b {
        let mut decoder = GzDecoder::new(bytes);
        let mut raw = Vec::new();
        decoder.read_to_end(&mut raw)?;
        Ok(Cow::Owned(raw))
    } else {
        Ok(Cow::Borrowed(bytes))
    }
}

pub fn decode_manifest(bytes: &[u8]) -> Result<CurriculumManifest, PackError> {
    let raw = maybe_gunzip(bytes)?;
    let manifest: CurriculumManifest = postcard::from_bytes(&raw)?;
    if manifest.schema_version != CurriculumManifest::CURRENT_SCHEMA {
        return Err(PackError::SchemaMismatch {
            expected: CurriculumManifest::CURRENT_SCHEMA,
            found: manifest.schema_version,
        });
    }
    Ok(manifest)
}

pub fn encode_pack(pack: &LevelPack) -> Result<Vec<u8>, PackError> {
    let raw = postcard::to_allocvec(pack)?;
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder.write_all(&raw)?;
    Ok(encoder.finish()?)
}

pub fn decode_pack(bytes: &[u8]) -> Result<LevelPack, PackError> {
    let raw = maybe_gunzip(bytes)?;
    let pack: LevelPack = postcard::from_bytes(&raw)?;
    if pack.schema_version != CurriculumManifest::CURRENT_SCHEMA {
        return Err(PackError::SchemaMismatch {
            expected: CurriculumManifest::CURRENT_SCHEMA,
            found: pack.schema_version,
        });
    }
    Ok(pack)
}

/// Holds the lightweight manifest and lazily cached per-level packs.
#[derive(Debug, Default)]
pub struct CurriculumCache {
    manifest: Option<CurriculumManifest>,
    packs: HashMap<JlptLevel, LevelPack>,
}

impl CurriculumCache {
    pub fn new(manifest: CurriculumManifest) -> Self {
        Self {
            manifest: Some(manifest),
            packs: HashMap::new(),
        }
    }

    pub fn set_manifest(&mut self, manifest: CurriculumManifest) {
        self.manifest = Some(manifest);
    }

    pub fn manifest(&self) -> Option<&CurriculumManifest> {
        self.manifest.as_ref()
    }

    pub fn has_pack(&self, level: JlptLevel) -> bool {
        self.packs.contains_key(&level)
    }

    pub fn insert_pack(&mut self, pack: LevelPack) {
        self.packs.insert(pack.level, pack);
    }

    pub fn pack(&self, level: JlptLevel) -> Option<&LevelPack> {
        self.packs.get(&level)
    }

    pub fn item(&self, id: ItemId) -> Option<&StudyItem> {
        let level = self
            .manifest
            .as_ref()
            .and_then(|m| m.entry_by_id(id))
            .map(|e| e.stage.level());
        if let Some(lvl) = level {
            if let Some(pack) = self.packs.get(&lvl) {
                return pack.find(id);
            }
        }
        self.packs.values().find_map(|p| p.find(id))
    }

    pub fn loaded_levels(&self) -> Vec<JlptLevel> {
        let mut levels: Vec<JlptLevel> = self.packs.keys().copied().collect();
        levels.sort();
        levels
    }
}
