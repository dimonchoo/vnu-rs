use crate::context::{ElementContext, ValidationContext};
use vnu_core::VNuMessage;

pub trait Rule: Send + Sync {
    fn name(&self) -> &'static str;

    fn reset(&mut self) {}

    fn on_doctype(
        &mut self,
        _ctx: &ValidationContext,
        _name: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        vec![]
    }

    fn on_start_tag(&mut self, _ctx: &ValidationContext, _tag: &ElementContext) -> Vec<VNuMessage> {
        vec![]
    }

    fn interested_in_start_tag(&self, _tag: &ElementContext) -> bool {
        true
    }

    fn on_end_tag(
        &mut self,
        _ctx: &ValidationContext,
        _name: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        vec![]
    }

    fn on_stray_end_tag(
        &mut self,
        _ctx: &ValidationContext,
        _name: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        vec![]
    }

    fn handles_stray_end_tags(&self) -> bool {
        false
    }

    fn on_characters(
        &mut self,
        _ctx: &ValidationContext,
        _text: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        vec![]
    }

    fn handles_character_tokens(&self) -> bool {
        false
    }

    fn interested_in_characters(&self, _ctx: &ValidationContext) -> bool {
        false
    }

    /// Called where Java's tokenizer would end a `characters()` chunk (at `<`
    /// or `&`); html5ever splits text more finely.
    fn end_text_chunk(&mut self) -> Vec<VNuMessage> {
        vec![]
    }

    fn on_finish(&mut self, _ctx: &ValidationContext) -> Vec<VNuMessage> {
        vec![]
    }

    /// True for checks of Java's main schema and `Assertions`, which drop the
    /// descendants of `template` (the `template` element itself is checked):
    /// dispatch then does not call the rule while
    /// `ValidationContext::in_template_contents()` holds. A rule that mixes
    /// these checks with ones of Java's other checkers (microdata, usemap,
    /// heading hierarchy, speculation rules), which see `template` contents,
    /// keeps `false` and asks `ctx.in_template_contents()` for the skipped part.
    fn skips_template_contents(&self) -> bool {
        false
    }

    /// Whether dispatch leaves this rule out of the current event;
    /// `in_template_contents` is `ValidationContext::in_template_contents()`,
    /// computed once per event.
    fn skipped_in(&self, in_template_contents: bool) -> bool {
        in_template_contents && self.skips_template_contents()
    }
}
