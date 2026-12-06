use super::fetch_guard::{self, PublicOnly};
use super::parse::MAX_BODY_SIZE;
use crate::service::{charset_param, check_mode, serialize_report_json, validate_body};
use reqwest::blocking::Client;
use reqwest::redirect::{Attempt, Policy};
use std::error::Error;
use std::io::Read;
use std::sync::{Arc, OnceLock};
use std::time::Duration;
use vnu_core::{MessageSubType, VNuMessage, VNuReport};
use vnu_parser::engine::read_buffers::Transport;
use vnu_parser::{CheckMode, ValidatorEngine};

/// A page fetched for checking.
struct Document {
    /// The Content-Type without parameters, lowercase.
    media_type: String,
    mode: CheckMode,
    charset: Option<String>,
    body: Vec<u8>,
}

/// One HTTP client shared by all workers, and whether non-public hosts may be fetched.
struct Fetcher {
    client: Client,
    allow_private: bool,
}

fn shared_fetcher() -> Result<&'static Fetcher, String> {
    static FETCHER: OnceLock<Result<Fetcher, String>> = OnceLock::new();
    FETCHER
        .get_or_init(|| build_fetcher(fetch_guard::allow_private_from_env()))
        .as_ref()
        .map_err(Clone::clone)
}

fn build_fetcher(allow_private: bool) -> Result<Fetcher, String> {
    let mut builder = Client::builder()
        .timeout(Duration::from_secs(20))
        .user_agent("Validator.nu/LV");
    if !allow_private {
        // A proxy would resolve the target itself, past the address check.
        builder = builder
            .dns_resolver(Arc::new(PublicOnly))
            .redirect(Policy::custom(public_redirect))
            .no_proxy();
    }
    let client = builder
        .build()
        .map_err(|e| format!("HTTP client failed: {}", error_chain(&e)))?;
    Ok(Fetcher {
        client,
        allow_private,
    })
}

/// reqwest's default redirect limit, plus the IP literal check on each hop.
fn public_redirect(attempt: Attempt) -> reqwest::redirect::Action {
    if attempt.previous().len() >= 10 {
        return attempt.error("too many redirects");
    }
    match fetch_guard::check_host(attempt.url()) {
        Ok(()) => attempt.follow(),
        Err(refused) => attempt.error(refused),
    }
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
    let fetched = shared_fetcher().and_then(|fetcher| fetch_document(fetcher, address));
    let mut value: serde_json::Value = match fetched {
        Ok(document) => {
            let (_, json) = validate_body(
                engine,
                &document.body,
                document.mode,
                document.charset.as_deref(),
                Transport::File,
                false,
            )?;
            let mut value: serde_json::Value =
                serde_json::from_str(&json).map_err(|e| e.to_string())?;
            if show_source {
                value["source"] = serde_json::json!({
                    "type": document.media_type,
                    "encoding": "UTF-8",
                    "code": String::from_utf8_lossy(&document.body),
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

fn fetch_document(fetcher: &Fetcher, address: &str) -> Result<Document, String> {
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
    if !fetcher.allow_private {
        fetch_guard::check_host(&url).map_err(|refused| refused.to_string())?;
    }
    let response = fetcher
        .client
        .get(url)
        .header(
            reqwest::header::ACCEPT,
            "text/html,application/xhtml+xml;q=0.9,*/*;q=0.1",
        )
        .send()
        .map_err(|e| {
            fetch_guard::refusal(&e)
                .unwrap_or_else(|| format!("HTTP request failed: {}", error_chain(&e)))
        })?;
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
        .unwrap_or("text/html");
    let charset = charset_param(content_type);
    let media_type = content_type
        .split(';')
        .next()
        .unwrap_or_default()
        .trim()
        .to_ascii_lowercase();
    let Some(mode) = check_mode(&media_type) else {
        return Err(format!("Non-HTML Content-Type: “{media_type}”."));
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
        media_type,
        mode,
        charset,
        body,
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

    fn guarded() -> Fetcher {
        build_fetcher(false).expect("client")
    }

    #[test]
    fn needs_a_scheme() {
        let fetcher = guarded();
        assert_eq!(
            fetch_document(&fetcher, "example.com").err().as_deref(),
            Some("Missing scheme")
        );
        assert!(fetch_document(&fetcher, "ftp://example.com/").is_err());
    }

    #[test]
    fn refuses_non_public_hosts() {
        let fetcher = guarded();
        for address in [
            "http://127.0.0.1:1/",
            "http://[::1]:1/",
            "http://169.254.169.254/latest/meta-data/",
            "http://localhost:1/",
        ] {
            let error = fetch_document(&fetcher, address).err().unwrap_or_default();
            assert!(error.starts_with("Refusing to fetch"), "{address}: {error}");
        }
    }

    #[test]
    fn opt_out_fetches_private_hosts() {
        let fetcher = build_fetcher(true).expect("client");
        let error = fetch_document(&fetcher, "http://127.0.0.1:1/")
            .err()
            .unwrap_or_default();
        assert!(error.starts_with("HTTP request failed"), "{error}");
    }
}
