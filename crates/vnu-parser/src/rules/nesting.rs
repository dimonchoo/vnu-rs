use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use vnu_core::VNuMessage;

#[derive(Default)]
pub struct NestingRule {
    optgroup_missing_label: Vec<Option<(usize, usize)>>,
}

impl Rule for NestingRule {
    fn skips_template_contents(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "nesting"
    }

    fn reset(&mut self) {
        self.optgroup_missing_label.clear();
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let name_lower = tag.name.to_ascii_lowercase();

        if name_lower == "bdo" {
            if let Some(dir) = tag.get_attr("dir") {
                if dir.eq_ignore_ascii_case("auto")
                    || !matches!(dir.to_ascii_lowercase().as_str(), "ltr" | "rtl")
                {
                    msgs.push(VNuMessage::error(
                        "The value of “dir” attribute for the “bdo” element must not be “auto”.",
                        tag.line,
                        tag.col,
                    ));
                }
            } else {
                msgs.push(VNuMessage::error(
                    "Element “bdo” must have attribute “dir”.",
                    tag.line,
                    tag.col,
                ));
            }
        }

        if name_lower == "optgroup" {
            if tag.has_attr("label") {
                self.optgroup_missing_label.push(None);
            } else {
                self.optgroup_missing_label.push(Some((tag.line, tag.col)));
            }
        } else if name_lower == "legend"
            && ctx
                .parent()
                .is_some_and(|p| p.name.eq_ignore_ascii_case("optgroup"))
        {
            if let Some(last) = self.optgroup_missing_label.last_mut() {
                *last = None;
            }
        }

        // Assertions.startElement: one error per prohibited ancestor, innermost first.
        if name_lower == "main" {
            for ancestor in ctx.open_elements.iter().rev() {
                let a = ancestor.name.as_str();
                if PROHIBITED_MAIN_ANCESTORS.binary_search(&a).is_ok() {
                    msgs.push(VNuMessage::error(
                        format!(
                            "The “main” element must not appear as a descendant of the “{a}” element."
                        ),
                        tag.line,
                        tag.col,
                    ));
                }
            }
        }

        msgs
    }

    fn on_end_tag(
        &mut self,
        _ctx: &ValidationContext,
        name: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        if name.eq_ignore_ascii_case("optgroup") {
            if let Some(Some((line, col))) = self.optgroup_missing_label.pop() {
                msgs.push(VNuMessage::error(
                    "An “optgroup” element with no child “legend” element must have a “label” attribute.",
                    line,
                    col,
                ));
            }
        }
        msgs
    }
}

/// `Assertions.SPECIAL_ANCESTORS`, in Java's order: errors for one element
/// follow it.
const SPECIAL_ANCESTORS: &[&str] = &[
    "a",
    "address",
    "body",
    "button",
    "caption",
    "dfn",
    "dt",
    "figcaption",
    "figure",
    "footer",
    "form",
    "header",
    "label",
    "map",
    "noscript",
    "th",
    "time",
    "progress",
    "meter",
    "article",
    "section",
    "aside",
    "nav",
    "h1",
    "h2",
    "h3",
    "h4",
    "h5",
    "h6",
];

/// `Assertions.INTERACTIVE_ROLES`.
const INTERACTIVE_ROLES: &[&str] = &[
    "button",
    "checkbox",
    "combobox",
    "grid",
    "gridcell",
    "listbox",
    "menu",
    "menubar",
    "menuitem",
    "menuitemcheckbox",
    "menuitemradio",
    "option",
    "radio",
    "scrollbar",
    "searchbox",
    "slider",
    "spinbutton",
    "switch",
    "tab",
    "textbox",
    "treeitem",
];

/// Ancestors `Assertions.ANCESTOR_MASK_BY_DESCENDANT` prohibits for an element.
fn prohibited_ancestors(name: &str) -> &'static [&'static str] {
    const A_BUTTON: &[&str] = &["a", "button"];
    const HEADING: &[&str] = &["address", "dt", "th"];
    match name {
        "a" | "button" | "details" | "dialog" | "embed" | "iframe" | "select" | "textarea" => {
            A_BUTTON
        }
        "label" => &["a", "button", "label"],
        "form" => &["form"],
        "progress" => &["progress"],
        "meter" => &["meter"],
        "dfn" => &["dfn"],
        "noscript" => &["noscript"],
        "address" => &["address"],
        "section" | "nav" | "article" | "h1" | "h2" | "h3" | "h4" | "h5" | "h6" => HEADING,
        "header" | "footer" => &["address", "dt", "footer", "header", "th"],
        "hgroup" => &["dt", "th"],
        "table" => &["caption"],
        _ => &[],
    }
}

/// Port of the "Exclusions" in `Assertions.startElement`: an element (or one
/// made interactive by an attribute) inside an ancestor that prohibits it.
/// Runs after [`super::ObsoleteRule`], whose messages Java reports first.
pub struct ExclusionsRule;

impl Rule for ExclusionsRule {
    fn skips_template_contents(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "exclusions"
    }

    fn on_start_tag(&mut self, ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let lower;
        let name = if tag.name.bytes().any(|b| b.is_ascii_uppercase()) {
            lower = tag.name.to_ascii_lowercase();
            lower.as_str()
        } else {
            tag.name.as_str()
        };
        exclusions(ctx, tag, name, &mut msgs);
        msgs
    }
}

fn exclusions(
    ctx: &ValidationContext,
    tag: &ElementContext,
    name: &str,
    msgs: &mut Vec<VNuMessage>,
) {
    const A_BUTTON: &[&str] = &["a", "button"];
    let listed = prohibited_ancestors(name);
    let a_href = name == "a" && tag.has_attr("href");
    // The description is written only for an element that gets a message.
    let mut description = None;
    let prohibited = if a_href {
        A_BUTTON
    } else if !listed.is_empty() {
        listed
    } else {
        description = interactive_description(tag, name);
        if description.is_none() {
            return;
        }
        A_BUTTON
    };
    if !is_html(ctx, name) {
        return;
    }
    for ancestor in SPECIAL_ANCESTORS {
        if prohibited.contains(ancestor) && has_html_ancestor(ctx, ancestor) {
            let description = description.get_or_insert_with(|| {
                if a_href {
                    format!("The element “{name}” with the attribute “href”")
                } else {
                    format!("The element “{name}”")
                }
            });
            msgs.push(VNuMessage::error(
                format!(
                    "{description} must not appear as a descendant of the “{ancestor}” element."
                ),
                tag.line,
                tag.col,
            ));
        }
    }
}

/// The last cases of Java's interactive-content checks in `Assertions`: an
/// element made interactive by an attribute, or an `input` that is not hidden.
pub(crate) fn interactive_description(tag: &ElementContext, name: &str) -> Option<String> {
    let with_attr = |attr: &str| format!("The element “{name}” with the attribute “{attr}”");
    let role = tag.get_attr("role").unwrap_or("");
    if matches!(name, "video" | "audio") && tag.has_attr("controls") {
        Some(with_attr("controls"))
    } else if name == "menu" && tag.has_attr_val("type", "toolbar") {
        Some(with_attr("type=toolbar"))
    } else if matches!(name, "img" | "object") && tag.has_attr("usemap") {
        Some(with_attr("usemap"))
    } else if name == "input" && !tag.has_attr_val("type", "hidden") {
        Some(format!("The element “{name}”"))
    } else if tag.has_attr("tabindex") {
        Some("An element with the attribute “tabindex”".to_string())
    } else if INTERACTIVE_ROLES.contains(&role) {
        Some(format!("An element with the attribute “role={role}”"))
    } else {
        None
    }
}

/// Whether an element named `name` opened now is in the HTML namespace.
pub(crate) fn is_html(ctx: &ValidationContext, name: &str) -> bool {
    !matches!(name, "svg" | "math")
        && ctx
            .open_elements
            .iter()
            .fold(true, |html, e| children_html(html, &e.name))
}

/// Whether the children of an open element named `name` are in the HTML
/// namespace, given whether the element's parent's children are.
fn children_html(parent_html: bool, name: &str) -> bool {
    if parent_html {
        !matches!(name, "svg" | "math")
    } else {
        ["foreignObject", "desc", "title"]
            .iter()
            .any(|point| point.eq_ignore_ascii_case(name))
    }
}

/// Whether an HTML element named `name` is open.
fn has_html_ancestor(ctx: &ValidationContext, name: &str) -> bool {
    let mut parent_html = true;
    ctx.open_elements.iter().any(|e| {
        let found = parent_html && e.name.eq_ignore_ascii_case(name);
        parent_html = children_html(parent_html, &e.name);
        found
    })
}

/// Whether a foreign (SVG or MathML) element named `name` is open.
pub(crate) fn has_foreign_ancestor(ctx: &ValidationContext, name: &str) -> bool {
    let mut parent_html = true;
    ctx.open_elements.iter().any(|e| {
        let found = !parent_html && e.name.eq_ignore_ascii_case(name);
        parent_html = children_html(parent_html, &e.name);
        found
    })
}

/// `Assertions.PROHIBITED_MAIN_ANCESTORS` (sorted).
const PROHIBITED_MAIN_ANCESTORS: &[&str] = &[
    "a",
    "address",
    "article",
    "aside",
    "audio",
    "blockquote",
    "canvas",
    "caption",
    "dd",
    "del",
    "details",
    "dialog",
    "dt",
    "fieldset",
    "figure",
    "footer",
    "header",
    "ins",
    "li",
    "main",
    "map",
    "nav",
    "noscript",
    "object",
    "section",
    "slot",
    "td",
    "th",
    "video",
];
