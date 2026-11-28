//! Required owner roles (Assertions.java `REQUIRED_ROLE_ANCESTOR_BY_DESCENDANT`,
//! `needsAriaOwner` and `ariaOwnsIdsByRole`).

use super::implicit_role::{element_role, first_role_token, is_html_position};
use crate::context::{ElementContext, ValidationContext};
use std::collections::{HashMap, HashSet};
use vnu_core::VNuMessage;

/// The owner roles each role requires, in Java HashSet iteration order.
fn required_owner_roles(role: &str) -> Option<&'static [&'static str]> {
    Some(match role {
        "option" => &["listbox"],
        "menuitem" | "menuitemcheckbox" => &["menubar", "menu"],
        "menuitemradio" => &["menubar", "menu", "group"],
        "tab" => &["tablist"],
        "treeitem" => &["tree", "group"],
        "listitem" => &["list", "group"],
        "cell" | "gridcell" | "columnheader" | "rowheader" => &["row"],
        "row" => &["treegrid", "grid", "rowgroup", "table"],
        "rowgroup" => &["treegrid", "grid", "table"],
        _ => return None,
    })
}

/// The older implicit role map the owner check matches ancestors by name with
/// (Assertions.java `ELEMENTS_WITH_IMPLICIT_ROLE` and
/// `ELEMENTS_WITH_IMPLICIT_ROLES`).
fn name_has_implicit_role(name: &str, role: &str) -> bool {
    let implicit = match name {
        "article" => "article",
        "aside" => "complementary",
        "body" => "document",
        "button" | "summary" => "button",
        "datalist" => "listbox",
        "dd" => "definition",
        "details" | "fieldset" => "group",
        "dialog" => "dialog",
        "dfn" | "dt" => "term",
        "figure" => "figure",
        "form" => "form",
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "heading",
        "hr" => "separator",
        "img" => "img",
        "li" => "listitem",
        "link" => "link",
        "main" => "main",
        "nav" => "navigation",
        "ol" | "ul" => "list",
        "output" => "status",
        "progress" => "progressbar",
        "section" => "region",
        "s" => "deletion",
        "table" => "table",
        "tbody" | "tfoot" | "thead" => "rowgroup",
        "textarea" => "textbox",
        "td" => "cell",
        "tr" => "row",
        "th" => return matches!(role, "columnheader" | "rowheader"),
        _ => return false,
    };
    implicit == role
}

fn render_role_set(roles: &[&str]) -> String {
    let mut out = String::new();
    for (i, role) in roles.iter().enumerate() {
        out.push('“');
        out.push_str(role);
        out.push('”');
        if i + 2 < roles.len() {
            out.push_str(", ");
        } else if i + 2 == roles.len() {
            out.push_str(", or ");
        }
    }
    out
}

fn contained_in_or_owned_by(role: &str, roles: &[&str], line: usize, col: usize) -> VNuMessage {
    VNuMessage::error(
        format!(
            "An element with “role={role}” must be contained in, or owned by, an element with the “role” value {}.",
            render_role_set(roles)
        ),
        line,
        col,
    )
}

#[derive(Default)]
pub struct AriaOwnerState {
    /// Ids named by "aria-owns", keyed by the owning element's role.
    owns_by_role: HashMap<String, HashSet<String>>,
    /// Elements with an id that lack a required owner ancestor:
    /// (id, role, line, col).
    needs_owner: Vec<(String, String, usize, usize)>,
}

impl AriaOwnerState {
    /// Checks that `tag` (not yet pushed) has an ancestor with the owner role
    /// its role requires, and records what its "aria-owns" names.
    pub fn on_start_tag(
        &mut self,
        ctx: &ValidationContext,
        tag: &ElementContext,
        is_html: bool,
        msgs: &mut Vec<VNuMessage>,
    ) {
        let first_role = first_role_token(tag);
        if let Some((role, owners)) = first_role
            .as_deref()
            .and_then(|r| required_owner_roles(r).map(|o| (r, o)))
        {
            let parent_presentation = ctx
                .parent()
                .is_some_and(|p| p.get_attr("role") == Some("presentation"));
            if !parent_presentation
                && !matches!(tag.name.as_str(), "tbody" | "tfoot" | "thead")
                && !self.has_owner_ancestor(&ctx.open_elements, owners)
            {
                match tag.get_attr("id").filter(|id| !id.is_empty()) {
                    Some(id) => {
                        self.needs_owner
                            .push((id.to_string(), role.to_string(), tag.line, tag.col))
                    }
                    None => msgs.push(contained_in_or_owned_by(role, owners, tag.line, tag.col)),
                }
            }
        }

        if let Some(owns) = tag.get_attr("aria-owns").filter(|v| !v.is_empty()) {
            let owner_role =
                element_role(tag, is_html, &ctx.open_elements, ctx.parent()).or(first_role);
            if let Some(owner_role) = owner_role {
                self.owns_by_role
                    .entry(owner_role)
                    .or_default()
                    .extend(owns.split_ascii_whitespace().map(str::to_string));
            }
        }
    }

    fn has_owner_ancestor(&self, ancestors: &[ElementContext], owners: &[&str]) -> bool {
        owners.iter().any(|&owner| {
            ancestors.iter().enumerate().any(|(i, a)| {
                if first_role_token(a).as_deref() == Some(owner) {
                    return true;
                }
                // Java keeps no name on the stack for a non-HTML element.
                let html =
                    !matches!(a.name.as_str(), "svg" | "math") && is_html_position(&ancestors[..i]);
                html && name_has_implicit_role(&a.name, owner)
            })
        })
    }

    /// Reports the elements that neither have an owner ancestor nor are
    /// owned through "aria-owns" by an element with a required owner role.
    pub fn on_finish(&self, msgs: &mut Vec<VNuMessage>) {
        for (id, role, line, col) in &self.needs_owner {
            let owners = required_owner_roles(role).unwrap_or(&[]);
            let owned = owners.iter().any(|&owner| {
                self.owns_by_role
                    .get(owner)
                    .is_some_and(|ids| ids.contains(id))
            });
            if !owned {
                msgs.push(contained_in_or_owned_by(role, owners, *line, *col));
            }
        }
    }
}
