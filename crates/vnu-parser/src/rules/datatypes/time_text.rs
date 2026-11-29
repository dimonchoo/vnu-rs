//! The `time` part of v.Nu's `TextContentChecker`: the text of a `time` element
//! without a `datetime` attribute must be a valid `TimeDatetime`.

use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use crate::schema::relaxng::datatypes::text_content_datatype_error;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct TimeTextRule {
    /// One entry per open `time` element: its text when it has no `datetime`.
    open: Vec<Option<String>>,
}

impl Rule for TimeTextRule {
    fn name(&self) -> &'static str {
        "time-text"
    }

    fn reset(&mut self) {
        self.open.clear();
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        if tag.name == "time" && !ctx.is_descendant_of("svg") && !ctx.is_descendant_of("math") {
            self.open
                .push((!tag.has_attr("datetime")).then(String::new));
        }
        vec![]
    }

    fn on_end_tag(
        &mut self,
        _ctx: &ValidationContext,
        name: &str,
        line: usize,
        col: usize,
    ) -> Vec<VNuMessage> {
        if name != "time" {
            return vec![];
        }
        match self.open.pop().flatten() {
            Some(text) => text_content_datatype_error(name, &text, line, col)
                .into_iter()
                .collect(),
            None => vec![],
        }
    }

    fn handles_character_tokens(&self) -> bool {
        true
    }

    fn interested_in_characters(&self, _ctx: &ValidationContext) -> bool {
        self.open.iter().any(Option::is_some)
    }

    fn on_characters(
        &mut self,
        _ctx: &ValidationContext,
        text: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        for buf in self.open.iter_mut().flatten() {
            buf.push_str(text);
        }
        vec![]
    }
}
