//! Element roles as upstream Assertions.java computes them: `firstRoleToken()`,
//! `implicitRole()` and `elementRole()`.

use crate::context::{ElementContext, ValidationContext};

/// The first token of a "role" attribute value, ASCII-lowercased, or `None`
/// when there is no role attribute or its value is blank.
pub fn first_role_token(tag: &ElementContext) -> Option<String> {
    tag.get_attr("role")?
        .split_ascii_whitespace()
        .next()
        .map(|t| t.to_ascii_lowercase())
}

/// The first role token the way Java keeps it on its stack: `None` without a
/// role attribute, and `Some("")` for a blank one.
pub fn stack_first_role(tag: &ElementContext) -> Option<String> {
    let role = tag.get_attr("role")?;
    Some(
        role.split_ascii_whitespace()
            .next()
            .unwrap_or("")
            .to_ascii_lowercase(),
    )
}

/// Whether `tag` (not yet pushed onto the stack) is an HTML element rather
/// than an SVG or MathML one.
pub fn is_html_element(ctx: &ValidationContext, tag: &ElementContext) -> bool {
    if matches!(tag.name.as_str(), "svg" | "math") {
        return false;
    }
    is_html_position(&ctx.open_elements)
}

/// Whether an element whose ancestors are `ancestors` is in the HTML namespace.
pub fn is_html_position(ancestors: &[ElementContext]) -> bool {
    for a in ancestors.iter().rev() {
        match a.name.as_str() {
            "foreignObject" | "desc" | "mi" | "mo" | "mn" | "ms" | "mtext" | "annotation-xml" => {
                return true;
            }
            "svg" | "math" => return false,
            _ => {}
        }
    }
    true
}

/// Whether `ancestors[i]` is an HTML element, given the elements above it.
pub fn is_html_ancestor(ancestors: &[ElementContext], i: usize) -> bool {
    !matches!(ancestors[i].name.as_str(), "svg" | "math") && is_html_position(&ancestors[..i])
}

fn simple_implicit_role(name: &str) -> Option<&'static str> {
    Some(match name {
        "address" | "details" | "fieldset" | "hgroup" | "optgroup" => "group",
        "article" => "article",
        "aside" => "complementary",
        "b" | "bdi" | "bdo" | "body" | "data" | "div" | "html" | "i" | "pre" | "q" | "samp"
        | "selectedcontent" | "small" | "span" | "u" => "generic",
        "blockquote" => "blockquote",
        "button" => "button",
        "caption" => "caption",
        "code" => "code",
        "datalist" => "listbox",
        "del" | "s" => "deletion",
        "dfn" => "term",
        "dialog" => "dialog",
        "em" => "emphasis",
        "figure" => "figure",
        "form" => "form",
        "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => "heading",
        "hr" => "separator",
        "ins" => "insertion",
        "main" => "main",
        "math" => "math",
        "menu" | "ol" | "ul" => "list",
        "meter" => "meter",
        "nav" => "navigation",
        "output" => "status",
        "p" => "paragraph",
        "progress" => "progressbar",
        "search" => "search",
        "strong" => "strong",
        "sub" => "subscript",
        "sup" => "superscript",
        "table" => "table",
        "tbody" | "tfoot" | "thead" => "rowgroup",
        "textarea" => "textbox",
        "time" => "time",
        "tr" => "row",
        _ => return None,
    })
}

fn has_non_empty_attr(tag: &ElementContext, name: &str) -> bool {
    tag.get_attr(name).is_some_and(|v| !v.trim().is_empty())
}

/// The implicit role ARIA in HTML gives an HTML element with no "role"
/// attribute, or `None` when this doesn't determine one. `ancestors` are the
/// open elements above `tag`, nearest last; `parent` is `None` where Java
/// passes no parent.
pub fn implicit_role(
    tag: &ElementContext,
    ancestors: &[ElementContext],
    parent: Option<&ElementContext>,
) -> Option<&'static str> {
    let name = tag.name.as_str();
    if let Some(role) = simple_implicit_role(name) {
        return Some(role);
    }
    let in_sectioning = || {
        ancestors.iter().any(|a| {
            matches!(
                a.name.as_str(),
                "article" | "aside" | "main" | "nav" | "section"
            )
        })
    };
    match name {
        "a" | "area" => Some(if tag.has_attr("href") {
            "link"
        } else {
            "generic"
        }),
        "section" => Some(
            if has_non_empty_attr(tag, "aria-label")
                || has_non_empty_attr(tag, "aria-labelledby")
                || has_non_empty_attr(tag, "title")
            {
                "region"
            } else {
                "generic"
            },
        ),
        "header" => Some(if in_sectioning() { "generic" } else { "banner" }),
        "footer" => Some(if in_sectioning() {
            "generic"
        } else {
            "contentinfo"
        }),
        "img" => has_non_empty_attr(tag, "alt").then_some("img"),
        "li" => {
            let parent = parent?;
            let parent_is_list = match parent.get_attr("role") {
                Some(r) => r
                    .split_ascii_whitespace()
                    .any(|t| t.eq_ignore_ascii_case("list")),
                None => matches!(parent.name.as_str(), "ul" | "ol" | "menu"),
            };
            Some(if parent_is_list {
                "listitem"
            } else {
                "generic"
            })
        }
        "input" => {
            let ty = tag
                .get_attr("type")
                .map(|t| t.trim().to_ascii_lowercase())
                .unwrap_or_else(|| "text".to_string());
            if ty == "checkbox" && tag.has_attr("switch") {
                return Some("switch");
            }
            let has_list = tag.has_attr("list");
            match ty.as_str() {
                "text" | "email" | "tel" | "url" => {
                    Some(if has_list { "combobox" } else { "textbox" })
                }
                "search" => Some(if has_list { "combobox" } else { "searchbox" }),
                "button" | "image" | "reset" | "submit" => Some("button"),
                "checkbox" => Some("checkbox"),
                "number" => Some("spinbutton"),
                "radio" => Some("radio"),
                "range" => Some("slider"),
                _ => None,
            }
        }
        "select" => {
            let listbox = tag.has_attr("multiple")
                || tag
                    .get_attr("size")
                    .and_then(|s| s.trim().parse::<i32>().ok())
                    .is_some_and(|n| n > 1);
            Some(if listbox { "listbox" } else { "combobox" })
        }
        _ => None,
    }
}

/// The role of an HTML element: its first role token, or else its implicit
/// role. Java parses role tokens only for HTML elements, so this is `None`
/// for any other element.
pub fn element_role(
    tag: &ElementContext,
    is_html: bool,
    ancestors: &[ElementContext],
    parent: Option<&ElementContext>,
) -> Option<String> {
    if !is_html {
        return None;
    }
    match stack_first_role(tag) {
        Some(r) if !r.is_empty() => Some(r),
        _ => implicit_role(tag, ancestors, parent).map(str::to_string),
    }
}
