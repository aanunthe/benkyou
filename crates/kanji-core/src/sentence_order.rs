//! Pure-Rust offline JLPT Star-Order Sentence Assembly (`語順整序`) engine.
//! Builds deterministic 3- or 4-fragment ordering puzzles directly from existing
//! tokenized sentences and grammar examples with zero extra data packs or OS entropy.

use crate::model::ContextualSentence;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SentenceOrderPuzzle {
    /// Scrambled phrase fragments shown as selectable chips (3 or 4 items).
    pub scrambled_chunks: Vec<String>,
    /// Canonical ordered Japanese sentence body (without trailing sentence punctuation).
    pub expected_body: String,
    /// Fixed trailing punctuation (`。`, `！`, `？`, etc.) kept outside the chips.
    pub trailing_punct: String,
    /// Highlighted JLPT star slot index (`★`, 2 for 4-chunk puzzles, 1 for 3-chunk puzzles).
    pub star_index: usize,
    /// English translation cue shown above the assembly tray.
    pub en_text: String,
}

impl SentenceOrderPuzzle {
    pub fn assemble(&self, picked_indices: &[usize]) -> String {
        let mut out = String::with_capacity(self.expected_body.len());
        for &idx in picked_indices {
            if let Some(chunk) = self.scrambled_chunks.get(idx) {
                out.push_str(chunk);
            }
        }
        out
    }

    /// Validates that all chips are used exactly once and concatenate to `expected_body`.
    /// Text-based matching ensures duplicate particle fragments never trigger false negatives.
    pub fn matches_order(&self, picked_indices: &[usize]) -> bool {
        let n = self.scrambled_chunks.len();
        if picked_indices.len() != n {
            return false;
        }
        for (i, &idx) in picked_indices.iter().enumerate() {
            if idx >= n || picked_indices[..i].contains(&idx) {
                return false;
            }
        }
        self.assemble(picked_indices) == self.expected_body
    }

    pub fn full_expected_sentence(&self) -> String {
        format!("{}{}", self.expected_body, self.trailing_punct)
    }
}

fn splitmix64(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9E37_79B9_7F4A_7C15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
    z ^ (z >> 31)
}

fn is_trailing_punct(c: char) -> bool {
    matches!(c, '。' | '！' | '？' | '!' | '?')
}

fn is_stick_particle(s: &str) -> bool {
    matches!(
        s,
        "は" | "が" | "を" | "に" | "へ" | "で" | "と" | "も" | "の" | "や" | "か" | "ね" | "よ" | "な" | "、"
    )
}

fn split_trailing_punct(text: &str) -> (&str, String) {
    let trimmed = text.trim();
    let mut body = trimmed;
    let mut punct = Vec::new();
    while let Some(c) = body.chars().next_back() {
        if is_trailing_punct(c) {
            punct.push(c);
            body = &body[..body.len() - c.len_utf8()];
        } else {
            break;
        }
    }
    punct.reverse();
    (body, punct.into_iter().collect())
}

fn find_split_byte(chunk: &str) -> Option<usize> {
    let chars: Vec<(usize, char)> = chunk.char_indices().collect();
    let len = chars.len();
    if len < 5 {
        return None;
    }
    let mid = len / 2;

    // 1. Prefer splitting right after an interior comma.
    let mut best_comma: Option<(usize, usize)> = None;
    for i in 1..(len - 2) {
        if chars[i].1 == '、' {
            let split_char = i + 1;
            if split_char >= 2 && len - split_char >= 2 {
                let dist = split_char.abs_diff(mid);
                if best_comma.is_none_or(|(bd, _)| dist < bd) {
                    best_comma = Some((dist, chars[split_char].0));
                }
            }
        }
    }
    if let Some((_, byte_pos)) = best_comma {
        return Some(byte_pos);
    }

    // 2. Next prefer splitting right after common 2-char particles (`から`/`まで`) or 1-char particles.
    let mut best_part: Option<(usize, usize)> = None;
    for i in 1..(len - 2) {
        let mut split_char = None;
        if i + 1 < len {
            let pair: String = [chars[i].1, chars[i + 1].1].into_iter().collect();
            if matches!(pair.as_str(), "から" | "まで") {
                split_char = Some(i + 2);
            }
        }
        if split_char.is_none()
            && matches!(
                chars[i].1,
                'は' | 'が' | 'を' | 'に' | 'で' | 'と' | 'へ' | 'の'
            )
        {
            split_char = Some(i + 1);
        }
        if let Some(sc) = split_char {
            if sc >= 2 && len - sc >= 2 {
                let dist = sc.abs_diff(mid);
                if best_part.is_none_or(|(bd, _)| dist < bd) {
                    best_part = Some((dist, chars[sc].0));
                }
            }
        }
    }
    if let Some((_, byte_pos)) = best_part {
        return Some(byte_pos);
    }

    // 3. Fallback for long particle-less phrases: balanced char-boundary midpoint split.
    if len >= 8 {
        return Some(chars[mid].0);
    }
    None
}

/// Builds a deterministic JLPT star-order sentence assembly puzzle from a full sentence.
/// Returns `None` for compound fallbacks, missing English glosses, or sentences too short to split.
pub fn build_sentence_order_puzzle(
    sentence: &ContextualSentence,
    seed: u64,
) -> Option<SentenceOrderPuzzle> {
    if sentence.is_compound_fallback || sentence.en_text.trim().is_empty() {
        return None;
    }
    let (body, trailing_punct) = split_trailing_punct(&sentence.jp_text);
    if body.chars().count() < 8 {
        return None;
    }

    let raw_tok_concat: String = sentence.tokens.iter().map(|t| t.surface.as_str()).collect();
    let mut chunks: Vec<String> = Vec::new();
    if raw_tok_concat.trim() == sentence.jp_text.trim() && !sentence.tokens.is_empty() {
        for tok in &sentence.tokens {
            let surf = tok.surface.as_str();
            if surf.is_empty() {
                continue;
            }
            if is_stick_particle(surf) {
                if let Some(last) = chunks.last_mut() {
                    last.push_str(surf);
                } else {
                    chunks.push(surf.to_string());
                }
            } else {
                chunks.push(surf.to_string());
            }
        }
        // Strip trailing punctuation from the final chunk list so `chunks.concat() == body`.
        let mut to_strip = trailing_punct.len();
        while to_strip > 0 {
            let Some(last) = chunks.last_mut() else {
                break;
            };
            if last.len() <= to_strip {
                to_strip -= last.len();
                chunks.pop();
            } else {
                last.truncate(last.len() - to_strip);
                to_strip = 0;
            }
        }
        chunks.retain(|c| !c.is_empty());
    } else {
        chunks.push(body.to_string());
    }

    // Split longest chunk until we reach 4 natural fragments (or no splittable chunk remains).
    while chunks.len() < 4 {
        let mut target_idx: Option<(usize, usize, usize)> = None; // (char_len, idx, split_byte)
        for (idx, chunk) in chunks.iter().enumerate() {
            let clen = chunk.chars().count();
            if clen >= 5 {
                if let Some(bp) = find_split_byte(chunk) {
                    if target_idx.is_none_or(|(bl, _, _)| clen > bl) {
                        target_idx = Some((clen, idx, bp));
                    }
                }
            }
        }
        let Some((_, idx, bp)) = target_idx else {
            break;
        };
        let chunk = chunks.remove(idx);
        let (left, right) = chunk.split_at(bp);
        chunks.insert(idx, right.to_string());
        chunks.insert(idx, left.to_string());
    }

    // Merge shortest adjacent pair down to 4 balanced fragments.
    while chunks.len() > 4 {
        let mut best_pair = (usize::MAX, 0usize);
        for i in 0..(chunks.len() - 1) {
            let combined = chunks[i].chars().count() + chunks[i + 1].chars().count();
            if combined < best_pair.0 {
                best_pair = (combined, i);
            }
        }
        let i = best_pair.1;
        let next = chunks.remove(i + 1);
        chunks[i].push_str(&next);
    }

    if chunks.len() < 3 || chunks.concat() != body {
        return None;
    }

    // Require at least 2 distinct chunk strings so scrambling changes the sequence.
    let first = &chunks[0];
    if chunks.iter().all(|c| c == first) {
        return None;
    }

    let mut scrambled = chunks;
    let mut rng = seed ^ (sentence.id as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
    for i in (1..scrambled.len()).rev() {
        let j = (splitmix64(&mut rng) as usize) % (i + 1);
        scrambled.swap(i, j);
    }

    // Guarantee the presented chip order is never already solved.
    if scrambled.concat() == body {
        let n = scrambled.len();
        for rot in 1..n {
            scrambled.rotate_left(1);
            if scrambled.concat() != body {
                break;
            }
            if rot + 1 == n {
                for j in 1..n {
                    if scrambled[0] != scrambled[j] {
                        scrambled.swap(0, j);
                        break;
                    }
                }
            }
        }
    }
    if scrambled.concat() == body {
        return None;
    }

    let star_index = if scrambled.len() >= 4 { 2 } else { 1 };
    Some(SentenceOrderPuzzle {
        scrambled_chunks: scrambled,
        expected_body: body.to_string(),
        trailing_punct,
        star_index,
        en_text: sentence.en_text.clone(),
    })
}
