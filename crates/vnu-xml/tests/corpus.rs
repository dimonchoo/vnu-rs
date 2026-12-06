//! Compares the parser with the Java validator's XML parser on the well-formedness
//! corpus (`scripts/xml_diff/xml_wf/corpus`). `tests/data/java_wf.json` holds the
//! parser-level messages Java gave for each file: `[severity, line, column, message]`.
//! Set `VNU_XML_DIFF=1` to print every file that differs. Java's message emitter drops
//! some characters from messages (`MessageEmitterAdapter.scrub`); the parser keeps
//! them, so they are dropped here before comparing.

use std::collections::BTreeMap;
use std::path::Path;

use vnu_xml::events::{Diagnostic, XmlHandler};

/// Files where Java and this parser agree on well-formedness: all of them.
const MIN_VERDICTS: usize = 497;
/// Files whose fatal error matches Java's in text and position: all 275.
const MIN_FATALS: usize = 275;
/// Files whose parser messages all match Java's: all of them.
const MIN_EXACT: usize = 497;

type Row = (String, Option<u32>, Option<u32>, String);

#[derive(Default)]
struct Collect(Vec<Row>);

impl XmlHandler for Collect {
    fn diagnostic(&mut self, diagnostic: Diagnostic) {
        let severity = diagnostic.severity.as_str();
        let (line, column) = diagnostic
            .position
            .map_or((None, None), |p| (Some(p.line), Some(p.column)));
        let message = diagnostic
            .message
            .chars()
            .filter(|&c| !is_scrubbed(c))
            .collect();
        self.0.push((severity.to_string(), line, column, message));
    }
}

/// `CharacterUtil.PRUDENT`, the characters the Java emitter removes from messages.
fn is_scrubbed(c: char) -> bool {
    matches!(c, '\0'..='\u{8}' | '\u{B}' | '\u{C}' | '\u{E}'..='\u{1F}' | '\u{7F}'..='\u{9F}')
        || matches!(c, '\u{FDD0}'..='\u{FDDF}' | '\u{FEFF}')
}

/// One fixture row of file `name`; malformed fixture data fails the test.
fn row(name: &str, value: &serde_json::Value) -> Row {
    let bad = || -> ! { panic!("{name}: malformed row {value}") };
    let text = |index: usize| value[index].as_str().unwrap_or_else(|| bad()).to_string();
    let number = |index: usize| match &value[index] {
        serde_json::Value::Null => None,
        field => Some(
            field
                .as_u64()
                .and_then(|n| u32::try_from(n).ok())
                .unwrap_or_else(|| bad()),
        ),
    };
    (text(0), number(1), number(2), text(3))
}

fn fatal(rows: &[Row]) -> Option<&Row> {
    rows.iter().find(|row| row.0 == "fatal")
}

#[test]
fn corpus_matches_java() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR"));
    let corpus = root.join("../../scripts/xml_diff/xml_wf/corpus");
    let data = std::fs::read_to_string(root.join("tests/data/java_wf.json"))
        .unwrap_or_else(|error| panic!("java_wf.json: {error}"));
    let java: BTreeMap<String, serde_json::Value> =
        serde_json::from_str(&data).unwrap_or_else(|error| panic!("java_wf.json: {error}"));
    let show = std::env::var_os("VNU_XML_DIFF").is_some();

    let (mut verdicts, mut fatals, mut exact, mut java_fatals) = (0, 0, 0, 0);
    for (name, expected) in &java {
        let bytes =
            std::fs::read(corpus.join(name)).unwrap_or_else(|error| panic!("{name}: {error}"));
        let expected: Vec<Row> = expected
            .as_array()
            .unwrap_or_else(|| panic!("{name}: rows must be an array"))
            .iter()
            .map(|value| row(name, value))
            .collect();
        let mut found = Collect::default();
        vnu_xml::parse(&bytes, Some("utf-8"), &mut found);
        let found = found.0;

        let (want, got) = (fatal(&expected), fatal(&found));
        java_fatals += usize::from(want.is_some());
        verdicts += usize::from(want.is_some() == got.is_some());
        fatals += usize::from(want.is_some() && want == got);
        exact += usize::from(expected == found);
        if show && expected != found {
            println!("== {name}");
            for row in &expected {
                println!("  java {row:?}");
            }
            for row in &found {
                println!("  rust {row:?}");
            }
        }
    }
    println!(
        "verdicts {verdicts}/{} fatals {fatals}/{java_fatals} exact {exact}/{}",
        java.len(),
        java.len()
    );
    assert!(
        verdicts >= MIN_VERDICTS,
        "well-formedness verdicts regressed"
    );
    assert!(fatals >= MIN_FATALS, "fatal matches regressed");
    assert!(exact >= MIN_EXACT, "message matches regressed");
}
