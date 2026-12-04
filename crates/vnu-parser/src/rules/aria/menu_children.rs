//! Allowed accessibility children of "role=menu" and "role=menubar"
//! (Assertions.java `MENU_CHILD_ROLES`).

use super::id_roles::AriaIdState;
use super::implicit_role::{element_role, is_html_ancestor, stack_first_role};
use crate::context::{ElementContext, ValidationContext};
use std::collections::HashSet;
use vnu_core::VNuMessage;

const MENU_CHILD_ERROR: &str = "An element that is a child of an element with “role=menu” or “role=menubar” must have “role=group”, “role=menuitem”, “role=menuitemcheckbox”, “role=menuitemradio”, or “role=separator”.";

const MENU_CHILD_ROLES: &[&str] = &[
    "group",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "separator",
];

/// Roles whose children are accessibility children of their nearest
/// ancestor with some other role.
fn is_transparent(role: &str) -> bool {
    matches!(role, "generic" | "none" | "presentation")
}

fn is_menu_role(role: &str) -> bool {
    matches!(role, "menu" | "menubar")
}

fn is_hidden(tag: &ElementContext) -> bool {
    tag.has_attr("hidden")
        || tag
            .get_attr("aria-hidden")
            .is_some_and(|v| v.trim() == "true")
}

#[derive(Default)]
pub struct MenuChildState {
    /// Disallowed menu children with an id, which "aria-owns" could make
    /// children of some other element: (id, line, col).
    disallowed_with_ids: Vec<(String, usize, usize)>,
}

impl MenuChildState {
    /// Checks `tag` (not yet pushed) against its nearest ancestor with a
    /// role that isn't transparent. An "li" element is left to the "li"
    /// checks.
    pub fn on_start_tag(
        &mut self,
        ctx: &ValidationContext,
        tag: &ElementContext,
        is_html: bool,
        msgs: &mut Vec<VNuMessage>,
    ) {
        if tag.name == "li" || is_hidden(tag) {
            return;
        }
        let Some(child_role) = element_role(tag, is_html, &ctx.open_elements, ctx.parent()) else {
            return;
        };
        if is_transparent(&child_role) || MENU_CHILD_ROLES.contains(&child_role.as_str()) {
            return;
        }
        let ancestors = &ctx.open_elements;
        let mut role_parent = None;
        for i in (0..ancestors.len()).rev() {
            if is_hidden(&ancestors[i]) {
                return;
            }
            // Only an ancestor with a role can be the parent: the namespace walk waits for one.
            if role_parent.is_none() {
                role_parent = stack_first_role(&ancestors[i])
                    .filter(|r| !is_transparent(r) && is_html_ancestor(ancestors, i));
            }
        }
        if !role_parent.as_deref().is_some_and(is_menu_role) {
            return;
        }
        match tag.get_attr("id").filter(|id| !id.is_empty()) {
            Some(id) => self
                .disallowed_with_ids
                .push((id.to_string(), tag.line, tag.col)),
            None => msgs.push(VNuMessage::error(MENU_CHILD_ERROR, tag.line, tag.col)),
        }
    }

    pub fn on_finish(&self, ids: &AriaIdState, msgs: &mut Vec<VNuMessage>) {
        // Disallowed children that "aria-owns" doesn't make children of an
        // element that isn't a menu.
        let mut reported = HashSet::new();
        for (id, line, col) in &self.disallowed_with_ids {
            let owner = ids.owner_roles.get(id);
            if owner.is_none_or(|role| role.as_deref().is_some_and(is_menu_role)) {
                msgs.push(VNuMessage::error(MENU_CHILD_ERROR, *line, *col));
                reported.insert(id.as_str());
            }
        }
        // Elements with disallowed roles that "aria-owns" on a menu makes
        // children of it.
        for id in &ids.owned_ids {
            let owner_is_menu = ids.owner_roles[id].as_deref().is_some_and(is_menu_role);
            let Some(role) = ids.id_roles.get(id) else {
                continue;
            };
            if owner_is_menu
                && !reported.contains(id.as_str())
                && !is_transparent(role)
                && !MENU_CHILD_ROLES.contains(&role.as_str())
            {
                if let Some(&(line, col)) = ids.id_locations.get(id) {
                    msgs.push(VNuMessage::error(MENU_CHILD_ERROR, line, col));
                }
            }
        }
    }
}
