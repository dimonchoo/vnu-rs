pub mod microdata;
pub use crate::schema::relaxng::datatypes::media_query;
pub mod time_text;
pub mod tokens;
pub mod usemap;

use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use crate::schema::relaxng::messages::vnu_bad_attr_value_text;
use media_query::media_query_list_error;
use microdata::validate_microdata;
use usemap::validate_usemap;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct DatatypesRule {
    autofocus_scoping_roots: std::collections::HashSet<usize>,
    pending_usemap_checks: Vec<(String, usize, usize)>,
    defined_map_names: std::collections::HashSet<String>,
    pending_itemref_checks: Vec<(String, usize, usize)>,
    all_itemref_ids: std::collections::HashSet<String>,
    pending_itemprop_checks: Vec<(usize, usize, Option<String>)>,
}

impl Rule for DatatypesRule {
    fn name(&self) -> &'static str {
        "datatypes"
    }

    fn reset(&mut self) {
        self.autofocus_scoping_roots.clear();
        self.pending_usemap_checks.clear();
        self.defined_map_names.clear();
        self.pending_itemref_checks.clear();
        self.all_itemref_ids.clear();
        self.pending_itemprop_checks.clear();
    }

    fn on_finish(&mut self, ctx: &ValidationContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        for (name, line, col) in &self.pending_usemap_checks {
            if !self.defined_map_names.contains(name) {
                msgs.push(VNuMessage::error(
                    format!(
                        "The hash-name reference in attribute “usemap” referred to “{}”, but there is no “map” element with a “name” attribute with that value.",
                        name
                    ),
                    *line,
                    *col,
                ));
            }
        }
        for (id, line, col) in &self.pending_itemref_checks {
            if !ctx.id_to_tag.contains_key(id) {
                msgs.push(VNuMessage::error(
                    format!(
                        "The “itemref” attribute referenced “{}”, but there is no element with an “id” attribute with that value.",
                        id
                    ),
                    *line,
                    *col,
                ));
            }
        }
        for (line, col, id_opt) in &self.pending_itemprop_checks {
            let referenced = id_opt
                .as_ref()
                .is_some_and(|id| self.all_itemref_ids.contains(id));
            if !referenced {
                msgs.push(VNuMessage::error(
                    "The “itemprop” attribute was specified, but the element is not a property of any item.",
                    *line,
                    *col,
                ));
            }
        }
        msgs
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let el = tag.name.to_ascii_lowercase();

        // Java's microdata and usemap checkers see `template` contents; the
        // schema and `Assertions` do not.
        if ctx.in_template_contents() {
            validate_usemap(
                tag,
                &el,
                &mut self.pending_usemap_checks,
                &mut self.defined_map_names,
            );
            validate_microdata(
                ctx,
                tag,
                &mut self.all_itemref_ids,
                &mut self.pending_itemref_checks,
                &mut self.pending_itemprop_checks,
                &mut msgs,
            );
            return msgs;
        }

        // autofocus
        if tag.has_attr("autofocus") {
            let root_id = ctx
                .open_elements
                .iter()
                .rev()
                .find_map(|e| {
                    if e.name.eq_ignore_ascii_case("dialog") || e.has_attr("popover") {
                        Some(e.byte_offset)
                    } else {
                        None
                    }
                })
                .unwrap_or(0);

            if !self.autofocus_scoping_roots.insert(root_id) {
                msgs.push(VNuMessage::error(
                    "There must not be two elements with the same \"nearest ancestor autofocus scoping root element\" that both have the “autofocus” attribute specified.",
                    tag.line,
                    tag.col,
                ));
            }
        }

        // headingoffset
        if let Some(ho) = tag.get_attr("headingoffset") {
            let n = ho.trim().parse::<i64>();
            if !matches!(n, Ok(0..=8)) {
                msgs.push(VNuMessage::error(
                    "The value of the “headingoffset” attribute must be a number between “0” and “8”.",
                    tag.line,
                    tag.col,
                ));
            }
        }

        // track non-empty label
        if el == "track" {
            if let Some(label) = tag.get_attr("label") {
                if label.trim().is_empty() {
                    msgs.push(VNuMessage::error(
                        "Attribute “label” for element “track” must have non-empty value.",
                        tag.line,
                        tag.col,
                    ));
                }
            }
        }

        for (attr_name, _) in tag.attrs.iter() {
            if attr_name == "data-" {
                msgs.push(VNuMessage::error(
                    format!(
                        "Attribute “data-” not allowed on element “{}” at this point.",
                        el
                    ),
                    tag.line,
                    tag.col,
                ));
            } else if attr_name.starts_with("data-") && ctx.is_xhtml {
                if attr_name.chars().any(|c| c.is_ascii_uppercase()) {
                    msgs.push(VNuMessage::error(
                        "“data-*” attributes must not have characters from the range “A”…“Z” in the name.",
                        tag.line,
                        tag.col,
                    ));
                }
            }
            if el == "div" && attr_name == "name" {
                msgs.push(VNuMessage::error(
                    "Attribute “name” not allowed on element “div” at this point.",
                    tag.line,
                    tag.col,
                ));
            }
        }

        validate_usemap(
            tag,
            &el,
            &mut self.pending_usemap_checks,
            &mut self.defined_map_names,
        );

        validate_microdata(
            ctx,
            tag,
            &mut self.all_itemref_ids,
            &mut self.pending_itemref_checks,
            &mut self.pending_itemprop_checks,
            &mut msgs,
        );

        // map id and name consistency
        if el == "map" {
            if let (Some(id), Some(name)) = (tag.get_attr("id"), tag.get_attr("name")) {
                if id != name {
                    msgs.push(VNuMessage::error(
                        "The “id” attribute on a “map” element must have an the same value as the “name” attribute.",
                        tag.line,
                        tag.col,
                    ));
                }
            }
        }

        // Media query list on media attribute
        if let Some(m) = tag.get_attr("media") {
            if let Some(detail) = media_query_list_error(m).filter(|_| {
                matches!(el.as_str(), "link" | "style" | "source")
                    || (el == "meta" && tag.has_attr("name"))
            }) {
                msgs.push(VNuMessage::error(
                    vnu_bad_attr_value_text(
                        &ctx.element_phrase(&el, tag.ns, false),
                        "media",
                        m,
                        &detail,
                    ),
                    tag.line,
                    tag.col,
                ));
            }
        }

        msgs
    }
}
