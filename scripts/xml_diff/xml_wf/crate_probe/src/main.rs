//! For each file print JSON: per crate, null when well-formed, else [line, col, error text].
//! Bytes are decoded as strict UTF-8 (the HTTP charset Java was given); a decode error counts
//! as a fatal error for every crate, like Ælfred2's "Input data does not conform".
use serde_json::{json, Value};
use xml::common::Position;

fn line_col(text: &str, pos: usize) -> (usize, usize) {
    let before = &text[..pos.min(text.len())];
    let line = before.matches('\n').count() + 1;
    let col = before.rsplit('\n').next().unwrap_or("").chars().count() + 1;
    (line, col)
}

fn roxml(text: &str) -> Value {
    let opt = roxmltree::ParsingOptions {
        allow_dtd: true,
        ..Default::default()
    };
    match roxmltree::Document::parse_with_options(text, opt) {
        Ok(_) => Value::Null,
        Err(e) => json!([e.pos().row, e.pos().col, e.to_string()]),
    }
}

fn quick(text: &str) -> Value {
    let mut r = quick_xml::Reader::from_str(text);
    r.config_mut().check_end_names = true;
    r.config_mut().check_comments = true;
    let mut depth: i64 = 0;
    let mut roots = 0;
    loop {
        match r.read_event() {
            Ok(quick_xml::events::Event::Eof) => {
                return if depth != 0 || roots == 0 {
                    let (l, c) = line_col(text, text.len());
                    json!([l, c, "unclosed root / no root"])
                } else {
                    Value::Null
                };
            }
            Ok(quick_xml::events::Event::Start(s)) => {
                if depth == 0 {
                    roots += 1;
                }
                depth += 1;
                for a in s.attributes() {
                    if let Err(e) = a {
                        let (l, c) = line_col(text, r.buffer_position() as usize);
                        return json!([l, c, e.to_string()]);
                    }
                }
            }
            Ok(quick_xml::events::Event::End(_)) => depth -= 1,
            Ok(quick_xml::events::Event::Empty(_)) => {
                if depth == 0 {
                    roots += 1;
                }
            }
            Ok(quick_xml::events::Event::Text(t)) => {
                if let Err(e) = t.unescape() {
                    let (l, c) = line_col(text, r.buffer_position() as usize);
                    return json!([l, c, e.to_string()]);
                }
            }
            Ok(_) => {}
            Err(e) => {
                let (l, c) = line_col(text, r.error_position() as usize);
                return json!([l, c, e.to_string()]);
            }
        }
    }
}

fn xmlrs(text: &str) -> Value {
    for ev in xml::EventReader::from_str(text) {
        if let Err(e) = ev {
            return json!([
                e.position().row + 1,
                e.position().column + 1,
                e.msg().to_string()
            ]);
        }
    }
    Value::Null
}

fn xmlparser_tok(text: &str) -> Value {
    // Tokenizer only: no end-tag matching or entity checks; shows the raw lexical layer.
    for t in xmlparser::Tokenizer::from(text) {
        if let Err(e) = t {
            return json!([e.pos().row, e.pos().col, e.to_string()]);
        }
    }
    Value::Null
}

fn main() {
    let mut out = serde_json::Map::new();
    for path in std::env::args().skip(1) {
        let bytes = std::fs::read(&path).unwrap();
        let bytes = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
        let v = match std::str::from_utf8(bytes) {
            Err(e) => {
                let (l, c) = line_col(
                    std::str::from_utf8(&bytes[..e.valid_up_to()]).unwrap(),
                    e.valid_up_to(),
                );
                let d = json!([l, c, "utf-8 decode"]);
                json!({"roxmltree": d, "quick-xml": d, "xml-rs": d, "xmlparser": d})
            }
            Ok(text) => json!({
                "roxmltree": roxml(text), "quick-xml": quick(text),
                "xml-rs": xmlrs(text), "xmlparser": xmlparser_tok(text)
            }),
        };
        let name = std::path::Path::new(&path);
        let key = format!(
            "{}/{}",
            name.parent()
                .unwrap()
                .file_name()
                .unwrap()
                .to_str()
                .unwrap(),
            name.file_name().unwrap().to_str().unwrap()
        );
        out.insert(key, v);
    }
    println!("{}", Value::Object(out));
}
