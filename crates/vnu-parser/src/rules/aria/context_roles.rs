use crate::context::{ElementContext, ValidationContext};
use vnu_core::VNuMessage;

pub fn validate_context_roles(
    ctx: &ValidationContext,
    tag: &ElementContext,
    elem_name: &str,
    roles: &[&str],
    msgs: &mut Vec<VNuMessage>,
) {
    let role = tag.get_attr("role").unwrap_or("");

    // li roles, like Java's Assertions: checked against the explicit roles of
    // all ancestors.
    if elem_name.eq_ignore_ascii_case("li") && !role.is_empty() {
        let has = |name: &str| roles.iter().any(|r| r.eq_ignore_ascii_case(name));
        let any_ancestor_role = ctx
            .open_elements
            .iter()
            .any(|e| e.get_attr("role").is_some_and(|r| !r.trim().is_empty()));
        if (!any_ancestor_role || ctx.has_ancestor_role("list")) && !has("listitem") {
            msgs.push(VNuMessage::error(
                "An “li” element that is a descendant of a “ul”, “ol”, or “menu” element with no explicit “role” value, or a descendant of a “role=list” element, must not have any “role” value other than “listitem”.",
                tag.line,
                tag.col,
            ));
        }
        if !has("none") && !has("presentation") && !has("generic") {
            if ctx.has_ancestor_role("tablist") && !has("tab") {
                msgs.push(VNuMessage::error(
                    "An “li” element that is a descendant of a “role=tablist” element must not have any “role” value other than “tab”.",
                    tag.line,
                    tag.col,
                ));
            }
            if ctx.has_ancestor_role("tree") && !has("treeitem") {
                msgs.push(VNuMessage::error(
                    "An “li” element that is a descendant of a “role=tree” element must not have any “role” value other than “treeitem”.",
                    tag.line,
                    tag.col,
                ));
            }
            if (ctx.has_ancestor_role("listbox") || ctx.has_ancestor_role("list"))
                && !has("group")
                && !has("option")
            {
                msgs.push(VNuMessage::error(
                    "An “li” element that is a descendant of a “role=listbox” element or “role=list” element must not have any “role” value other than “group” or “option”.",
                    tag.line,
                    tag.col,
                ));
            }
            const MENU_DESCENDANT_ROLES: &[&str] = &[
                "group",
                "menuitem",
                "menuitemcheckbox",
                "menuitemradio",
                "separator",
            ];
            if (ctx.has_ancestor_role("menu") || ctx.has_ancestor_role("menubar"))
                && !MENU_DESCENDANT_ROLES.iter().any(|r| has(r))
            {
                msgs.push(VNuMessage::error(
                    "An “li” element that is a descendant of a “role=menu” element or “role=menubar” element must not have any “role” value other than “group”, “menuitem”, “menuitemcheckbox”, “menuitemradio”, or “separator”.",
                    tag.line,
                    tag.col,
                ));
            }
        }
    }

    // select element ARIA restrictions
    if elem_name.eq_ignore_ascii_case("select") {
        if tag.has_attr("aria-multiselectable") {
            msgs.push(VNuMessage::warning(
                "The “aria-multiselectable” attribute should not be used with the “select ” element.",
                tag.line,
                tag.col,
            ));
        }
        if roles.iter().any(|&r| r.eq_ignore_ascii_case("button")) {
            msgs.push(VNuMessage::error(
                "Bad value “button” for attribute “role” on element “select”.",
                tag.line,
                tag.col,
            ));
        }
        if roles.iter().any(|&r| r.eq_ignore_ascii_case("combobox"))
            && !tag.has_attr("aria-expanded")
        {
            msgs.push(VNuMessage::error(
                "Element “select” is missing required attribute “aria-expanded”.",
                tag.line,
                tag.col,
            ));
        }
    }

    // dl child div role restriction
    if elem_name.eq_ignore_ascii_case("div")
        && ctx
            .parent()
            .map(|p| p.name.eq_ignore_ascii_case("dl"))
            .unwrap_or(false)
        && !role.is_empty()
        && !roles
            .iter()
            .any(|&r| r.eq_ignore_ascii_case("presentation") || r.eq_ignore_ascii_case("none"))
    {
        msgs.push(VNuMessage::error(
            "A “div” child of a “dl” element must not have any “role” value other than “presentation” or “none”.",
            tag.line,
            tag.col,
        ));
    }

    // Miscellaneous single-case constraints
    if tag.has_attr("placeholder") && tag.has_attr("aria-placeholder") {
        msgs.push(VNuMessage::error(
            "The “aria-placeholder” attribute must not be specified on elements that have a “placeholder” attribute.",
            tag.line,
            tag.col,
        ));
    }
}
