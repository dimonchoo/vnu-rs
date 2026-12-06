use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use std::collections::HashSet;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct DuplicateIdRule {
    seen: HashSet<String>,
}

impl Rule for DuplicateIdRule {
    fn skips_template_contents(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "duplicate-id"
    }

    fn reset(&mut self) {
        self.seen.clear();
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        // HTML documents get this check from the tree builder, like nu htmlparser,
        // and XML documents from v.Nu's IdFilter.
        if (ctx.mode == crate::context::DocumentMode::Html && !ctx.is_xhtml) || ctx.xml_schema {
            return vec![];
        }
        if let Some(id) = tag.get_attr("id") {
            if !id.trim().is_empty() && !self.seen.insert(id.to_string()) {
                return vec![VNuMessage::error(
                    format!("Duplicate ID “{}”.", id),
                    tag.line,
                    tag.col,
                )];
            }
        }
        vec![]
    }
}
