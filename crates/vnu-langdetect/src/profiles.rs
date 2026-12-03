//! `DetectorFactory.wordLangProbMap`, decoded once from the tables `build.rs` wrote.

use crate::key::ngram_key;
use crate::tables::N_WORDS;
use std::sync::OnceLock;

static KEYS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/keys.bin"));
static OFFSETS: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/offsets.bin"));
static ENTRIES: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/entries.bin"));

pub(crate) struct Profiles {
    keys: Vec<u64>,
    offsets: Vec<u32>,
    langs: Vec<u8>,
    probs: Vec<f64>,
}

pub(crate) fn profiles() -> &'static Profiles {
    static PROFILES: OnceLock<Profiles> = OnceLock::new();
    PROFILES.get_or_init(Profiles::decode)
}

impl Profiles {
    fn decode() -> Self {
        let keys: Vec<u64> = KEYS
            .chunks_exact(8)
            .map(|chunk| {
                let mut bytes = [0u8; 8];
                bytes.copy_from_slice(chunk);
                u64::from_le_bytes(bytes)
            })
            .collect();
        let offsets: Vec<u32> = OFFSETS
            .chunks_exact(4)
            .map(|chunk| u32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]))
            .collect();
        let mut langs = Vec::with_capacity(ENTRIES.len() / 5);
        let mut probs = Vec::with_capacity(ENTRIES.len() / 5);
        for (key_index, &key) in keys.iter().enumerate() {
            let len = (key >> 48) as usize;
            let start = offsets[key_index] as usize;
            let end = offsets[key_index + 1] as usize;
            for entry in ENTRIES[start * 5..end * 5].chunks_exact(5) {
                let lang = entry[0];
                let freq = u32::from_le_bytes([entry[1], entry[2], entry[3], entry[4]]);
                langs.push(lang);
                // DetectorFactory.addProfile: freq / n_words[length - 1].
                probs.push(f64::from(freq) / f64::from(N_WORDS[usize::from(lang)][len - 1]));
            }
        }
        Profiles {
            keys,
            offsets,
            langs,
            probs,
        }
    }

    /// The index of a known word, like `wordLangProbMap.containsKey`.
    pub(crate) fn find(&self, word: &[u16]) -> Option<usize> {
        self.keys.binary_search(&ngram_key(word)?).ok()
    }

    /// The languages with a probability for the word at `index`, and those probabilities.
    pub(crate) fn entries(&self, index: usize) -> (&[u8], &[f64]) {
        let start = self.offsets[index] as usize;
        let end = self.offsets[index + 1] as usize;
        (&self.langs[start..end], &self.probs[start..end])
    }
}
