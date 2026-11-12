//! `RelValue`: the `rel` keywords of `link`, `a` and `area`. Unregistered keywords
//! longer than three characters get a "Typo for" warning when they are one or two
//! edits away from a registered one.

use super::{Html5Datatype, bad, bad_literal, is_whitespace, java_hash_order, warning};
use std::sync::LazyLock;
use vnu_relaxng::DatatypeException;

/// `registeredValues`, in the order Java's `Arrays.asList` adds them.
const REGISTERED: &[&str] = &[
    "about",
    "acl",
    "alternate",
    "amphtml",
    "api-catalog",
    "appendix",
    "apple-touch-icon",
    "apple-touch-startup-image",
    "archives",
    "author",
    "blocked-by",
    "bookmark",
    "c2pa-manifest",
    "canonical",
    "chapter",
    "cite-as",
    "collection",
    "compression-dictionary",
    "contents",
    "convertedfrom",
    "copyright",
    "create-form",
    "current",
    "deprecation",
    "describedby",
    "describes",
    "disclosure",
    "dns-prefetch",
    "duplicate",
    "edit",
    "edit-form",
    "edit-media",
    "enclosure",
    "external",
    "first",
    "geofeed",
    "glossary",
    "help",
    "hosts",
    "hub",
    "ice-server",
    "icon",
    "index",
    "intervalafter",
    "intervalbefore",
    "intervalcontains",
    "intervaldisjoint",
    "intervalduring",
    "intervalequals",
    "intervalfinishedby",
    "intervalfinishes",
    "intervalin",
    "intervalmeets",
    "intervalmetby",
    "intervaloverlappedby",
    "intervaloverlaps",
    "intervalstartedby",
    "intervalstarts",
    "item",
    "last",
    "latest-version",
    "license",
    "linkset",
    "lrdd",
    "manifest",
    "mask-icon",
    "me",
    "media-feed",
    "memento",
    "micropub",
    "modulepreload",
    "monitor",
    "monitor-group",
    "next",
    "next-archive",
    "nofollow",
    "noopener",
    "noreferrer",
    "opener",
    "openid2.local_id",
    "openid2.provider",
    "original",
    "p3pv1",
    "payment",
    "pingback",
    "preconnect",
    "predecessor-version",
    "prefetch",
    "preload",
    "prerender",
    "prev",
    "prev-archive",
    "preview",
    "previous",
    "privacy-policy",
    "profile",
    "publication",
    "rdap-active",
    "rdap-bottom",
    "rdap-down",
    "rdap-top",
    "rdap-up",
    "related",
    "replies",
    "restconf",
    "ruleinput",
    "search",
    "section",
    "self",
    "service",
    "service-desc",
    "service-doc",
    "service-meta",
    "sip-trunking-capability",
    "sitemap",
    "sponsored",
    "start",
    "status",
    "stylesheet",
    "subsection",
    "successor-version",
    "sunset",
    "tag",
    "terms-of-service",
    "timegate",
    "timemap",
    "type",
    "ugc",
    "up",
    "version-history",
    "via",
    "webmention",
    "working-copy",
    "working-copy-of",
];

/// `registeredValues` in `HashSet` iteration order (`new HashSet<>(collection)`
/// sizes its table for the collection: `size / .75 + 1`, rounded up to a power of
/// two).
static REGISTERED_HASH_ORDER: LazyLock<Vec<&'static str>> = LazyLock::new(|| {
    let capacity = ((REGISTERED.len() as f32 / 0.75) as usize + 1)
        .max(16)
        .next_power_of_two();
    java_hash_order(REGISTERED.iter().copied(), capacity)
        .into_iter()
        .map(|i| REGISTERED[i])
        .collect()
});

pub struct RelValue;

impl Html5Datatype for RelValue {
    fn name(&self) -> &'static str {
        "list of link-type keywords"
    }

    fn check(&self, s: &str) -> Result<(), DatatypeException> {
        let mut seen: Vec<&str> = Vec::new();
        for token in s.split(is_whitespace).filter(|t| !t.is_empty()) {
            if seen.contains(&token) {
                return Err(bad_literal(self.name(), "Duplicate keyword ", token, "."));
            }
            seen.push(token);
            let for_validation = token.strip_prefix(':').unwrap_or(token);
            if for_validation.encode_utf16().count() <= 3 {
                continue;
            }
            if REGISTERED.contains(&token.to_lowercase().as_str()) {
                continue;
            }
            if let Some(closest) = find_closest_match(for_validation) {
                return Err(warning(bad(self.name(), format!(" Typo for “{closest}”?"))));
            }
        }
        Ok(())
    }
}

fn find_closest_match(token: &str) -> Option<&'static str> {
    let token: Vec<u16> = token.to_lowercase().encode_utf16().collect();
    let threshold = if token.len() < 7 { 1 } else { 2 };
    let mut best = None;
    let mut best_distance = usize::MAX;
    for &registered in REGISTERED_HASH_ORDER.iter() {
        let reg: Vec<u16> = registered.encode_utf16().collect();
        if reg.len() <= 3 || token.len().abs_diff(reg.len()) > 2 {
            continue;
        }
        if token[0] != reg[0] && token[token.len() - 1] != reg[reg.len() - 1] {
            continue;
        }
        let distance = edit_distance(&token, &reg);
        if distance > 0 && distance <= threshold && distance < best_distance {
            best_distance = distance;
            best = Some(registered);
        }
    }
    best
}

/// Optimal string alignment distance, as `RelValue.editDistance` computes it.
fn edit_distance(a: &[u16], b: &[u16]) -> usize {
    let mut two_back = vec![0; b.len() + 1];
    let mut prev: Vec<usize> = (0..=b.len()).collect();
    let mut cur = vec![0; b.len() + 1];
    for i in 1..=a.len() {
        cur[0] = i;
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            cur[j] = (prev[j] + 1).min(cur[j - 1] + 1).min(prev[j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                cur[j] = cur[j].min(two_back[j - 2] + 1);
            }
        }
        std::mem::swap(&mut two_back, &mut prev);
        std::mem::swap(&mut prev, &mut cur);
    }
    prev[b.len()]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn typos() {
        let e = RelValue.check("alternat").unwrap_err();
        assert!(e.warning);
        assert_eq!(
            e.message.as_deref(),
            Some("Bad list of link-type keywords:  Typo for “alternate”?")
        );
        assert!(RelValue.check("stylesheet nofollow foo").is_ok());
        assert!(RelValue.check("a a").is_err());
    }
}
