//! What Assertions.java records about ids for its end-of-document ARIA checks:
//! `idRoles`, `idParents`, `ariaOwnerRoles` and the locations in `allIds`.

use super::implicit_role::element_role;
use crate::context::{ElementContext, ValidationContext};
use std::collections::HashMap;

#[derive(Default)]
pub struct AriaIdState {
    /// Each id's element role, for the first element with that id whose
    /// role is known.
    pub id_roles: HashMap<String, String>,
    /// Each id's nearest ancestor id, for the first element with that id.
    pub id_parents: HashMap<String, Option<String>>,
    /// Each id named by "aria-owns", with the role of the first element
    /// whose "aria-owns" names it.
    pub owner_roles: HashMap<String, Option<String>>,
    /// The keys of `owner_roles` in insertion order.
    pub owned_ids: Vec<String>,
    /// The location of the last element with each id.
    pub id_locations: HashMap<String, (usize, usize)>,
}

impl AriaIdState {
    /// Records `tag` (not yet pushed onto the stack).
    pub fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext, is_html: bool) {
        let id = tag.get_attr("id").filter(|id| !id.is_empty());
        let owns = tag.get_attr("aria-owns").filter(|v| !v.is_empty());
        if id.is_none() && owns.is_none() {
            return;
        }
        let role = element_role(tag, is_html, &ctx.open_elements, ctx.parent());
        if let Some(owns) = owns {
            for owned in owns.split_ascii_whitespace() {
                if !self.owner_roles.contains_key(owned) {
                    self.owner_roles.insert(owned.to_string(), role.clone());
                    self.owned_ids.push(owned.to_string());
                }
            }
        }
        if let Some(id) = id {
            self.id_locations
                .insert(id.to_string(), (tag.line, tag.col));
            let parent_id = ctx
                .open_elements
                .iter()
                .rev()
                .find_map(|a| a.get_attr("id").filter(|id| !id.is_empty()))
                .map(str::to_string);
            self.id_parents.entry(id.to_string()).or_insert(parent_id);
            if let Some(role) = role {
                self.id_roles.entry(id.to_string()).or_insert(role);
            }
        }
    }
}
