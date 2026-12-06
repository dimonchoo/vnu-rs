//! Replays the tree builder's push and pop events to the schema and the rules.

use super::StreamingValidator;
use crate::context::ElementContext;
use crate::engine::append_messages;
use crate::schema::relaxng::messages::display_wording;
use crate::treebuilder::TreeEvent;
use vnu_core::VNuMessage;

impl StreamingValidator<'_> {
    /// Runs the rules on the elements the tree builder pushed and popped, so they see
    /// the same tree as Java's checkers: implied `html`/`head`/`body`/`tbody`, elements
    /// closed by optional end tags, nothing for ignored tags. `line`/`col` locate the
    /// token that closed popped elements.
    pub(super) fn replay_tree_events(&mut self, line: usize, col: usize) {
        let mut events = std::mem::take(&mut self.tree_events);
        self.tree.take_events(&mut events);
        for event in events.drain(..) {
            match event {
                TreeEvent::Push {
                    ns,
                    name,
                    attrs,
                    line: start_line,
                    col: start_col,
                } => {
                    // Jing runs before the checkers on every event.
                    let schema_from = self.messages.len();
                    // Only an empty aria-* value can be one written without a value.
                    let valueless = if attrs
                        .iter()
                        .any(|(k, v)| v.is_empty() && k.starts_with("aria-"))
                    {
                        self.tags.valueless_attributes(start_line, start_col)
                    } else {
                        Vec::new()
                    };
                    self.schema.start_element(
                        ns,
                        &name,
                        &attrs,
                        &valueless,
                        (start_line, start_col),
                        &mut self.messages,
                    );
                    let rules_from = self.messages.len();
                    let elem = ElementContext {
                        name: name.into_owned(),
                        attrs,
                        line: start_line,
                        col: start_col,
                        byte_offset: self.line_index.line_offset(start_line),
                        content_offset: self.tags.content_offset(start_line, start_col),
                        ns: Some(ns),
                    };
                    match elem.name.as_str() {
                        "head" => self.ctx.head_seen = true,
                        "body" => self.ctx.body_seen = true,
                        _ => {}
                    }
                    let in_template = self.ctx.in_template_contents();
                    for rule in &mut self.rules {
                        if rule.skipped_in(in_template) {
                            continue;
                        }
                        if rule.interested_in_start_tag(&elem) {
                            append_messages(
                                &mut self.messages,
                                rule.on_start_tag(&self.ctx, &elem),
                            );
                        }
                    }
                    drop_duplicates(&mut self.messages, &[], schema_from, rules_from);
                    if self.schema.is_suppressing() {
                        drop_suppressed_child_errors(&mut self.messages, rules_from);
                    }
                    self.ctx.open_elements.push(elem);
                }
                TreeEvent::Pop { ns, name } => {
                    let schema_from = self.messages.len();
                    self.schema
                        .end_element(ns, &name, line, col, &mut self.messages);
                    let rules_from = self.messages.len();
                    let in_template = self.ctx.in_template_contents();
                    for rule in &mut self.rules {
                        if rule.skipped_in(in_template) {
                            continue;
                        }
                        let found = rule.on_end_tag(&self.ctx, &name, line, col);
                        append_messages(&mut self.messages, found);
                    }
                    drop_duplicates(&mut self.messages, &[], schema_from, rules_from);
                    if self.schema.is_suppressing() {
                        drop_suppressed_child_errors(&mut self.messages, rules_from);
                    }
                    // Checks that wait for the end of an element report at its start tag.
                    self.range_tag_messages(schema_from);
                    self.ctx.open_elements.pop();
                }
            }
        }
        self.tree_events = events;
    }
}

/// Drops the rules' "not allowed as child", missing-attribute, missing-child,
/// attribute "not allowed on element" and bad `role` value errors
/// (`messages[rules_from..]`) inside a subtree the schema suppresses. Java
/// reports them from the schema only, and Jing reports nothing more below an
/// element that was not allowed. Java's own bad `role` error, on `img`, has no
/// final period and stays.
pub(crate) fn drop_suppressed_child_errors(messages: &mut Vec<VNuMessage>, rules_from: usize) {
    if rules_from >= messages.len() {
        return;
    }
    // Only the tail is filtered, so each call costs the event's own messages.
    let mut rules = messages.split_off(rules_from);
    rules.retain(|m| {
        let text = m.message.as_str();
        !(text.contains(" is missing a required instance of ")
            || (text.starts_with("Element “")
                && (text.contains("” not allowed as child of “")
                    || text.contains("” is missing one or more of the following attributes: ")
                    || text.contains("” is missing required attribute “")))
            || (text.starts_with("Attribute “")
                && text.contains("” not allowed on element “")
                && text.ends_with("” at this point."))
            || (text.starts_with("Bad value “")
                && text.contains("” for attribute “role” on element “")
                && text.ends_with("”.")))
    });
    messages.append(&mut rules);
}

/// Drops the rule messages of one event (`messages[rules_from..]`) that repeat a
/// schema message of the same event (`messages[schema_from..rules_from]`), in either
/// of its wordings, or `html_wordings`: the HTML wording of the event's schema
/// messages in XML wording. The datatype rules leave HTML documents to the schema, but the
/// content-model, ARIA, media and SVG rules still repeat some schema errors there.
pub(crate) fn drop_duplicates(
    messages: &mut Vec<VNuMessage>,
    html_wordings: &[String],
    schema_from: usize,
    rules_from: usize,
) {
    if schema_from == rules_from || rules_from == messages.len() {
        return;
    }
    let mut keep = rules_from;
    for i in rules_from..messages.len() {
        let text = messages[i].message.as_str();
        let dup = messages[schema_from..rules_from]
            .iter()
            .map(|m| m.message.as_str())
            .chain(html_wordings.iter().map(String::as_str))
            .any(|m| m == text || display_wording(m) == text);
        if !dup {
            messages.swap(keep, i);
            keep += 1;
        }
    }
    messages.truncate(keep);
}
