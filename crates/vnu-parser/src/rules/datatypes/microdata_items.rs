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
        let mut walked = HashSet::new();
        for &item in &self.items {
            self.walk_item(item, &mut walked, &mut reached, &mut msgs);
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

    /// Java's `checkItem` for the top-level item `item`: walks its properties
    /// and, nested, those of the items among them. Unlike Java it keeps its own
    /// stack instead of recursing, and walks an item once however many paths
    /// lead to it (Java walks it again for each), so a long or branching
    /// `itemref` chain can neither overflow the stack nor take exponential time.
    fn walk_item(
        &self,
        item: usize,
        walked: &mut HashSet<usize>,
        reached: &mut HashSet<usize>,
        msgs: &mut Vec<VNuMessage>,
    ) {
        walked.insert(item);
        let mut active = HashSet::from([item]);
        let mut stack = vec![self.start_walk(item, msgs)];
        while let Some(walk) = stack.last_mut() {
            let Some(current) = walk.pending.pop() else {
                let root = &self.nodes[walk.root];
                if walk.memory_error {
                    msgs.push(VNuMessage::error(
                        "The “itemref” attribute contained redundant references.",
                        root.line,
                        root.col,
                    ));
                }
                active.remove(&walk.root);
                stack.pop();
                continue;
            };
            if !walk.memory.insert(current) {
                walk.memory_error = true;
                continue;
            }
            let node = &self.nodes[current];
            if !node.itemscope {
                walk.pending.extend(node.children.iter().copied());
            }
            if !node.itemprop {
                continue;
            }
            reached.insert(current);
            if !node.itemscope {
                continue;
            }
            if active.contains(&current) {
                msgs.push(VNuMessage::error(
                    "The “itemref” attribute created a circular reference with another item.",
                    node.line,
                    node.col,
                ));
            } else if walked.insert(current) {
                active.insert(current);
                stack.push(self.start_walk(current, msgs));
            }
        }
    }

    /// The start of Java's `checkItem` for `root`: its children and the
    /// elements its `itemref` names, reporting the names with no element.
    fn start_walk(&self, root: usize, msgs: &mut Vec<VNuMessage>) -> Walk {
        let node = &self.nodes[root];
        let mut pending = node.children.clone();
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
        Walk {
            root,
            pending,
            memory: HashSet::from([root]),
            memory_error: false,
        }
    }
}

/// One item being walked: Java's `checkItem` locals.
struct Walk {
    root: usize,
    pending: Vec<usize>,
    memory: HashSet<usize>,
    memory_error: bool,
}
