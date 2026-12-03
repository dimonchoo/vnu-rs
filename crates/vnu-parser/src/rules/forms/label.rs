use crate::context::{ElementContext, ValidationContext};
use crate::rule::Rule;
use std::collections::HashMap;
use vnu_core::VNuMessage;

pub const LABELABLE_ELEMENTS: &[&str] = &[
    "button", "input", "meter", "output", "progress", "select", "textarea",
];

struct ActiveLabel {
    for_attr: Option<String>,
    has_labelable: bool,
    has_role: bool,
    aria_attrs: Vec<String>,
    line: usize,
    col: usize,
}

#[derive(Default)]
pub struct LabelRule {
    label_stack: Vec<ActiveLabel>,
    /// Java `formControlReferences`: for value, label role, label `aria-*` names, position.
    pending_for_checks: Vec<PendingFor>,
    /// Java `formControlIds`: id of a form control or custom element, and whether it is labelable.
    form_control_ids: HashMap<String, bool>,
}

struct PendingFor {
    idref: String,
    has_role: bool,
    aria_attrs: Vec<String>,
    line: usize,
    col: usize,
}

impl Rule for LabelRule {
    fn skips_template_contents(&self) -> bool {
        true
    }

    fn name(&self) -> &'static str {
        "forms::label"
    }

    fn reset(&mut self) {
        self.label_stack.clear();
        self.pending_for_checks.clear();
        self.form_control_ids.clear();
    }

    fn on_start_tag(&mut self, _ctx: &ValidationContext, tag: &ElementContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let name_lower = tag.name.to_ascii_lowercase();

        let is_hidden_input = name_lower == "input"
            && tag
                .get_attr("type")
                .is_some_and(|t| t.eq_ignore_ascii_case("hidden"));
        let is_labelable = LABELABLE_ELEMENTS.contains(&name_lower.as_str()) && !is_hidden_input;

        if is_labelable || name_lower.contains('-') {
            if let Some(id) = tag.get_attr("id").filter(|id| !id.is_empty()) {
                self.form_control_ids.insert(id.to_string(), is_labelable);
            }
        }

        if is_labelable {
            for label in &mut self.label_stack {
                if label.has_role {
                    msgs.push(VNuMessage::error(
                        "The “role” attribute must not be used on any “label” element that is an ancestor of a labelable element.",
                        label.line,
                        label.col,
                    ));
                }
                for attr in &label.aria_attrs {
                    msgs.push(VNuMessage::error(
                        format!(
                            "The “{attr}” attribute must not be used on any “label” element that is an ancestor of a labelable element."
                        ),
                        label.line,
                        label.col,
                    ));
                }
                if label.has_labelable {
                    msgs.push(VNuMessage::error(
                        "The “label” element may contain at most one “button”, “input”, “meter”, “output”, “progress”, “select”, or “textarea” descendant.",
                        tag.line,
                        tag.col,
                    ));
                    msgs.push(VNuMessage::warning(
                        "“label” element with multiple labelable descendants.",
                        label.line,
                        label.col,
                    ));
                } else {
                    label.has_labelable = true;
                }
            }
            let mut fors = self
                .label_stack
                .iter()
                .filter_map(|label| label.for_attr.as_deref())
                .peekable();
            if fors.peek().is_some() {
                let id = tag.get_attr("id");
                if !fors.any(|fid| Some(fid) == id) {
                    msgs.push(VNuMessage::error(
                        format!(
                            "Any “{name_lower}” descendant of a “label” element with a “for” attribute must have an ID value that matches that “for” attribute."
                        ),
                        tag.line,
                        tag.col,
                    ));
                }
            }
        }

        if name_lower == "label" {
            let for_attr = tag.get_attr("for").map(|s| s.to_string());
            let has_role = tag.has_attr("role");
            let aria_attrs: Vec<String> = tag
                .attrs
                .iter()
                .filter(|(name, _)| name.starts_with("aria-"))
                .map(|(name, _)| name.clone())
                .collect();
            if let Some(ref fid) = for_attr {
                self.pending_for_checks.push(PendingFor {
                    idref: fid.clone(),
                    has_role,
                    aria_attrs: aria_attrs.clone(),
                    line: tag.line,
                    col: tag.col,
                });
            }

            self.label_stack.push(ActiveLabel {
                for_attr,
                has_labelable: false,
                has_role,
                aria_attrs,
                line: tag.line,
                col: tag.col,
            });
        }

        msgs
    }

    fn on_end_tag(
        &mut self,
        _ctx: &ValidationContext,
        tag_name: &str,
        _line: usize,
        _col: usize,
    ) -> Vec<VNuMessage> {
        if tag_name.eq_ignore_ascii_case("label") {
            self.label_stack.pop();
        }
        vec![]
    }

    fn on_finish(&mut self, _ctx: &ValidationContext) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        for label in &self.pending_for_checks {
            match self.form_control_ids.get(&label.idref) {
                None => msgs.push(VNuMessage::error(
                    "The value of the “for” attribute of the “label” element must be the ID of a non-hidden form control.",
                    label.line,
                    label.col,
                )),
                Some(true) => {
                    if label.has_role {
                        msgs.push(VNuMessage::error(
                            "The “role” attribute must not be used on any “label” element that is associated with a labelable element.",
                            label.line,
                            label.col,
                        ));
                    }
                    for attr in &label.aria_attrs {
                        msgs.push(VNuMessage::error(
                            format!(
                                "The “{attr}” attribute must not be used on any “label” element that is associated with a labelable element."
                            ),
                            label.line,
                            label.col,
                        ));
                    }
                }
                Some(false) => {}
            }
        }
        msgs
    }
}
