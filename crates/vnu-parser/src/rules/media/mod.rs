pub mod picture_context;
pub mod srcset_sizes;

use self::picture_context::{PictureState, handle_picture_child, handle_picture_open};
use self::srcset_sizes::{SiblingSource, validate_media_attributes};
use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use crate::schema::relaxng::messages::text_not_allowed_text;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct MediaRule {
    picture_stack: Vec<PictureState>,
    /// `Assertions.siblingSources`: cleared only at a `picture` end tag.
    sibling_sources: Vec<SiblingSource>,
}

impl Rule for MediaRule {
    fn skips_template_contents(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "media"
    }

    fn reset(&mut self) {
        self.picture_stack.clear();
        self.sibling_sources.clear();
    }

    fn handles_character_tokens(&self) -> bool {
        true
    }

    fn interested_in_characters(&self, ctx: &ValidationContext) -> bool {
        ctx.open_elements
            .last()
            .is_some_and(|top| top.name.eq_ignore_ascii_case("picture"))
    }

    fn on_characters(
        &mut self,
        ctx: &ValidationContext,
        text: &str,
        line: usize,
        col: usize,
    ) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        if !text.trim().is_empty() {
            msgs.push(VNuMessage::error(
                text_not_allowed_text(&ctx.current_element_phrase("picture", false)),
                line,
                col,
            ));
        }
        msgs
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let el = tag.name.to_ascii_lowercase();

        let is_in_picture = ctx
            .open_elements
            .last()
            .map(|e| e.name.eq_ignore_ascii_case("picture"))
            .unwrap_or(false);

        let is_in_video_or_audio = ctx
            .open_elements
            .last()
            .map(|e| e.name.eq_ignore_ascii_case("video") || e.name.eq_ignore_ascii_case("audio"))
            .unwrap_or(false);

        validate_media_attributes(
            ctx,
            tag,
            &el,
            is_in_picture,
            is_in_video_or_audio,
            &mut self.sibling_sources,
            &mut msgs,
        );
        if is_in_picture && el == "source" {
            self.sibling_sources.push(SiblingSource::new(tag));
        }

        // Img constraints
        if el == "img" {
            if tag.has_attr("type") {
                msgs.push(VNuMessage::error(
                    "Attribute “type” not allowed on element “img” at this point.",
                    tag.line,
                    tag.col,
                ));
            }
            if !tag.has_attr("src") && !tag.has_attr("srcset") {
                msgs.push(VNuMessage::error(
                    "Element “img” is missing one or more of the following attributes: “src”, “srcset”.",
                    tag.line,
                    tag.col,
                ));
            }
        }

        // Picture element opening
        if el == "picture" {
            let state = handle_picture_open(ctx, tag, &mut msgs);
            self.picture_stack.push(state);
            return msgs;
        }

        // Children of picture
        if is_in_picture {
            if let Some(state) = self.picture_stack.last_mut() {
                handle_picture_child(state, tag, &el, &mut msgs);
            }
        }

        msgs
    }

    fn on_end_tag(
        &mut self,
        ctx: &ValidationContext,
        name: &str,
        line: usize,
        col: usize,
    ) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        if name.eq_ignore_ascii_case("picture") {
            self.sibling_sources.clear();
            if let Some(state) = self.picture_stack.pop() {
                if !state.seen_img {
                    msgs.push(VNuMessage::error(
                        format!(
                            "{} is missing a required instance of child element “img”.",
                            ctx.current_element_phrase("picture", true)
                        ),
                        line,
                        col,
                    ));
                }
            }
        }
        msgs
    }
}
