use crate::context::{ElementContext, ValidationContext};
use crate::schema::relaxng::datatypes::check_image_candidate_strings_width;
use crate::schema::relaxng::messages::vnu_bad_attr_value_text;
use vnu_core::VNuMessage;

pub fn validate_media_attributes(
    ctx: &ValidationContext,
    tag: &ElementContext,
    el: &str,
    is_in_picture: bool,
    is_in_video_or_audio: bool,
    sibling_sources: &mut Vec<SiblingSource>,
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

    // 4. Assertions: srcset and sizes on img and source (link is in link::relations)
    if matches!(el, "img" | "source") {
        check_srcset_and_sizes(ctx, tag, el, is_in_picture, sibling_sources, msgs);
    }
}

/// A `source` child of `picture`, as `Assertions.siblingSources` records its
/// attributes until the `picture` end tag.
pub struct SiblingSource {
    media: Option<String>,
    has_type: bool,
    sizes: Option<String>,
    srcset: Option<String>,
    line: usize,
    col: usize,
}

impl SiblingSource {
    pub fn new(tag: &ElementContext) -> Self {
        Self {
            media: tag.get_attr("media").map(str::to_string),
            has_type: tag.has_attr("type"),
            sizes: tag.get_attr("sizes").map(str::to_string),
            srcset: tag.get_attr("srcset").map(str::to_string),
            line: tag.line,
            col: tag.col,
        }
    }
}

/// The `img` / `source` part of the Assertions srcset and sizes checks.
/// `has_width` is the `imageCandidateString.hasWidth` property: reset for
/// every element, set by any srcset check that sees a width descriptor.
fn check_srcset_and_sizes(
    ctx: &ValidationContext,
    tag: &ElementContext,
    el: &str,
    parent_is_picture: bool,
    sibling_sources: &mut Vec<SiblingSource>,
    msgs: &mut Vec<VNuMessage>,
) {
    let sizes = tag.get_attr("sizes");
    let lazy = is_lazy_loading(tag.get_attr("loading"));
    let sizes_auto = sizes_starts_with_auto(sizes);
    let mut has_width = false;
    let error = |text: &str| VNuMessage::error(text, tag.line, tag.col);
    if let Some(srcset) = tag.get_attr("srcset") {
        let (seen, result) = check_image_candidate_strings_width(srcset, sizes.is_some());
        has_width = seen;
        match result {
            Ok(()) if has_width && sizes.is_none() && el != "source" => msgs.push(error(
                "When the “srcset” attribute has any image candidate string with a width descriptor, the “sizes” attribute must also be specified.",
            )),
            Ok(()) => {}
            Err(detail) => msgs.push(error(&vnu_bad_attr_value_text(
                &ctx.element_phrase(el, tag.ns, false),
                "srcset",
                srcset,
                &detail,
            ))),
        }
        if parent_is_picture {
            check_sibling_media(sibling_sources, msgs);
        }
    } else if sizes.is_some_and(|s| !(el == "img" && s.eq_ignore_ascii_case("auto"))) {
        msgs.push(error(
            "The “sizes” attribute must only be specified if the “srcset” attribute is also specified.",
        ));
    }
    if el == "img" && sizes_auto && !lazy {
        msgs.push(error(
            "The “sizes” attribute value starting with “auto” is only valid for lazy-loaded images. Add “loading=\"lazy\"” to this element.",
        ));
    }
    // What the sources need depends on whether the img allows auto-sizes.
    if el == "img" && parent_is_picture && !(lazy && sizes_auto) {
        check_sibling_sizes(sibling_sources, has_width, msgs);
    }
}

/// The checks on the earlier `source` siblings of an `img` or `source` with
/// `srcset`; a source without `media` and `type` is reported once and dropped.
fn check_sibling_media(sibling_sources: &mut Vec<SiblingSource>, msgs: &mut Vec<VNuMessage>) {
    sibling_sources.retain(|source| {
        let error = |text: &str| VNuMessage::error(text, source.line, source.col);
        match source.media.as_deref().map(trim_spaces) {
            None if !source.has_type => {
                msgs.push(error(
                    "A “source” element that has a following sibling “source” element or “img” element with a “srcset” attribute must have a “media” attribute and/or “type” attribute.",
                ));
                return false;
            }
            Some("") => msgs.push(error("Value of “media” attribute here must not be empty.")),
            Some(media) if media.eq_ignore_ascii_case("all") => {
                msgs.push(error("Value of “media” attribute here must not be “all”."))
            }
            _ => {}
        }
        true
    });
}

/// The sizes of the `source` siblings, checked at an `img` that does not
/// allow auto-sizes. `has_width` stays set from one check to the next.
fn check_sibling_sizes(
    sibling_sources: &[SiblingSource],
    mut has_width: bool,
    msgs: &mut Vec<VNuMessage>,
) {
    for source in sibling_sources {
        let error = |text: &str| VNuMessage::error(text, source.line, source.col);
        if sizes_starts_with_auto(source.sizes.as_deref()) {
            msgs.push(error(
                "A “sizes” attribute value starting with “auto” on a “source” element requires the following “img” element to have a “loading” attribute set to “lazy” and a “sizes” attribute value starting with “auto”.",
            ));
        } else if let (Some(srcset), None) = (&source.srcset, &source.sizes) {
            let (seen, result) = check_image_candidate_strings_width(srcset, false);
            has_width |= seen;
            // An invalid srcset was reported at the source itself.
            if result.is_ok() && has_width {
                msgs.push(error(
                    "When the “srcset” attribute has any image candidate string with a width descriptor, the “sizes” attribute must also be specified — unless the following “img” element has a “loading” attribute set to “lazy” and a “sizes” attribute value starting with “auto”.",
                ));
            }
        }
    }
}

/// `Assertions.isSpace`: the characters `trimSpaces` removes.
fn is_space(c: char) -> bool {
    matches!(c, ' ' | '\t' | '\n' | '\u{c}' | '\r')
}

fn trim_spaces(s: &str) -> &str {
    s.trim_matches(is_space)
}

/// `isLazyLoading`.
fn is_lazy_loading(loading: Option<&str>) -> bool {
    loading.is_some_and(|l| l.eq_ignore_ascii_case("lazy"))
}

/// `sizesStartsWithAuto`: "auto", alone or before a comma.
fn sizes_starts_with_auto(sizes: Option<&str>) -> bool {
    let Some(sizes) = sizes else {
        return false;
    };
    let trimmed = sizes.trim_start_matches(is_space);
    match trimmed.get(..4) {
        Some(head) if head.eq_ignore_ascii_case("auto") => {
            let rest = trimmed[4..].trim_start_matches(is_space);
            rest.is_empty() || rest.starts_with(',')
        }
        _ => false,
    }
}
