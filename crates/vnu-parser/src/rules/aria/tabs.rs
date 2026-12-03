//! Assertions.java `tabElementsActive` and `tabpanelElements`: every active
//! tab needs a tabpanel that it controls or that is labelled by it.
//!
//! Java keys both maps by the raw `id` value, with `null` for elements without
//! one, so a later element with the same key (or no id) replaces the earlier one.

use crate::context::ElementContext;
use vnu_core::VNuMessage;

struct ActiveTab {
    id: Option<String>,
    controls: Option<String>,
    line: usize,
    col: usize,
}

struct TabPanel {
    id: Option<String>,
    labelledby: Option<String>,
}

#[derive(Default)]
pub struct TabState {
    /// Java HashMap `put`: same key replaces the value, first position kept.
    tabs: Vec<ActiveTab>,
    panels: Vec<TabPanel>,
}

impl TabState {
    /// Records an HTML element with its lowercased role tokens.
    pub fn on_start_tag(&mut self, tag: &ElementContext, roles: &[String]) {
        let id = tag.get_attr("id").map(str::to_string);
        if roles.iter().any(|r| r == "tabpanel") {
            let panel = TabPanel {
                id: id.clone(),
                labelledby: tag.get_attr("aria-labelledby").map(str::to_string),
            };
            match self.panels.iter_mut().find(|p| p.id == panel.id) {
                Some(slot) => *slot = panel,
                None => self.panels.push(panel),
            }
        }
        if roles.iter().any(|r| r == "tab") && tag.get_attr("aria-selected") == Some("true") {
            let tab = ActiveTab {
                id,
                controls: tag.get_attr("aria-controls").map(str::to_string),
                line: tag.line,
                col: tag.col,
            };
            match self.tabs.iter_mut().find(|t| t.id == tab.id) {
                Some(slot) => *slot = tab,
                None => self.tabs.push(tab),
            }
        }
    }

    /// Active tabs with no tabpanel they control or that names them in
    /// `aria-labelledby`.
    pub fn on_finish(&self, msgs: &mut Vec<VNuMessage>) {
        for tab in &self.tabs {
            let controls_panel = tab
                .controls
                .as_ref()
                .is_some_and(|c| self.panels.iter().any(|p| p.id.as_ref() == Some(c)));
            let labels_panel =
                tab.id.is_some() && self.panels.iter().any(|p| p.labelledby == tab.id);
            if !controls_panel && !labels_panel {
                msgs.push(VNuMessage::error(
                    "Every active “role=tab” element must have a corresponding “role=tabpanel” element.",
                    tab.line,
                    tab.col,
                ));
            }
        }
    }
}
