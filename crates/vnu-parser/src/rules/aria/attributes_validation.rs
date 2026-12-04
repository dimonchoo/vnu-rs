use super::implicit_role::{is_html_ancestor, is_html_element, is_html_position};
use super::naming::is_prohibited_from_being_named;
use super::redundant::element_implicit_role;
use super::roles::{PROHIBITED_INTERACTIVE_ANCESTOR_ROLES, VALID_ARIA_ATTRIBUTES};
use crate::context::{ElementContext, ValidationContext};
use vnu_core::VNuMessage;

pub fn validate_descendant_constraints(
    ctx: &ValidationContext,
    tag: &ElementContext,
    msgs: &mut Vec<VNuMessage>,
) {
    validate_owned_children(ctx, tag, msgs);
    let is_group = is_html_element(ctx, tag)
        && role_tokens(tag).is_some_and(|roles| roles.iter().any(|r| r == "group"));
    if is_group && nearest_role_is_list(&ctx.open_elements) {
        msgs.push(VNuMessage::error(
            "An element with “role=group” must not be a child of an element with “role=list”.",
            tag.line,
            tag.col,
        ));
    }
}

/// Java: the nearest ancestor with an explicit or implicit role has role `list`.
/// Ancestors with neither (and non-HTML ones) are transparent.
fn nearest_role_is_list(open: &[ElementContext]) -> bool {
    for i in (0..open.len()).rev() {
        if !is_html_ancestor(open, i) {
            continue;
        }
        if let Some(roles) = role_tokens(&open[i]) {
            return roles.iter().any(|r| r == "list");
        }
        if let Some(role) = element_implicit_role(&open[i].name) {
            return role == "list";
        }
    }
    false
}

/// Java's role tokens: the `role` value trimmed, lowercased and split on whitespace.
pub(super) fn role_tokens(tag: &ElementContext) -> Option<Vec<String>> {
    tag.get_attr("role").map(|role| {
        role.split_ascii_whitespace()
            .map(str::to_ascii_lowercase)
            .collect()
    })
}

/// Java's ARIA 1.2 owned-child restrictions. The parent and grandparent are the two
/// nearest HTML ancestors with a `role` attribute, whatever lies between them.
fn validate_owned_children(
    ctx: &ValidationContext,
    tag: &ElementContext,
    msgs: &mut Vec<VNuMessage>,
) {
    if !is_html_element(ctx, tag) {
        return;
    }
    let Some(roles) = role_tokens(tag) else {
        return;
    };
    let has = |roles: &[String], role: &str| roles.iter().any(|r| r == role);
    if has(&roles, "none") || has(&roles, "presentation") || has(&roles, "generic") {
        return;
    }
    let open = &ctx.open_elements;
    let mut role_ancestors = (0..open.len()).rev().filter_map(|i| {
        let a = &open[i];
        let html = !matches!(a.name.as_str(), "svg" | "math") && is_html_position(&open[..i]);
        if html { role_tokens(a) } else { None }
    });
    let Some(parent) = role_ancestors.next() else {
        return;
    };
    if has(&parent, "rowgroup") && !has(&roles, "row") {
        msgs.push(VNuMessage::error(
            "An element that is a child of an element with “role=rowgroup” must have “role=row”.",
            tag.line,
            tag.col,
        ));
    }
    if !has(&parent, "group") {
        return;
    }
    let Some(grandparent) = role_ancestors.next() else {
        return;
    };
    if (has(&grandparent, "menu") || has(&grandparent, "menubar"))
        && !has(&roles, "menuitem")
        && !has(&roles, "menuitemcheckbox")
        && !has(&roles, "menuitemradio")
    {
        msgs.push(VNuMessage::error(
            "An element with “role=group” that is a descendant of an element with “role=menu” or “role=menubar” must contain only elements with “role=menuitem”, “role=menuitemcheckbox”, or “role=menuitemradio”.",
            tag.line,
            tag.col,
        ));
    }
    if has(&grandparent, "tree") && !has(&roles, "treeitem") {
        msgs.push(VNuMessage::error(
            "An element with “role=group” that is a descendant of an element with “role=tree” must contain only elements with “role=treeitem”.",
            tag.line,
            tag.col,
        ));
    }
}

/// Java `Assertions.checkForInteractiveAncestorRole`: warns once per ancestor whose
/// `role` attribute is exactly one of the roles that must not hold interactive
/// content. Java first describes the element by the first matching case below
/// (elements with a prohibited-ancestor mask skip them, except `a href`), then
/// warns again for any interactive element by its name.
pub fn validate_interactive_ancestor_roles(
    ctx: &ValidationContext,
    tag: &ElementContext,
    msgs: &mut Vec<VNuMessage>,
) {
    const INTERACTIVE_ELEMENTS: &[&str] = &[
        "a", "button", "details", "dialog", "embed", "iframe", "label", "select", "textarea",
    ];
    const MASKED_ELEMENTS: &[&str] = &[
        "address", "article", "dfn", "footer", "form", "h1", "h2", "h3", "h4", "h5", "h6",
        "header", "hgroup", "label", "meter", "nav", "noscript", "progress", "section", "table",
    ];
    let name = tag.name.as_str();
    let description = if name == "a" && tag.has_attr("href") {
        Some(format!("The element “{name}” with the attribute “href”"))
    } else if INTERACTIVE_ELEMENTS.contains(&name) || MASKED_ELEMENTS.contains(&name) {
        None
    } else {
        crate::rules::nesting::interactive_description(tag, name)
    };
    let interactive = INTERACTIVE_ELEMENTS
        .contains(&name)
        .then(|| format!("The element “{name}”"));

    for description in description.iter().chain(interactive.iter()) {
        for ancestor in ctx.open_elements.iter().rev() {
            let Some(ancestor_role) = ancestor.get_attr("role") else {
                continue;
            };
            if PROHIBITED_INTERACTIVE_ANCESTOR_ROLES.contains(&ancestor_role) {
                msgs.push(VNuMessage::warning(
                    format!(
                        "{description} should not appear as a descendant of an element with the attribute “role={ancestor_role}”."
                    ),
                    tag.line,
                    tag.col,
                ));
            }
        }
    }
}

pub fn validate_naming_rules(tag: &ElementContext, elem_name: &str, msgs: &mut Vec<VNuMessage>) {
    for label_attr in &[
        "aria-label",
        "aria-labelledby",
        "aria-braillelabel",
        "aria-brailleroledescription",
    ] {
        if tag.has_attr(label_attr) && is_prohibited_from_being_named(elem_name, tag) {
            msgs.push(VNuMessage::error(
                format!(
                    "The “{}” attribute must not be specified on any “{}” element unless the element has a “role” value other than “caption”, “code”, “deletion”, “emphasis”, “generic”, “insertion”, “paragraph”, “presentation”, “strong”, “subscript”, or “superscript”.",
                    label_attr, elem_name
                ),
                tag.line,
                tag.col,
            ));
        }
    }
}

/// Java `Assertions.ARIA_HIDDEN_NOT_ALLOWED_ELEMENTS`, sorted.
const ARIA_HIDDEN_NOT_ALLOWED_ELEMENTS: &[&str] = &[
    "base", "col", "colgroup", "head", "html", "link", "map", "meta", "noscript", "param",
    "script", "slot", "source", "style", "template", "title", "track",
];

/// Java `Assertions` on a non-empty `aria-hidden` of an HTML element.
pub fn validate_aria_hidden(tag: &ElementContext, msgs: &mut Vec<VNuMessage>) {
    if !tag.get_attr("aria-hidden").is_some_and(|v| !v.is_empty()) {
        return;
    }
    if ARIA_HIDDEN_NOT_ALLOWED_ELEMENTS
        .binary_search(&tag.name.as_str())
        .is_ok()
    {
        msgs.push(VNuMessage::error(
            format!(
                "The “aria-hidden” attribute must not be specified on the “{}” element.",
                tag.name
            ),
            tag.line,
            tag.col,
        ));
    } else if tag.name == "input" && tag.get_attr("type") == Some("hidden") {
        msgs.push(VNuMessage::error(
            "The “aria-hidden” attribute must not be specified on an “input” element whose “type” attribute has the value “hidden”.",
            tag.line,
            tag.col,
        ));
    }
}

pub fn validate_attributes(tag: &ElementContext, elem_name: &str, msgs: &mut Vec<VNuMessage>) {
    if elem_name.eq_ignore_ascii_case("input") {
        let input_type = tag.get_attr("type").unwrap_or("text");
        if (input_type.eq_ignore_ascii_case("checkbox") || input_type.eq_ignore_ascii_case("radio"))
            && tag.has_attr("aria-checked")
        {
            msgs.push(VNuMessage::error(
                format!(
                    "The “aria-checked” attribute must not be used on an “input” element which has a “type” attribute whose value is “{}”.",
                    input_type
                ),
                tag.line,
                tag.col,
            ));
        }
        if tag.has_attr("list") && tag.has_attr("aria-haspopup") {
            msgs.push(VNuMessage::warning(
                format!(
                    "The “aria-haspopup” attribute should not be used on an “input” element that has a “list” attribute and whose type is “{}”.",
                    input_type
                ),
                tag.line,
                tag.col,
            ));
        }
    }

    if elem_name.eq_ignore_ascii_case("a")
        && tag.has_attr("href")
        && tag.has_attr_val("aria-disabled", "true")
    {
        msgs.push(VNuMessage::warning(
            "An “aria-disabled” attribute whose value is “true” should not be specified on an “a” element that has an “href” attribute.",
            tag.line,
            tag.col,
        ));
    }

    if tag.has_attr("aria-grabbed") {
        msgs.push(VNuMessage::warning(
            "The “aria-grabbed” attribute is deprecated and should not be used. Support for it is poor and is unlikely to improve.",
            tag.line,
            tag.col,
        ));
    }

    if tag.has_attr("aria-dropeffect") {
        msgs.push(VNuMessage::warning(
            "The “aria-dropeffect” attribute is deprecated and should not be used. Support for it is poor and is unlikely to improve.",
            tag.line,
            tag.col,
        ));
    }

    if tag.has_attr("aria-expanded") {
        if tag.has_attr("popovertarget") {
            msgs.push(VNuMessage::error(
                "The “aria-expanded” attribute must not be used on any element which has a “popovertarget” attribute.",
                tag.line,
                tag.col,
            ));
        }
        if tag.has_attr("command") {
            msgs.push(VNuMessage::error(
                "The “aria-expanded” attribute must not be used on any element which has a “command” attribute.",
                tag.line,
                tag.col,
            ));
        }
    }

    if tag.has_attr("aria-checked") {
        const ALLOWED_ARIA_CHECKED_ROLES: &[&str] = &[
            "checkbox",
            "menuitemcheckbox",
            "menuitemradio",
            "option",
            "radio",
            "switch",
            "treeitem",
        ];
        let role = tag.get_attr("role").unwrap_or("");
        let is_allowed_role = role.split_whitespace().any(|r| {
            ALLOWED_ARIA_CHECKED_ROLES
                .iter()
                .any(|&a| a.eq_ignore_ascii_case(r))
        });
        let is_native_checkable = elem_name.eq_ignore_ascii_case("input")
            && (tag.has_attr_val("type", "checkbox") || tag.has_attr_val("type", "radio"));
        if !is_allowed_role && !is_native_checkable {
            msgs.push(VNuMessage::error(
                format!(
                    "Attribute “aria-checked” not allowed on element “{}” at this point.",
                    elem_name
                ),
                tag.line,
                tag.col,
            ));
        }
    }

    const NO_ARIA_ELEMENTS: &[&str] = &["meta", "base", "head", "html"];
    for (attr_name, _) in tag.attrs.iter() {
        if attr_name.starts_with("aria-")
            && (NO_ARIA_ELEMENTS
                .iter()
                .any(|&e| e.eq_ignore_ascii_case(elem_name))
                || !VALID_ARIA_ATTRIBUTES
                    .iter()
                    .any(|&a| a.eq_ignore_ascii_case(attr_name)))
        {
            msgs.push(VNuMessage::error(
                format!(
                    "Attribute “{}” not allowed on element “{}” at this point.",
                    attr_name, elem_name
                ),
                tag.line,
                tag.col,
            ));
        }
    }
}
