//! Java `MicrodataChecker`: the HTML elements with `id`, `itemprop` or
//! `itemscope` form a tree; at the end of the document every top-level item
//! (`itemscope` without `itemprop`) collects its properties, and the
//! `itemprop` elements that no item reaches are errors.

use crate::context::{ElementContext, ValidationContext};
use crate::treebuilder::Ns;
use std::collections::{HashMap, HashSet};
use vnu_core::VNuMessage;

struct Node {
    line: usize,
    col: usize,
    itemprop: bool,
    itemscope: bool,
    itemref: Option<Vec<String>>,
    children: Vec<usize>,
}

#[derive(Default)]
pub struct MicrodataItems {
    nodes: Vec<Node>,
    /// The open nodes with the number of open elements above each one, so a
    /// later start tag at the same depth or shallower closes them.
    open: Vec<(usize, usize)>,
    /// Top-level items, in document order.
    items: Vec<usize>,
    /// The first node with each `id`.
    ids: HashMap<String, usize>,
}

impl MicrodataItems {
    pub fn clear(&mut self) {
        *self = Self::default();
    }

    /// Records `tag` (not yet pushed on `ctx.open_elements`) in the tree.
    pub fn record(&mut self, ctx: &ValidationContext, tag: &ElementContext) {
        let depth = ctx.open_elements.len();
        while self.open.last().is_some_and(|&(_, d)| d >= depth) {
            self.open.pop();
        }
        if tag.ns.is_some_and(|ns| ns != Ns::Html) {
            return;
        }
        let id = tag.get_attr("id");
        let itemprop = tag.has_attr("itemprop");
        let itemscope = tag.has_attr("itemscope");
        if id.is_none() && !itemprop && !itemscope {
            return;
        }
        let index = self.nodes.len();
        self.nodes.push(Node {
            line: tag.line,
            col: tag.col,
            itemprop,
            itemscope,
            itemref: tag
                .get_attr("itemref")
                .map(|v| v.split_ascii_whitespace().map(str::to_string).collect()),
            children: Vec::new(),
        });
        if !itemprop && itemscope {
            self.items.push(index);
        }
        if let Some(id) = id {
            self.ids.entry(id.to_string()).or_insert(index);
        }
        if let Some(&(parent, _)) = self.open.last() {
            self.nodes[parent].children.push(index);
        }
        self.open.push((index, depth));
    }

    /// Java's `endDocument`: the itemref errors of each item, then one error per
    /// `itemprop` element that no item reaches.
    pub fn check(&self) -> Vec<VNuMessage> {
        let mut msgs = Vec::new();
        let mut reached = HashSet::new();
        for &item in &self.items {
            self.check_item(item, &mut Vec::new(), &mut reached, &mut msgs);
        }
        for (index, node) in self.nodes.iter().enumerate() {
            if node.itemprop && !reached.contains(&index) {
                msgs.push(VNuMessage::error(
                    "The “itemprop” attribute was specified, but the element is not a property of any item.",
                    node.line,
                    node.col,
                ));
            }
        }
        msgs
    }

    /// Java's `checkItem`: walks the properties of the item `root`, recursing
    /// into the items among them. `parents` holds the items being walked.
    fn check_item(
        &self,
        root: usize,
        parents: &mut Vec<usize>,
        reached: &mut HashSet<usize>,
        msgs: &mut Vec<VNuMessage>,
    ) {
        let node = &self.nodes[root];
        let mut pending: Vec<usize> = node.children.iter().copied().collect();
        for id in node.itemref.iter().flatten() {
            match self.ids.get(id) {
                Some(&referenced) => pending.push(referenced),
                None => msgs.push(VNuMessage::error(
                    format!(
                        "The “itemref” attribute referenced “{id}”, but there is no element with an “id” attribute with that value."
                    ),
                    node.line,
                    node.col,
                )),
            }
        }
        let mut memory = HashSet::from([root]);
        let mut memory_error = false;
        while let Some(current) = pending.pop() {
            if !memory.insert(current) {
                memory_error = true;
                continue;
            }
            let current_node = &self.nodes[current];
            if !current_node.itemscope {
                pending.extend(current_node.children.iter().copied());
            }
            if !current_node.itemprop {
                continue;
            }
            reached.insert(current);
            if !current_node.itemscope {
                continue;
            }
            if parents.contains(&current) {
                msgs.push(VNuMessage::error(
                    "The “itemref” attribute created a circular reference with another item.",
                    current_node.line,
                    current_node.col,
                ));
            } else {
                parents.push(root);
                self.check_item(current, parents, reached, msgs);
                parents.pop();
            }
        }
        if memory_error {
            msgs.push(VNuMessage::error(
                "The “itemref” attribute contained redundant references.",
                node.line,
                node.col,
            ));
        }
    }
}
