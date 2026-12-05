//! The token table compiled into one automaton: a Thompson NFA over all
//! tokens, turned into a DFA lazily, one state at a time, as input needs it.
//!
//! A DFA state is the set of NFA states alive after the chars read so far, so
//! walking it gives what running every token's [`Re`] from the same start
//! gives: the longest match (ties go to the token declared first) and, when
//! nothing matches, how far any partial match got.

use super::re::Re;
use super::tokens::tokens;
use std::cell::RefCell;
use std::collections::HashMap;

enum Node {
    /// One ASCII byte, compared case-insensitively.
    Byte(u8, u32),
    Set(fn(char) -> bool, u32),
    /// Empty moves to every target.
    Eps(Vec<u32>),
    /// The end of the token at this index of [`tokens`].
    Match(u32),
}

/// The char every non-ASCII char stands for: no token tells non-ASCII chars
/// apart (checked by a test over all of them).
const NON_ASCII: char = '\u{80}';
const DEAD: u32 = 0;
const UNKNOWN: u32 = u32::MAX;
const NO_MATCH: u32 = u32::MAX;

struct Dfa {
    nodes: Vec<Node>,
    /// Input class of each ASCII char; non-ASCII chars are class `classes`.
    class: [u8; 128],
    /// A char of each class.
    sample: Vec<char>,
    /// The NFA states (consuming or matching ones) of each DFA state.
    sets: Vec<Box<[u32]>>,
    ids: HashMap<Box<[u32]>, u32>,
    /// Lowest token index the state accepts, or [`NO_MATCH`].
    accept: Vec<u32>,
    /// `sets.len() * sample.len()` targets, [`UNKNOWN`] until computed.
    next: Vec<u32>,
    start: u32,
    /// Scratch for [`Dfa::closure`], all false between calls.
    seen: Vec<bool>,
}

impl Node {
    fn accepts(&self, c: char) -> Option<u32> {
        match *self {
            Node::Byte(b, to) if c.is_ascii() && (c as u8).eq_ignore_ascii_case(&b) => Some(to),
            Node::Set(f, to) if f(c) => Some(to),
            _ => None,
        }
    }
}

/// Appends the NFA of `re` going on to `to`; returns its entry.
fn compile(nodes: &mut Vec<Node>, re: &Re, to: u32) -> u32 {
    let mut push = |n: Node| {
        nodes.push(n);
        (nodes.len() - 1) as u32
    };
    match re {
        Re::Lit(l) => l.bytes().rev().fold(to, |to, b| push(Node::Byte(b, to))),
        Re::Set(f) => push(Node::Set(*f, to)),
        Re::Seq(parts) => parts.iter().rev().fold(to, |to, p| compile(nodes, p, to)),
        Re::Alt(parts) => {
            let entries = parts.iter().map(|p| compile(nodes, p, to)).collect();
            nodes.push(Node::Eps(entries));
            (nodes.len() - 1) as u32
        }
        Re::Opt(r) => {
            let body = compile(nodes, r, to);
            nodes.push(Node::Eps(vec![body, to]));
            (nodes.len() - 1) as u32
        }
        Re::Star(r) => {
            nodes.push(Node::Eps(Vec::new()));
            let lp = (nodes.len() - 1) as u32;
            let body = compile(nodes, r, lp);
            nodes[lp as usize] = Node::Eps(vec![body, to]);
            lp
        }
    }
}

impl Dfa {
    fn new() -> Dfa {
        let mut nodes = Vec::new();
        let entries: Vec<u32> = (0..tokens().len())
            .map(|i| {
                nodes.push(Node::Match(i as u32));
                let end = (nodes.len() - 1) as u32;
                compile(&mut nodes, &tokens()[i].1, end)
            })
            .collect();
        nodes.push(Node::Eps(entries));
        let entry = (nodes.len() - 1) as u32;

        // Two ASCII chars share a class when every node treats them alike,
        // that is when every distinct byte or set test does: thousands of
        // nodes share a few dozen tests.
        let mut tests: Vec<&Node> = Vec::new();
        for n in &nodes {
            let new = match n {
                Node::Byte(b, _) => !tests
                    .iter()
                    .any(|t| matches!(t, Node::Byte(x, _) if x.eq_ignore_ascii_case(b))),
                Node::Set(f, _) => !tests
                    .iter()
                    .any(|t| matches!(t, Node::Set(g, _) if std::ptr::fn_addr_eq(*f, *g))),
                _ => false,
            };
            if new {
                tests.push(n);
            }
        }
        let signature =
            |c: char| -> Vec<bool> { tests.iter().map(|n| n.accepts(c).is_some()).collect() };
        let mut sample = Vec::new();
        let mut sigs: Vec<Vec<bool>> = Vec::new();
        let mut class = [0u8; 128];
        for b in 0..128u8 {
            let sig = signature(b as char);
            class[b as usize] = match sigs.iter().position(|s| *s == sig) {
                Some(i) => i as u8,
                None => {
                    sigs.push(sig);
                    sample.push(b as char);
                    (sample.len() - 1) as u8
                }
            };
        }
        sample.push(NON_ASCII);

        let n = nodes.len();
        let mut dfa = Dfa {
            nodes,
            class,
            sample,
            sets: Vec::new(),
            ids: HashMap::new(),
            accept: Vec::new(),
            next: Vec::new(),
            start: DEAD,
            seen: vec![false; n],
        };
        dfa.state(Box::new([]));
        let start = dfa.closure(&[entry]);
        dfa.start = dfa.state(start);
        dfa
    }

    /// The consuming and matching NFA states reachable from `from` by empty
    /// moves, sorted.
    fn closure(&mut self, from: &[u32]) -> Box<[u32]> {
        let mut out = Vec::new();
        let mut visited = Vec::new();
        let mut stack = from.to_vec();
        while let Some(s) = stack.pop() {
            if std::mem::replace(&mut self.seen[s as usize], true) {
                continue;
            }
            visited.push(s);
            match &self.nodes[s as usize] {
                Node::Eps(to) => stack.extend_from_slice(to),
                _ => out.push(s),
            }
        }
        for s in visited {
            self.seen[s as usize] = false;
        }
        out.sort_unstable();
        out.into_boxed_slice()
    }

    /// The id of the DFA state for `set`, added when new.
    fn state(&mut self, set: Box<[u32]>) -> u32 {
        if let Some(&id) = self.ids.get(&set) {
            return id;
        }
        let id = self.sets.len() as u32;
        let accept = set
            .iter()
            .filter_map(|&s| match self.nodes[s as usize] {
                Node::Match(t) => Some(t),
                _ => None,
            })
            .min()
            .unwrap_or(NO_MATCH);
        self.accept.push(accept);
        self.next
            .extend(std::iter::repeat_n(UNKNOWN, self.sample.len()));
        self.ids.insert(set.clone(), id);
        self.sets.push(set);
        id
    }

    fn step(&mut self, from: u32, class: usize) -> u32 {
        let slot = from as usize * self.sample.len() + class;
        let known = self.next[slot];
        if known != UNKNOWN {
            return known;
        }
        let c = self.sample[class];
        let targets: Vec<u32> = self.sets[from as usize]
            .iter()
            .filter_map(|&s| self.nodes[s as usize].accepts(c))
            .collect();
        let to = if targets.is_empty() {
            DEAD
        } else {
            let set = self.closure(&targets);
            self.state(set)
        };
        self.next[slot] = to;
        to
    }

    fn longest(&mut self, s: &[char], start: usize) -> Result<(usize, usize), usize> {
        let other = self.sample.len() - 1;
        let mut best = None;
        let mut state = self.start;
        let mut pos = start;
        while let Some(&c) = s.get(pos) {
            let class = match self.class.get(c as usize) {
                Some(&k) => k as usize,
                None => other,
            };
            state = self.step(state, class);
            if state == DEAD {
                break;
            }
            pos += 1;
            let t = self.accept[state as usize];
            if t != NO_MATCH {
                best = Some((t as usize, pos));
            }
        }
        best.ok_or(pos)
    }
}

thread_local! {
    static DFA: RefCell<Dfa> = RefCell::new(Dfa::new());
}

/// Longest match at `start`: `(index into tokens, end)`, or the furthest char
/// any partial match reached when nothing matches.
pub(super) fn longest(s: &[char], start: usize) -> Result<(usize, usize), usize> {
    DFA.with_borrow_mut(|dfa| dfa.longest(s, start))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn non_ascii_chars_are_one_class() {
        let mut sets: Vec<fn(char) -> bool> = Dfa::new()
            .nodes
            .iter()
            .filter_map(|n| match n {
                Node::Set(f, _) => Some(*f),
                _ => None,
            })
            .collect();
        sets.sort_by_key(|f| *f as usize);
        sets.dedup_by_key(|f| *f as usize);
        for f in sets {
            let want = f(NON_ASCII);
            assert!(('\u{80}'..=char::MAX).all(|c| f(c) == want));
        }
    }
}
