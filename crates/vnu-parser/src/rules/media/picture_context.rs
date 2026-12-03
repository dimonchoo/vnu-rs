use crate::context::{ElementContext, ValidationContext};
use vnu_core::VNuMessage;

const DISALLOWED_ON_PICTURE: &[&str] = &[
    "align",
    "alt",
    "border",
    "crossorigin",
    "height",
    "hspace",
    "ismap",
    "longdesc",
    "lowsrc",
    "media",
    "name",
    "role",
    "sizes",
    "src",
    "vspace",
    "width",
];

const DISALLOWED_ON_SOURCE_IN_PICTURE: &[&str] = &[
    "align",
    "alt",
    "border",
    "crossorigin",
    "hspace",
    "ismap",
    "longdesc",
    "role",
    "vspace",
];

#[derive(Debug, Clone, Default)]
pub struct PictureState {
    pub seen_img: bool,
}

pub fn handle_picture_open(
    ctx: &ValidationContext,
    tag: &ElementContext,
    msgs: &mut Vec<VNuMessage>,
) -> PictureState {
    if ctx.is_descendant_of("picture") {
        msgs.push(VNuMessage::error(
            "Element “picture” not allowed as child of “picture” in this context.",
            tag.line,
            tag.col,
        ));
    }
    if let Some(parent) = ctx.open_elements.last() {
        if matches!(
            parent.name.to_ascii_lowercase().as_str(),
            "dl" | "ul" | "hgroup" | "rp"
        ) {
            msgs.push(VNuMessage::error(
                format!(
                    "Element “picture” not allowed as child of “{}” in this context.",
                    parent.name.to_ascii_lowercase()
                ),
                tag.line,
                tag.col,
            ));
        }
    }
    for attr in DISALLOWED_ON_PICTURE {
        if tag.has_attr(attr) {
            msgs.push(VNuMessage::error(
                format!(
                    "Attribute “{}” not allowed on element “picture” at this point.",
                    attr
                ),
                tag.line,
                tag.col,
            ));
        }
    }
    PictureState::default()
}

pub fn handle_picture_child(
    state: &mut PictureState,
    tag: &ElementContext,
    el: &str,
    msgs: &mut Vec<VNuMessage>,
) {
    if !matches!(el, "source" | "img" | "script" | "template") {
        msgs.push(VNuMessage::error(
            format!(
                "Element “{}” not allowed as child of “picture” in this context.",
                el
            ),
            tag.line,
            tag.col,
        ));
    } else if el == "source" {
        if !tag.has_attr("srcset") {
            msgs.push(VNuMessage::error(
                "Element “source” is missing required attribute “srcset”.",
                tag.line,
                tag.col,
            ));
        }
        if tag.has_attr("src") {
            msgs.push(VNuMessage::error(
                "Attribute “src” not allowed on element “source” at this point.",
                tag.line,
                tag.col,
            ));
        }
        for attr in DISALLOWED_ON_SOURCE_IN_PICTURE {
            if tag.has_attr(attr) {
                msgs.push(VNuMessage::error(
                    format!(
                        "Attribute “{}” not allowed on element “source” at this point.",
                        attr
                    ),
                    tag.line,
                    tag.col,
                ));
            }
        }
        if state.seen_img {
            msgs.push(VNuMessage::error(
                "Element “source” not allowed as child of “picture” in this context.",
                tag.line,
                tag.col,
            ));
        }
    } else if el == "img" {
        if state.seen_img {
            msgs.push(VNuMessage::error(
                "Element “img” not allowed as child of “picture” in this context.",
                tag.line,
                tag.col,
            ));
        } else {
            state.seen_img = true;
        }
    }
}
