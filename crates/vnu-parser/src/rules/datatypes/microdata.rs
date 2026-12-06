use crate::context::ElementContext;
use vnu_core::VNuMessage;

/// The microdata attribute checks of one start tag; [`super::microdata_items`]
/// checks the items and their properties at the end of the document.
pub fn validate_microdata(tag: &ElementContext, msgs: &mut Vec<VNuMessage>) {
    if tag.has_attr("itemref") && !tag.has_attr("itemscope") {
        msgs.push(VNuMessage::error(
            "The “itemref” attribute must not be specified on elements that do not have an “itemscope” attribute specified.",
            tag.line,
            tag.col,
        ));
    }

    if tag.has_attr("itemtype") && !tag.has_attr("itemscope") {
        msgs.push(VNuMessage::error(
            "The “itemtype” attribute must not be specified on elements that do not have an “itemscope” attribute specified.",
            tag.line,
            tag.col,
        ));
    }

    if tag.has_attr("itemid") && (!tag.has_attr("itemscope") || !tag.has_attr("itemtype")) {
        msgs.push(VNuMessage::error(
            "The “itemid” attribute must not be specified on elements that do not have both an “itemscope” attribute and an “itemtype” attribute specified.",
            tag.line,
            tag.col,
        ));
    }
}
