//! Turns the language profiles and `messages.properties` into compact tables in `OUT_DIR`.
//!
//! - `keys.bin`: sorted n-gram keys, `u64` little-endian, see `ngram_key`.
//! - `offsets.bin`: `u32` start of each key's entries, plus a final end offset.
//! - `entries.bin`: per entry one language index byte and the `u32` frequency.
//! - `cjk.bin`: `u16` representative for each char of U+4E00..=U+9FFF (0 = none).
//! - `tables.rs`: language tags, `n_words` and the NGram strings.

use std::collections::BTreeMap;
use std::error::Error;
use std::fmt::Write as _;
use std::fs;
use std::path::{Path, PathBuf};

#[path = "src/key.rs"]
mod key;
use key::ngram_key;

const CJK_FIRST: u32 = 0x4E00;
const CJK_LAST: u32 = 0x9FFF;

type BuildResult<T> = Result<T, Box<dyn Error>>;

fn main() -> BuildResult<()> {
    let data = PathBuf::from(std::env::var("CARGO_MANIFEST_DIR")?).join("data");
    let out = PathBuf::from(std::env::var("OUT_DIR")?);
    println!("cargo:rerun-if-changed=data");

    let tags = read_language_tags(&data.join("language-profiles-list.txt"))?;
    let (n_words, by_key) = read_profiles(&data.join("language-profiles"), &tags)?;
    write_profile_blobs(&out, &by_key)?;

    let props = read_properties(&data.join("messages.properties"))?;
    write_cjk_map(&out, &props)?;
    write_tables(&out, &tags, &n_words, &props)
}

/// Java `LanguageDetectingChecker`: the tag is the text before the first tab.
fn read_language_tags(path: &Path) -> BuildResult<Vec<String>> {
    let list = fs::read_to_string(path)?;
    let tags: Vec<String> = list
        .lines()
        .map(|line| line.split('\t').next().unwrap_or(line).to_string())
        .collect();
    if tags.len() > usize::from(u8::MAX) {
        return Err("more than 255 language profiles".into());
    }
    Ok(tags)
}

type KeyEntries = BTreeMap<u64, Vec<(u8, u32)>>;

/// Java `DetectorFactory.addProfile`: every key of every profile is a known word,
/// and words of 1 to 3 UTF-16 units get a probability for the profile's language.
fn read_profiles(dir: &Path, tags: &[String]) -> BuildResult<(Vec<[u32; 3]>, KeyEntries)> {
    let mut n_words = Vec::with_capacity(tags.len());
    let mut by_key = KeyEntries::new();
    for (index, tag) in tags.iter().enumerate() {
        let text = fs::read_to_string(dir.join(tag))?;
        // Java reads only the first line of each profile.
        let json: serde_json::Value = serde_json::from_str(text.lines().next().unwrap_or(""))?;
        if json["name"].as_str() != Some(tag.as_str()) {
            return Err(format!("profile {tag} has another name").into());
        }
        let words = json["n_words"]
            .as_array()
            .ok_or("n_words is not an array")?;
        if words.len() != 3 {
            return Err(format!("profile {tag} needs three n_words").into());
        }
        let mut counts = [0u32; 3];
        for (count, value) in counts.iter_mut().zip(words) {
            *count = json_u32(value)?;
        }
        n_words.push(counts);
        let freq = json["freq"].as_object().ok_or("freq is not an object")?;
        let lang = u8::try_from(index)?;
        for (word, value) in freq {
            let units: Vec<u16> = word.encode_utf16().collect();
            let Some(key) = ngram_key(&units) else {
                continue;
            };
            by_key
                .entry(key)
                .or_default()
                .push((lang, json_u32(value)?));
        }
    }
    Ok((n_words, by_key))
}

fn json_u32(value: &serde_json::Value) -> BuildResult<u32> {
    let number = value.as_u64().ok_or("expected a non-negative integer")?;
    Ok(u32::try_from(number)?)
}

fn write_profile_blobs(out: &Path, by_key: &KeyEntries) -> BuildResult<()> {
    let mut keys = Vec::with_capacity(by_key.len() * 8);
    let mut offsets = Vec::with_capacity((by_key.len() + 1) * 4);
    let mut entries = Vec::new();
    let mut count = 0u32;
    for (key, langs) in by_key {
        keys.extend_from_slice(&key.to_le_bytes());
        offsets.extend_from_slice(&count.to_le_bytes());
        for (lang, freq) in langs {
            entries.push(*lang);
            entries.extend_from_slice(&freq.to_le_bytes());
        }
        count += u32::try_from(langs.len())?;
    }
    offsets.extend_from_slice(&count.to_le_bytes());
    fs::write(out.join("keys.bin"), keys)?;
    fs::write(out.join("offsets.bin"), offsets)?;
    fs::write(out.join("entries.bin"), entries)?;
    Ok(())
}

/// Java `Properties.load` for the simple `key=value` lines of `messages.properties`.
fn read_properties(path: &Path) -> BuildResult<Vec<(String, Vec<u16>)>> {
    let text = fs::read_to_string(path)?;
    let mut props = Vec::new();
    for line in text.lines() {
        let line = line.trim_start();
        if line.is_empty() || line.starts_with('#') || line.starts_with('!') {
            continue;
        }
        let (key, value) = line.split_once('=').ok_or("property without =")?;
        props.push((key.to_string(), unescape(value)?));
    }
    Ok(props)
}

fn unescape(value: &str) -> BuildResult<Vec<u16>> {
    let mut units = Vec::new();
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            let mut buf = [0u16; 2];
            units.extend_from_slice(c.encode_utf16(&mut buf));
            continue;
        }
        match chars.next() {
            Some('u') => {
                let hex: String = chars.by_ref().take(4).collect();
                units.push(u16::from_str_radix(&hex, 16)?);
            }
            _ => return Err("unsupported escape in messages.properties".into()),
        }
    }
    Ok(units)
}

fn property<'a>(props: &'a [(String, Vec<u16>)], key: &str) -> BuildResult<&'a [u16]> {
    props
        .iter()
        .find(|(k, _)| k == key)
        .map(|(_, v)| v.as_slice())
        .ok_or_else(|| format!("missing property {key}").into())
}

/// Java `NGram` static init: each char of a `KANJI_*` class maps to the class's first
/// char, later classes overriding earlier ones.
fn write_cjk_map(out: &Path, props: &[(String, Vec<u16>)]) -> BuildResult<()> {
    let size = (CJK_LAST - CJK_FIRST + 1) as usize;
    let mut map = vec![0u16; size];
    for (_, class) in props.iter().filter(|(k, _)| k.starts_with("NGram.KANJI_")) {
        let Some(&representative) = class.first() else {
            continue;
        };
        for &unit in class {
            let code = u32::from(unit);
            if (CJK_FIRST..=CJK_LAST).contains(&code) {
                map[(code - CJK_FIRST) as usize] = representative;
            }
        }
    }
    let bytes: Vec<u8> = map.iter().flat_map(|unit| unit.to_le_bytes()).collect();
    fs::write(out.join("cjk.bin"), bytes)?;
    Ok(())
}

fn write_tables(
    out: &Path,
    tags: &[String],
    n_words: &[[u32; 3]],
    props: &[(String, Vec<u16>)],
) -> BuildResult<()> {
    let mut rs = String::new();
    writeln!(
        rs,
        "pub(crate) const LANGS: [&str; {}] = {:?};",
        tags.len(),
        tags
    )?;
    writeln!(
        rs,
        "pub(crate) const N_WORDS: [[u32; 3]; {}] = {:?};",
        n_words.len(),
        n_words
    )?;
    for (name, key) in [
        ("LATIN1_EXCLUDED", "NGram.LATIN1_EXCLUDE"),
        ("TO_NORMALIZE_VI_CHARS", "TO_NORMALIZE_VI_CHARS"),
        ("DMARK_CLASS", "DMARK_CLASS"),
    ] {
        writeln!(
            rs,
            "pub(crate) const {name}: &[u16] = &{:?};",
            property(props, key)?
        )?;
    }
    writeln!(rs, "pub(crate) const NORMALIZED_VI_CHARS: [&[u16]; 5] = [")?;
    for mark in ["0300", "0301", "0303", "0309", "0323"] {
        let key = format!("NORMALIZED_VI_CHARS_{mark}");
        writeln!(rs, "    &{:?},", property(props, &key)?)?;
    }
    writeln!(rs, "];")?;
    fs::write(out.join("tables.rs"), rs)?;
    Ok(())
}
