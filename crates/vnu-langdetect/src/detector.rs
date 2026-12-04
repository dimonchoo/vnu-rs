//! `com.cybozu.labs.langdetect.Detector`, with the defaults the Nu Html Checker uses.

use crate::java_random::JavaRandom;
use crate::ngram::{normalize_vi, NGram, N_GRAM};
use crate::profiles::{profiles, Profiles};
use crate::tables::LANGS;
use crate::{Language, NoFeatures};
use regex::Regex;
use std::borrow::Cow;
use std::sync::OnceLock;

const ALPHA: f64 = 0.5;
const ALPHA_WIDTH: f64 = 0.05;
const ITERATION_LIMIT: usize = 1000;
const PROB_THRESHOLD: f64 = 0.1;
const CONV_THRESHOLD: f64 = 0.99999;
const BASE_FREQ: f64 = 10000.0;
const N_TRIAL: usize = 7;
const MAX_TEXT_LENGTH: usize = 10000;
const SPACE: u16 = b' ' as u16;

/// Compiled on first use: most texts have neither a URL nor a mail address,
/// and a compile costs more than detecting a short text.
fn url() -> &'static Regex {
    static URL: OnceLock<Regex> = OnceLock::new();
    URL.get_or_init(|| compile(r"https?://[-_.?&~;+=/#0-9A-Za-z]{1,2076}"))
}

fn mail() -> &'static Regex {
    static MAIL: OnceLock<Regex> = OnceLock::new();
    MAIL.get_or_init(|| compile(r"[-_.0-9A-Za-z]{1,64}@[-_0-9A-Za-z]{1,255}[-_.0-9A-Za-z]{1,255}"))
}

/// The patterns are constants; a failure here is a bug in this file.
#[allow(clippy::panic)]
fn compile(pattern: &str) -> Regex {
    match Regex::new(pattern) {
        Ok(regex) => regex,
        Err(err) => panic!("invalid langdetect pattern {pattern}: {err}"),
    }
}

#[derive(Default)]
pub struct Detector {
    text: Vec<u16>,
}

impl Detector {
    pub fn new() -> Self {
        Self::default()
    }

    /// `Detector.append(String)`: URLs and mail addresses become spaces, Vietnamese
    /// marks are composed, and at most 10000 UTF-16 units are kept without repeated
    /// spaces.
    pub fn append(&mut self, text: &str) {
        // A match needs "http" or "@": without it the regex is not compiled.
        let text = if text.contains("http") {
            url().replace_all(text, " ")
        } else {
            Cow::Borrowed(text)
        };
        let text = if text.contains('@') {
            mail().replace_all(&text, " ")
        } else {
            Cow::Borrowed(&*text)
        };
        let units: Vec<u16> = text.encode_utf16().collect();
        let mut pre = 0u16;
        for &c in normalize_vi(&units).iter().take(MAX_TEXT_LENGTH) {
            if c != SPACE || pre != SPACE {
                self.text.push(c);
            }
            pre = c;
        }
    }

    /// `Detector.getProbabilities()` with `DetectorFactory.setSeed(seed)`: the
    /// languages above 0.1, most probable first.
    pub fn probabilities(&self, seed: i64) -> Result<Vec<Language>, NoFeatures> {
        let profiles = profiles();
        let ngrams = extract_ngrams(profiles, &cleaning_text(&self.text));
        if ngrams.is_empty() {
            return Err(NoFeatures);
        }
        Ok(sort_probability(&detect_block(profiles, &ngrams, seed)))
    }
}

/// `Detector.cleaningText`: drops Latin letters from text that is mostly non-Latin.
fn cleaning_text(text: &[u16]) -> Vec<u16> {
    let is_latin = |c: u16| (u16::from(b'A')..=u16::from(b'z')).contains(&c);
    let mut latin = 0usize;
    let mut non_latin = 0usize;
    for &c in text {
        if is_latin(c) {
            latin += 1;
        } else if c >= 0x0300 && !(0x1E00..=0x1EFF).contains(&c) {
            non_latin += 1;
        }
    }
    if latin * 2 < non_latin {
        text.iter().copied().filter(|&c| !is_latin(c)).collect()
    } else {
        text.to_vec()
    }
}

/// `Detector.extractNGrams`, as indexes of known words.
fn extract_ngrams(profiles: &Profiles, text: &[u16]) -> Vec<usize> {
    let mut list = Vec::new();
    let mut ngram = NGram::new();
    for &c in text {
        ngram.add_char(c);
        for n in 1..=N_GRAM {
            if let Some(index) = ngram.get(n).and_then(|word| profiles.find(word)) {
                list.push(index);
            }
        }
    }
    list
}

/// `Detector.detectBlock`.
fn detect_block(profiles: &Profiles, ngrams: &[usize], seed: i64) -> Vec<f64> {
    let mut langprob = vec![0.0; LANGS.len()];
    let mut rand = JavaRandom::new(seed);
    let size = i32::try_from(ngrams.len()).unwrap_or(i32::MAX);
    for _ in 0..N_TRIAL {
        let mut prob = vec![1.0 / LANGS.len() as f64; LANGS.len()];
        let alpha = ALPHA + rand.next_gaussian() * ALPHA_WIDTH;
        for i in 0.. {
            let r = rand.next_int(size) as usize;
            update_lang_prob(profiles, &mut prob, ngrams[r], alpha);
            if i % 5 == 0 && (normalize_prob(&mut prob) > CONV_THRESHOLD || i >= ITERATION_LIMIT) {
                break;
            }
        }
        for (total, p) in langprob.iter_mut().zip(&prob) {
            *total += p / N_TRIAL as f64;
        }
    }
    langprob
}

/// `Detector.updateLangProb`: languages without the word multiply by `alpha / 10000`.
fn update_lang_prob(profiles: &Profiles, prob: &mut [f64], word: usize, alpha: f64) {
    let weight = alpha / BASE_FREQ;
    let mut factors = vec![weight; prob.len()];
    let (langs, probs) = profiles.entries(word);
    for (&lang, &p) in langs.iter().zip(probs) {
        factors[usize::from(lang)] = weight + p;
    }
    for (p, factor) in prob.iter_mut().zip(factors) {
        *p *= factor;
    }
}

/// `Detector.normalizeProb`: scales to a sum of 1 and returns the largest.
fn normalize_prob(prob: &mut [f64]) -> f64 {
    let mut sum = 0.0;
    for p in prob.iter() {
        sum += p;
    }
    let mut max = 0.0;
    for p in prob.iter_mut() {
        *p /= sum;
        if max < *p {
            max = *p;
        }
    }
    max
}

/// `Detector.sortProbability`: each language goes before the first one less probable.
fn sort_probability(prob: &[f64]) -> Vec<Language> {
    let mut list: Vec<Language> = Vec::new();
    for (&p, &tag) in prob.iter().zip(LANGS.iter()) {
        if p > PROB_THRESHOLD {
            let at = list.iter().position(|l| l.prob < p).unwrap_or(list.len());
            list.insert(at, Language { tag, prob: p });
        }
    }
    list
}
