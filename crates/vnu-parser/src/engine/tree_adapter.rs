use crate::treebuilder::{TokenizerState, TreeBuilder, TreeEvent};
use html5ever::tokenizer::Doctype;
use std::rc::Rc;
use vnu_core::VNuMessage;

/// Owns the tree builder for one HTML document: its messages, and where a fatal error
/// stopped it.
#[derive(Debug)]
pub struct TreeAdapter {
    tree: TreeBuilder,
    halted_at: Option<(usize, usize)>,
    /// Until the first start tag, Java reports the messages of a doctype or end tag at
    /// the token after it.
    start_tag_seen: bool,
}

impl Default for TreeAdapter {
    fn default() -> Self {
        let mut tree = TreeBuilder::default();
        tree.set_record_events(true);
        Self {
            tree,
            halted_at: None,
            start_tag_seen: false,
        }
    }
}

impl TreeAdapter {
    /// Line and column of the token that stopped the parse ("Cannot recover").
    pub fn halted_at(&self) -> Option<(usize, usize)> {
        self.halted_at
    }

    pub fn halted(&self) -> bool {
        self.halted_at.is_some()
    }

    /// Moves the errors that follow the replayed element events into `out`.
    pub fn take_after_events(&mut self, out: &mut Vec<VNuMessage>) {
        self.tree.take_after_events(out);
    }

    /// Moves the recorded element pushes and pops into `out`.
    pub fn take_events(&mut self, out: &mut Vec<TreeEvent>) {
        self.tree.take_events(out);
    }

    /// True when the current node is foreign, so `<![CDATA[` opens a CDATA section.
    pub fn in_foreign(&self) -> bool {
        self.tree.in_foreign()
    }

    /// True when the tree builder drops whitespace without reporting it.
    pub fn drops_whitespace(&self) -> bool {
        self.tree.drops_whitespace()
    }

    fn live(&self) -> bool {
        self.halted_at.is_none()
    }

    fn drain(&mut self, line: usize, col: usize, out: &mut Vec<VNuMessage>) {
        self.tree.take_messages(out);
        if self.tree.halted() && self.halted_at.is_none() {
            self.halted_at = Some((line, col));
        }
    }

    pub fn doctype(&mut self, d: &Doctype, line: usize, col: usize, out: &mut Vec<VNuMessage>) {
        if !self.live() {
            return;
        }
        self.tree.doctype(
            d.name.as_deref(),
            d.public_id.as_deref(),
            d.system_id.as_deref(),
            d.force_quirks,
            line,
            col,
        );
        if self.start_tag_seen {
            self.drain(line, col, out);
        }
    }

    /// `name` is lowercase (html5ever lowercases tag names).
    pub fn start_tag(
        &mut self,
        name: &str,
        attrs: Rc<[(String, String)]>,
        self_closing: bool,
        line: usize,
        col: usize,
        out: &mut Vec<VNuMessage>,
    ) -> Option<TokenizerState> {
        if !self.live() {
            return None;
        }
        self.start_tag_seen = true;
        let state = self.tree.start_tag(name, attrs, self_closing, line, col);
        self.drain(line, col, out);
        state
    }

    pub fn end_tag(&mut self, name: &str, line: usize, col: usize, out: &mut Vec<VNuMessage>) {
        if !self.live() {
            return;
        }
        self.tree.end_tag(name, line, col);
        if self.start_tag_seen {
            self.drain(line, col, out);
        }
    }

    /// `locate` gives the messages the text caused their position.
    pub fn characters(
        &mut self,
        text: &str,
        line: usize,
        out: &mut Vec<VNuMessage>,
        locate: impl FnOnce(&mut [VNuMessage]),
    ) {
        if !self.live() {
            return;
        }
        self.tree.characters(text, line, 1);
        let from = out.len();
        self.drain(line, 1, out);
        locate(&mut out[from..]);
    }

    pub fn comment(&mut self) {
        if self.live() {
            self.tree.comment();
        }
    }

    /// End of input.
    pub fn eof(&mut self, line: usize, col: usize, out: &mut Vec<VNuMessage>) {
        if !self.live() {
            return;
        }
        self.tree.eof(line, col);
        self.drain(line, col, out);
    }
}
