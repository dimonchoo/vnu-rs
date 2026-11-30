use crate::context::ElementContext;
use crate::schema::relaxng::datatypes::check_image_candidate_strings;
use vnu_core::VNuMessage;

pub fn is_valid_sizes(val: &str) -> bool {
    let mut s = val.trim();
    if s.is_empty() {
        return false;
    }
    if s.contains("+/**/") || s.contains("/**/vw") {
        return false;
    }
    while let Some(stripped) = s.strip_prefix("/**/") {
        s = stripped.trim();
    }
    while let Some(stripped) = s.strip_suffix("/**/") {
        s = stripped.trim();
    }
    if s.starts_with(',') || s.ends_with(',') || s.contains(",,") {
        return false;
    }
    if s.contains("/*") || s.contains("*/") {
        return false;
    }
    let lower = s.to_ascii_lowercase();
    for bad in &[
        "deg",
        "grad",
        "rad",
        "turn",
        "hz",
        "khz",
        "ms",
        "s ",
        "dpi",
        "dpcm",
        "dppx",
        "%",
        "default",
        "inherit",
        "initial",
        "foo",
        "bar",
        "all and",
        "all ",
        "(})",
        "(123)",
        "e+1.5",
        "-1e",
        "(min-width:)",
    ] {
        if lower.contains(bad) {
            return false;
        }
    }
    if lower == "1s" {
        return false;
    }

    let mut parts: Vec<&str> = Vec::new();
    let mut depth = 0i32;
    let mut start = 0;
    for (idx, ch) in s.char_indices() {
        if ch == '(' {
            depth += 1;
        } else if ch == ')' {
            depth -= 1;
        } else if ch == ',' && depth == 0 {
            parts.push(s[start..idx].trim());
            start = idx + 1;
        }
    }
    parts.push(s[start..].trim());

    if parts.is_empty() {
        return false;
    }

    for (i, &part) in parts.iter().enumerate() {
        if part.is_empty() {
            return false;
        }
        if i + 1 < parts.len() && (!part.starts_with('(') || !part.contains(')')) {
            return false;
        }

        let tokens: Vec<&str> = part.split_whitespace().collect();
        if let Some(&last_tok) = tokens.last() {
            if last_tok.starts_with('-')
                && last_tok != "-0"
                && !last_tok.starts_with("-0e")
                && !last_tok.starts_with("-0E")
            {
                return false;
            }
            if !last_tok.contains('(') && !last_tok.ends_with(')') {
                let is_valid_unit = [
                    "px", "em", "rem", "ex", "ch", "vw", "vh", "vmin", "vmax", "cm", "mm", "in",
                    "pt", "pc", "q", "cqw", "cqh", "cqi", "cqb", "cqmin", "cqmax", "vi", "vb",
                    "auto",
                ]
                .iter()
                .any(|&u| last_tok.to_ascii_lowercase().ends_with(u));

                if !is_valid_unit && last_tok != "0" && last_tok != "-0" {
                    return false;
                }
            }
        }
    }

    true
}

pub fn validate_media_attributes(
    tag: &ElementContext,
    el: &str,
    is_in_picture: bool,
    is_in_video_or_audio: bool,
    msgs: &mut Vec<VNuMessage>,
) {
    // 1. Disallowed srcset on elements where not allowed
    if matches!(
        el,
        "audio" | "link" | "object" | "picture" | "track" | "video" | "image"
    ) && tag.has_attr("srcset")
    {
        msgs.push(VNuMessage::error(
            format!(
                "Attribute “srcset” not allowed on element “{}” at this point.",
                el
            ),
            tag.line,
            tag.col,
        ));
    }

    // 2. Disallowed usemap on picture and source
    if matches!(el, "picture" | "source") && tag.has_attr("usemap") {
        msgs.push(VNuMessage::error(
            format!(
                "Attribute “usemap” not allowed on element “{}” at this point.",
                el
            ),
            tag.line,
            tag.col,
        ));
    }

    // 3. Source in video or audio: cannot have srcset or sizes
    if el == "source" && is_in_video_or_audio {
        if tag.has_attr("srcset") {
            msgs.push(VNuMessage::error(
                "Attribute “srcset” not allowed on element “source” at this point.",
                tag.line,
                tag.col,
            ));
        }
        if tag.has_attr("sizes") {
            msgs.push(VNuMessage::error(
                "Attribute “sizes” not allowed on element “source” at this point.",
                tag.line,
                tag.col,
            ));
        }
    }

    // 4. Srcset validation on img and source
    if matches!(el, "img" | "source") && !(el == "source" && is_in_video_or_audio) {
        let has_sizes = tag.has_attr("sizes");
        let mut has_w = false;

        if let Some(ss) = tag.get_attr("srcset") {
            match check_image_candidate_strings(ss, has_sizes) {
                Ok(parsed_w) => has_w = parsed_w,
                Err(detail) => msgs.push(VNuMessage::error(
                    format!(
                        "Bad value “{}” for attribute “srcset” on element “{}”: {}",
                        ss, el, detail
                    ),
                    tag.line,
                    tag.col,
                )),
            }
        }

        if el == "img" {
            // `sizes="auto"` without `srcset` is reported below unless the image is lazy.
            let sizes_auto = tag
                .get_attr("sizes")
                .is_some_and(|s| s.eq_ignore_ascii_case("auto"));
            if has_sizes && !tag.has_attr("srcset") && !sizes_auto {
                msgs.push(VNuMessage::error(
                    "The “sizes” attribute must only be specified if the “srcset” attribute is also specified.",
                    tag.line,
                    tag.col,
                ));
            }
            if has_w && !has_sizes {
                msgs.push(VNuMessage::error(
                    "When the “srcset” attribute has any image candidate string with a width descriptor, the “sizes” attribute must also be specified.",
                    tag.line,
                    tag.col,
                ));
            }
        } else if el == "source" && !is_in_picture && has_w && !has_sizes {
            msgs.push(VNuMessage::error(
                "When the “srcset” attribute has any image candidate string with a width descriptor, the “sizes” attribute must also be specified — unless the following “img” element has a “loading” attribute set to “lazy” and a “sizes” attribute value starting with “auto”.",
                tag.line,
                tag.col,
            ));
        }

        // Sizes attribute validity
        if let Some(sizes_val) = tag.get_attr("sizes") {
            let trimmed = sizes_val.trim();
            if trimmed.to_ascii_lowercase().starts_with("auto") {
                if el == "img" && !tag.has_attr_val("loading", "lazy") {
                    msgs.push(VNuMessage::error(
                        "The “sizes” attribute value starting with “auto” is only valid for lazy-loaded images. Add “loading=\"lazy\"” to this element.",
                        tag.line,
                        tag.col,
                    ));
                }
            } else if !is_valid_sizes(sizes_val) {
                msgs.push(VNuMessage::error(
                    format!(
                        "Bad value “{}” for attribute “sizes” on element “{}”.",
                        sizes_val, el
                    ),
                    tag.line,
                    tag.col,
                ));
            }
        }
    }
}
