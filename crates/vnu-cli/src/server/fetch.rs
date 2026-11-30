use super::parse::MAX_BODY_SIZE;
use crate::service::{serialize_report_json, validate_content};
use std::error::Error;
use std::io::Read;
use std::time::Duration;
use vnu_core::{MessageSubType, VNuMessage, VNuReport};
use vnu_parser::ValidatorEngine;

/// A page fetched for checking.
struct Document {
    xhtml: bool,
    content: String,
}

/// The `doc` parameter of a request path, and whether `showsource=yes` is set.
pub fn doc_request(path: &str) -> Option<(String, bool)> {
    let url = reqwest::Url::parse(&format!("http://localhost{path}")).ok()?;
    let doc = url.query_pairs().find(|(k, _)| k == "doc")?.1.into_owned();
    let show_source = url
        .query_pairs()
        .any(|(k, v)| k == "showsource" && v == "yes");
    Some((doc, show_source))
}

/// Fetches `address` and checks it, like Java's `?doc=` web service. When the
/// page can't be fetched, the report holds one non-document `io` error.
pub fn check_document(
    engine: &mut ValidatorEngine,
    address: &str,
    show_source: bool,
) -> Result<String, String> {
    let mut value: serde_json::Value = match fetch_document(address) {
        Ok(document) => {
            let (_, json) = validate_content(engine, &document.content, document.xhtml, false)?;
            let mut value: serde_json::Value =
                serde_json::from_str(&json).map_err(|e| e.to_string())?;
            if show_source {
                let content_type = if document.xhtml {
                    "application/xhtml+xml"
                } else {
                    "text/html"
                };
                value["source"] = serde_json::json!({
                    "type": content_type,
                    "encoding": "UTF-8",
                    "code": document.content,
                });
            }
            value
        }
        Err(message) => {
            let mut error = VNuMessage::non_document_error(message).with_url(address);
            error.sub_type = Some(MessageSubType::Io);
            let report = VNuReport {
                messages: vec![error],
                ..VNuReport::new()
            };
            serde_json::from_str(&serialize_report_json(&report, false)?)
                .map_err(|e| e.to_string())?
        }
    };
    value["url"] = address.into();
    serde_json::to_string(&value).map_err(|e| e.to_string())
}

fn fetch_document(address: &str) -> Result<Document, String> {
    let url = reqwest::Url::parse(address).map_err(|e| {
        if address.contains("://") {
            format!("Bad URL: {e}")
        } else {
            "Missing scheme".to_string()
        }
    })?;
    if !matches!(url.scheme(), "http" | "https") {
        return Err(format!("Unsupported URI scheme: “{}”.", url.scheme()));
    }
    let response = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("Validator.nu/LV")
        .build()
        .and_then(|client| {
            client
                .get(url)
                .header(
                    reqwest::header::ACCEPT,
                    "text/html,application/xhtml+xml;q=0.9,*/*;q=0.1",
                )
                .send()
        })
        .map_err(|e| format!("HTTP request failed: {}", error_chain(&e)))?;
    let status = response.status();
    if !status.is_success() {
        return Err(format!(
            "HTTP resource not retrievable. The HTTP status from the remote server was: {}.",
            status.as_u16()
        ));
    }
    let content_type = response
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .and_then(|v| v.to_str().ok())
        .and_then(|v| v.split(';').next())
        .unwrap_or("text/html")
        .trim()
        .to_ascii_lowercase();
    let xhtml = match content_type.as_str() {
        "text/html" => false,
        "application/xhtml+xml" => true,
        other => return Err(format!("Non-HTML Content-Type: “{other}”.")),
    };
    let mut body = Vec::new();
    response
        .take(MAX_BODY_SIZE as u64 + 1)
        .read_to_end(&mut body)
        .map_err(|e| format!("HTTP request failed: {}", error_chain(&e)))?;
    if body.is_empty() {
        return Err("Empty response.".to_string());
    }
    if body.len() > MAX_BODY_SIZE {
        return Err("The page is larger than the 10 MB limit.".to_string());
    }
    Ok(Document {
        xhtml,
        content: String::from_utf8_lossy(&body).into_owned(),
    })
}

/// The error and its causes, which hold the useful part ("dns error: ...").
fn error_chain(error: &dyn Error) -> String {
    let mut text = error.to_string();
    let mut source = error.source();
    while let Some(cause) = source {
        text.push_str(": ");
        text.push_str(&cause.to_string());
        source = cause.source();
    }
    text
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_doc_parameter() {
        assert_eq!(
            doc_request("/?out=json&showsource=yes&doc=https%3A%2F%2Fexample.com%2F%3Fa%3D1"),
            Some(("https://example.com/?a=1".to_string(), true))
        );
        assert_eq!(doc_request("/?out=json"), None);
    }

    #[test]
    fn needs_a_scheme() {
        assert_eq!(
            fetch_document("example.com").err().as_deref(),
            Some("Missing scheme")
        );
        assert!(fetch_document("ftp://example.com/").is_err());
    }
}
