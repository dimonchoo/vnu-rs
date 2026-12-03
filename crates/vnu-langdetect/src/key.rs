//! The packed form of an n-gram, shared by `build.rs` and the profile lookup.

/// Packs a word of 1 to 3 UTF-16 units: the length, then each unit in 16 bits.
pub(crate) fn ngram_key(word: &[u16]) -> Option<u64> {
    if word.is_empty() || word.len() > 3 {
        return None;
    }
    let mut key = (word.len() as u64) << 48;
    for (i, unit) in word.iter().enumerate() {
        key |= u64::from(*unit) << (32 - 16 * i);
    }
    Some(key)
}
