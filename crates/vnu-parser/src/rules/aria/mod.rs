pub mod activedescendant;
pub mod attributes_validation;
pub mod context_roles;
pub mod deprecated_attributes;
pub mod id_roles;
pub mod implicit_role;
pub mod implicit_state;
pub mod landmarks;
pub mod menu_children;
pub mod misc_patterns;
pub mod naming;
pub mod owners;
pub mod presentational;
pub mod prohibited;
pub mod redundant;
pub mod roles;
pub mod roles_validation;
pub mod summary;
pub mod tabs;

use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use activedescendant::ActiveDescendantState;
use attributes_validation::{
    role_tokens, validate_aria_hidden, validate_attributes, validate_descendant_constraints,
    validate_interactive_ancestor_roles, validate_naming_rules, validate_native_semantics,
};
use deprecated_attributes::validate_deprecated_attributes;
use id_roles::AriaIdState;
use implicit_role::is_html_element;
use implicit_state::validate_implicit_state;
use menu_children::MenuChildState;
use misc_patterns::{AriaMiscState, validate_misc_aria_patterns};
use owners::AriaOwnerState;
use roles_validation::validate_roles;
use summary::{SummaryState, validate_details_summary};
use tabs::TabState;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct AriaRule {
    pending_activedescendants: Vec<(String, usize, usize)>,
    misc_state: AriaMiscState,
    owner_state: AriaOwnerState,
    menu_state: MenuChildState,
    id_state: AriaIdState,
    active_descendant_state: ActiveDescendantState,
    tab_state: TabState,
    summary_state: SummaryState,
}

impl Rule for AriaRule {
    fn skips_template_contents(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "aria"
    }

    fn reset(&mut self) {
        self.pending_activedescendants.clear();
        self.misc_state = AriaMiscState::default();
        self.owner_state = AriaOwnerState::default();
        self.menu_state = MenuChildState::default();
        self.id_state = AriaIdState::default();
        self.active_descendant_state = ActiveDescendantState::default();
        self.tab_state = TabState::default();
        self.summary_state = SummaryState::default();
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let elem_name = &tag.name;

        // Java checks each whitespace-separated token of the value.
        if let Some(value) = tag.get_attr("aria-activedescendant") {
            for target_id in value.split_ascii_whitespace() {
                self.pending_activedescendants
                    .push((target_id.to_string(), tag.line, tag.col));
            }
        }

        validate_roles(tag, elem_name, &mut msgs);
        validate_descendant_constraints(ctx, tag, &mut msgs);
        let is_html = is_html_element(ctx, tag);
        if is_html {
            validate_interactive_ancestor_roles(ctx, tag, &mut msgs);
        }
        validate_naming_rules(tag, elem_name, &mut msgs);
        validate_attributes(tag, elem_name, &mut msgs);
        validate_misc_aria_patterns(ctx, tag, elem_name, &mut self.misc_state, &mut msgs);
        if is_html {
            validate_aria_hidden(tag, &mut msgs);
            validate_native_semantics(tag, &mut msgs);
            validate_deprecated_attributes(ctx, tag, &mut msgs);
            validate_implicit_state(tag, &mut msgs);
            self.tab_state
                .on_start_tag(tag, &role_tokens(tag).unwrap_or_default());
            if self.summary_state.is_details_summary(ctx, tag) {
                validate_details_summary(tag, &mut msgs);
            }
        }
        self.owner_state.on_start_tag(ctx, tag, is_html, &mut msgs);
        self.menu_state.on_start_tag(ctx, tag, is_html, &mut msgs);
        self.id_state.on_start_tag(ctx, tag, is_html);
        self.active_descendant_state
            .on_start_tag(ctx, tag, is_html, &mut msgs);

        msgs
    }

    fn on_end_tag(
        &mut self,
        ctx: &ValidationContext,
        _name: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        self.active_descendant_state.on_end_tag(ctx, &mut msgs);
        msgs
    }

    fn on_finish(&mut self, ctx: &ValidationContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        for (id_ref, line, col) in &self.pending_activedescendants {
            if !ctx.assertion_ids.contains_key(id_ref) {
                msgs.push(VNuMessage::error(
                    format!(
                        "The “aria-activedescendant” attribute references “{}”, which is not the ID of any element in this document.",
                        id_ref
                    ),
                    *line,
                    *col,
                ));
            }
        }
        self.menu_state.on_finish(&self.id_state, &mut msgs);
        self.active_descendant_state
            .on_finish(&self.id_state, &mut msgs);
        self.owner_state.on_finish(&mut msgs);
        self.tab_state.on_finish(&mut msgs);
        msgs
    }
}
