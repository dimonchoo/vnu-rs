use crate::context::ElementContext;
use std::collections::HashSet;

pub fn validate_usemap(
    tag: &ElementContext,
    el: &str,
    pending_usemap_checks: &mut Vec<(String, usize, usize)>,
    defined_map_names: &mut HashSet<String>,
) {
    // Java's UsemapChecker keeps one location per name (a LinkedHashMap: first
    // seen order, last location) and reads the name after the first `#`.
    let target = tag
        .get_attr("usemap")
        .and_then(|usemap| usemap.split_once('#'))
        .map(|(_, target)| target)
        .filter(|target| !target.is_empty() && matches!(el, "img" | "object"));
    if let Some(target) = target {
        match pending_usemap_checks
            .iter_mut()
            .find(|(name, ..)| name == target)
        {
            Some(entry) => (entry.1, entry.2) = (tag.line, tag.col),
            None => pending_usemap_checks.push((target.to_string(), tag.line, tag.col)),
        }
    }
    if el == "map" {
        if let Some(name) = tag.get_attr("name") {
            defined_map_names.insert(name.to_string());
        }
    }
}
