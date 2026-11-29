//! "aria-activedescendant" that refers to no descendant (Assertions.java
//! `openActiveDescendants` and `activeDescendantsWithAriaControls`).

use super::id_roles::AriaIdState;
use super::implicit_role::element_role;
use crate::context::{ElementContext, ValidationContext};
use std::collections::HashSet;
use vnu_core::VNuMessage;

const ACTIVE_DESCENDANT_WARNING: &str = "Attribute “aria-activedescendant” value should either refer to a descendant element, or be accompanied by attribute “aria-owns” — or, on an element whose role is “combobox”, “searchbox”, or “textbox”, refer to a descendant of an element that supports “aria-activedescendant” and that attribute “aria-controls” refers to.";

/// Roles that support "aria-activedescendant".
const ROLES_SUPPORTING_ACTIVE_DESCENDANT: &[&str] = &[
    "application",
    "combobox",
    "grid",
    "group",
    "listbox",
    "menu",
    "menubar",
    "radiogroup",
    "row",
    "searchbox",
    "spinbutton",
    "tablist",
    "textbox",
    "toolbar",
    "tree",
    "treegrid",
];

/// An element with "aria-activedescendant" whose target hasn't been seen
/// among its descendants yet.
struct OpenActiveDescendant {
    /// The element's index in the stack of open elements.
    depth: usize,
    target: String,
    /// The "aria-controls" value, if the element's role lets the target be
    /// a descendant of an element that it refers to instead.
    controls: Option<String>,
    line: usize,
    col: usize,
}

#[derive(Default)]
pub struct ActiveDescendantState {
    open: Vec<OpenActiveDescendant>,
    /// (target, controls, line, col), checked at the end of the document.
    with_controls: Vec<(String, String, usize, usize)>,
}

impl ActiveDescendantState {
    pub fn on_start_tag(
        &mut self,
        ctx: &ValidationContext,
        tag: &ElementContext,
        is_html: bool,
        msgs: &mut Vec<VNuMessage>,
    ) {
        let depth = ctx.open_elements.len();
        // Elements closed without an end-tag event (outside the tree
        // builder) ended before this one.
        while self.open.last().is_some_and(|o| o.depth >= depth) {
            let open = self.open.pop().unwrap();
            self.close(open, msgs);
        }
        if let Some(id) = tag.get_attr("id").filter(|id| !id.is_empty()) {
            self.open.retain(|o| o.target != id);
        }
        let Some(target) = tag
            .get_attr("aria-activedescendant")
            .filter(|v| !v.is_empty())
        else {
            return;
        };
        // An HTML element's "aria-owns" can make the target its child.
        if is_html && tag.get_attr("aria-owns").is_some_and(|v| !v.is_empty()) {
            return;
        }
        let role = element_role(tag, is_html, &ctx.open_elements, None);
        let controls = tag
            .get_attr("aria-controls")
            .filter(|c| !c.trim().is_empty())
            .filter(|_| {
                role.as_deref()
                    .is_none_or(|r| matches!(r, "combobox" | "searchbox" | "textbox"))
            })
            .map(str::to_string);
        self.open.push(OpenActiveDescendant {
            depth,
            target: target.to_string(),
            controls,
            line: tag.line,
            col: tag.col,
        });
    }

    /// Handles the end of the element on top of the stack.
    pub fn on_end_tag(&mut self, ctx: &ValidationContext, msgs: &mut Vec<VNuMessage>) {
        let Some(depth) = ctx.open_elements.len().checked_sub(1) else {
            return;
        };
        while self.open.last().is_some_and(|o| o.depth >= depth) {
            let open = self.open.pop().unwrap();
            self.close(open, msgs);
        }
    }

    fn close(&mut self, open: OpenActiveDescendant, msgs: &mut Vec<VNuMessage>) {
        match open.controls {
            // The aria-controls target can come later in the document.
            Some(controls) => self
                .with_controls
                .push((open.target, controls, open.line, open.col)),
            None => msgs.push(VNuMessage::warning(
                ACTIVE_DESCENDANT_WARNING,
                open.line,
                open.col,
            )),
        }
    }

    /// Warns unless the target is a descendant of an element that
    /// "aria-controls" refers to and whose role supports
    /// "aria-activedescendant".
    pub fn on_finish(&mut self, ids: &AriaIdState, msgs: &mut Vec<VNuMessage>) {
        while let Some(open) = self.open.pop() {
            self.close(open, msgs);
        }
        for (target, controls, line, col) in &self.with_controls {
            let controlled: HashSet<&str> = controls.split_ascii_whitespace().collect();
            let mut found = false;
            let mut id = ids.id_parents.get(target).cloned().flatten();
            while let Some(current) = id {
                let role = ids.id_roles.get(&current);
                if controlled.contains(current.as_str())
                    && role.is_none_or(|r| ROLES_SUPPORTING_ACTIVE_DESCENDANT.contains(&r.as_str()))
                {
                    found = true;
                    break;
                }
                id = ids.id_parents.get(&current).cloned().flatten();
            }
            if !found {
                msgs.push(VNuMessage::warning(ACTIVE_DESCENDANT_WARNING, *line, *col));
            }
        }
    }
}
