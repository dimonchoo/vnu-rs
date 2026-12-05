//! Jing's `PatternInterner`: an open-addressing table of the ids of the interned
//! patterns. A slot keeps the id only, 4 bytes plus a tag byte, against 17 in a
//! map from pattern to id: the pattern is read back from the builder's nodes.

use std::hash::{Hash, Hasher};

use crate::fx_hash::FxHasher;
use crate::pattern::{Pattern, PatternId, PatternNode};

/// The tag of an empty slot. A full slot's tag has the top bit set.
const EMPTY_TAG: u8 = 0;
const MIN_SLOTS: usize = 16;

#[derive(Debug, Clone, Default)]
pub(crate) struct Interner {
    /// Per slot, [`EMPTY_TAG`] or `0x80` with 7 bits of the hash.
    tags: Vec<u8>,
    ids: Vec<PatternId>,
    len: usize,
    /// A pattern's first slot is its hash shifted right by this: the top bits of
    /// the Fx hash are the well mixed ones.
    shift: u32,
}

/// Whether the builder interns `pattern`: the kinds Java keeps in its
/// `PatternInterner` (choice, group, interleave, oneOrMore, after).
pub(crate) fn is_interned_kind(pattern: Pattern) -> bool {
    matches!(
        pattern,
        Pattern::Choice(..)
            | Pattern::Group(..)
            | Pattern::Interleave(..)
            | Pattern::OneOrMore(_)
            | Pattern::After(..)
    )
}

fn hash_of(pattern: Pattern) -> u64 {
    let mut h = FxHasher::default();
    pattern.hash(&mut h);
    h.finish()
}

fn tag_of(hash: u64) -> u8 {
    0x80 | (hash >> 32) as u8
}

impl Interner {
    /// The slot of `pattern`, or the free slot where it goes.
    fn find(&self, nodes: &[PatternNode], pattern: Pattern, hash: u64) -> Result<usize, usize> {
        let tag = tag_of(hash);
        let mask = self.tags.len() - 1;
        let mut i = (hash >> self.shift) as usize;
        loop {
            match self.tags[i] {
                EMPTY_TAG => return Err(i),
                t if t == tag && nodes[self.ids[i].0 as usize].pattern == pattern => return Ok(i),
                _ => i = (i + 1) & mask,
            }
        }
    }

    pub(crate) fn get(&self, nodes: &[PatternNode], pattern: Pattern) -> Option<PatternId> {
        if self.len == 0 {
            return None;
        }
        let i = self.find(nodes, pattern, hash_of(pattern)).ok()?;
        Some(self.ids[i])
    }

    /// Maps `pattern`, the pattern of node `id`, to `id`, in place of any id it had.
    pub(crate) fn insert(&mut self, nodes: &[PatternNode], pattern: Pattern, id: PatternId) {
        if (self.len + 1) * 8 > self.tags.len() * 7 {
            self.resize(nodes, (self.tags.len() * 2).max(MIN_SLOTS));
        }
        let hash = hash_of(pattern);
        match self.find(nodes, pattern, hash) {
            Ok(i) => self.ids[i] = id,
            Err(i) => {
                self.tags[i] = tag_of(hash);
                self.ids[i] = id;
                self.len += 1;
            }
        }
    }

    /// Interns again the interned kinds of `nodes`, with the room they need only.
    pub(crate) fn rebuild(&mut self, nodes: &[PatternNode]) {
        let count = nodes.iter().filter(|n| is_interned_kind(n.pattern)).count();
        *self = Self::default();
        self.resize(
            nodes,
            (count * 8 / 7 + 1).next_power_of_two().max(MIN_SLOTS),
        );
        for (i, node) in nodes.iter().enumerate() {
            if is_interned_kind(node.pattern) {
                self.insert(nodes, node.pattern, PatternId(i as u32));
            }
        }
    }

    /// Moves the ids to a table of `slots` slots, a power of two.
    fn resize(&mut self, nodes: &[PatternNode], slots: usize) {
        let tags = std::mem::replace(&mut self.tags, vec![EMPTY_TAG; slots]);
        let ids = std::mem::replace(&mut self.ids, vec![PatternId(0); slots]);
        let mask = slots - 1;
        self.shift = 64 - slots.trailing_zeros();
        for (tag, id) in tags.into_iter().zip(ids) {
            if tag != EMPTY_TAG {
                let mut i = (hash_of(nodes[id.0 as usize].pattern) >> self.shift) as usize;
                while self.tags[i] != EMPTY_TAG {
                    i = (i + 1) & mask;
                }
                self.tags[i] = tag;
                self.ids[i] = id;
            }
        }
    }
}
