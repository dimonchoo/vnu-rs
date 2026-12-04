//! `DetectorFactory.wordLangProbMap`, read in place from the tables `build.rs` wrote.
//!
//! Nothing is decoded up front: the checker runs once per document, and decoding
//! all 283k entries cost more than detecting the document's language.

use crate::key::ngram_key;
use crate::tables::N_WORDS;
use std::cmp::Ordering;

pub(crate) struct Profiles {
    /// Sorted `u64` keys, little-endian.
    keys: &'static [u8],
    /// `u32` start of each key's entries, then the end of the last.
    offsets: &'static [u8],
    /// Per entry a language index byte and the `u32` frequency.
    entries: &'static [u8],
}

static PROFILES: Profiles = Profiles {
    keys: include_bytes!(concat!(env!("OUT_DIR"), "/keys.bin")),
    offsets: include_bytes!(concat!(env!("OUT_DIR"), "/offsets.bin")),
    entries: include_bytes!(concat!(env!("OUT_DIR"), "/entries.bin")),
};

pub(crate) fn profiles() -> &'static Profiles {
    &PROFILES
}

impl Profiles {
    fn key(&self, index: usize) -> u64 {
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&self.keys[index * 8..index * 8 + 8]);
        u64::from_le_bytes(bytes)
    }

    fn offset(&self, index: usize) -> usize {
        let at = index * 4;
        let o = &self.offsets[at..at + 4];
        u32::from_le_bytes([o[0], o[1], o[2], o[3]]) as usize
    }

    /// The index of a known word, like `wordLangProbMap.containsKey`.
    pub(crate) fn find(&self, word: &[u16]) -> Option<usize> {
        let key = ngram_key(word)?;
        let (mut low, mut high) = (0, self.keys.len() / 8);
        while low < high {
            let mid = low + (high - low) / 2;
            match self.key(mid).cmp(&key) {
                Ordering::Less => low = mid + 1,
                Ordering::Greater => high = mid,
                Ordering::Equal => return Some(mid),
            }
        }
        None
    }

    /// The languages with a probability for the word at `index`, with those
    /// probabilities.
    pub(crate) fn entries(&self, index: usize) -> impl Iterator<Item = (u8, f64)> {
        let len = (self.key(index) >> 48) as usize;
        let start = self.offset(index);
        let end = self.offset(index + 1);
        self.entries[start * 5..end * 5]
            .chunks_exact(5)
            .map(move |entry| {
                let lang = entry[0];
                let freq = u32::from_le_bytes([entry[1], entry[2], entry[3], entry[4]]);
                // DetectorFactory.addProfile: freq / n_words[length - 1].
                let prob = f64::from(freq) / f64::from(N_WORDS[usize::from(lang)][len - 1]);
                (lang, prob)
            })
    }
}
