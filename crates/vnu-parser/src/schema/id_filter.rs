//! `nu.validator.xml.IdFilter`: the ID checks v.Nu runs on XML documents, before
//! the schema sees the events. `id` (outside CML) and `xml:id` are IDs, and so is
//! any other attribute the internal subset declares of type ID.

use super::xml_events::{XML_NS, XmlAttribute};
use std::collections::HashMap;
use vnu_core::VNuMessage;

const CML_NS: &str = "http://www.xml-cml.org/schema";

#[derive(Debug, Default)]
pub struct IdFilter {
    /// Each ID value and the position of the start tag that declared it first.
    ids: HashMap<String, (usize, usize)>,
}

impl IdFilter {
    /// `startDocument` and `endDocument`.
    pub fn reset(&mut self) {
        self.ids.clear();
    }

    pub fn start_element(
        &mut self,
        ns_uri: &str,
        attributes: &[XmlAttribute],
        at: (usize, usize),
        out: &mut Vec<VNuMessage>,
    ) {
        for a in attributes {
            let is_id = a.local == "id";
            if is_id && a.ns_uri.is_empty() && ns_uri != CML_NS {
                self.check_id("id", &a.value, at, out);
            } else if is_id && a.ns_uri == XML_NS {
                let value = av_normalize(&a.value);
                if !vnu_relaxng::is_xml_ncname(&value) {
                    out.push(VNuMessage::error(
                        format!("“{value}” is not a Namespaces in XML 1.0 NCName."),
                        at.0,
                        at.1,
                    ));
                }
                self.check_id("xml:id", &value, at, out);
            } else if a.declared_type == "ID" {
                out.push(VNuMessage::warning(
                    format!(
                        "Unusual attribute “{}” declared be of type ID. This may be a compatibility problem when the DTD is not processed.",
                        a.qname
                    ),
                    at.0,
                    at.1,
                ));
                self.check_id(&a.qname, &a.value, at, out);
            }
        }
    }

    fn check_id(
        &mut self,
        name: &str,
        value: &str,
        (line, col): (usize, usize),
        out: &mut Vec<VNuMessage>,
    ) {
        if value.is_empty() {
            out.push(VNuMessage::error(
                format!(
                    "Attribute “{name}” had the empty string as the value but the empty string cannot be used as an ID."
                ),
                line,
                col,
            ));
            return;
        }
        match self.ids.get(value) {
            None => {
                self.ids.insert(value.to_string(), (line, col));
            }
            Some(&(first_line, first_col)) => {
                out.push(VNuMessage::error(
                    format!("Attribute “{name}” declares a duplicate ID value “{value}”."),
                    line,
                    col,
                ));
                out.push(VNuMessage::warning(
                    format!("The first occurrence of the ID value “{value}” was here."),
                    first_line,
                    first_col,
                ));
            }
        }
    }
}

/// `IdFilter.avNormalize`: runs of characters up to U+0020 collapsed to their first
/// character, none at either end.
fn av_normalize(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut prev_was_space = true;
    for c in value.chars() {
        if c <= ' ' {
            if !prev_was_space {
                out.push(c);
                prev_was_space = true;
            }
        } else {
            out.push(c);
            prev_was_space = false;
        }
    }
    if prev_was_space {
        out.pop();
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn att(ns_uri: &str, local: &str, value: &str) -> XmlAttribute {
        XmlAttribute {
            ns_uri: ns_uri.into(),
            local: local.into(),
            qname: local.into(),
            value: value.into(),
            declared_type: "CDATA".into(),
        }
    }

    #[test]
    fn duplicate_and_empty_ids() {
        let mut f = IdFilter::default();
        let mut out = Vec::new();
        f.start_element("", &[att("", "id", "a")], (1, 1), &mut out);
        f.start_element("", &[att("", "id", "a")], (2, 1), &mut out);
        f.start_element("", &[att("", "id", "")], (3, 1), &mut out);
        let texts: Vec<_> = out.iter().map(|m| m.message.as_str()).collect();
        assert_eq!(
            texts,
            [
                "Attribute “id” declares a duplicate ID value “a”.",
                "The first occurrence of the ID value “a” was here.",
                "Attribute “id” had the empty string as the value but the empty string cannot be used as an ID.",
            ]
        );
        assert_eq!(out[1].last_line, Some(1));
    }

    #[test]
    fn xml_id_is_normalized_and_checked() {
        let mut f = IdFilter::default();
        let mut out = Vec::new();
        f.start_element("", &[att(XML_NS, "id", " 1x ")], (1, 1), &mut out);
        assert_eq!(
            out[0].message,
            "“1x” is not a Namespaces in XML 1.0 NCName."
        );
        assert_eq!(av_normalize("\t a \n\n b "), "a b");
    }
}
