//! A regular expression over chars, evaluated as the set of end positions.

#[cfg(test)]
use std::collections::BTreeSet;

#[derive(Clone)]
pub(super) enum Re {
    /// ASCII literal, compared case-insensitively.
    Lit(&'static str),
    Set(fn(char) -> bool),
    Seq(Vec<Re>),
    Alt(Vec<Re>),
    Star(Box<Re>),
    Opt(Box<Re>),
}

pub(super) fn lit(s: &'static str) -> Re {
    Re::Lit(s)
}
pub(super) fn set(f: fn(char) -> bool) -> Re {
    Re::Set(f)
}
pub(super) fn seq<const N: usize>(v: [Re; N]) -> Re {
    Re::Seq(v.into())
}
pub(super) fn alt<const N: usize>(v: [Re; N]) -> Re {
    Re::Alt(v.into())
}
pub(super) fn star(r: Re) -> Re {
    Re::Star(Box::new(r))
}
pub(super) fn opt(r: Re) -> Re {
    Re::Opt(Box::new(r))
}
pub(super) fn plus(r: Re) -> Re {
    seq([r.clone(), star(r)])
}
pub(super) fn lits<const N: usize>(v: [&'static str; N]) -> Re {
    Re::Alt(v.into_iter().map(Re::Lit).collect())
}

#[cfg(test)]
fn merge(into: &mut Vec<usize>) {
    into.sort_unstable();
    into.dedup();
}

/// The reference semantics the lexer's DFA must reproduce.
#[cfg(test)]
impl Re {
    /// End positions of every match starting at one of `starts`; `reach`
    /// records the furthest char any partial match consumed.
    pub(super) fn run(&self, s: &[char], starts: &[usize], reach: &mut usize) -> Vec<usize> {
        match self {
            Re::Lit(l) => {
                let mut out = Vec::new();
                for &i in starts {
                    let mut k = 0;
                    for b in l.bytes() {
                        match s.get(i + k) {
                            Some(&c) if c.is_ascii() && (c as u8).eq_ignore_ascii_case(&b) => {
                                k += 1
                            }
                            _ => break,
                        }
                    }
                    *reach = (*reach).max(i + k);
                    if k == l.len() {
                        out.push(i + k);
                    }
                }
                out
            }
            Re::Set(f) => {
                let mut out = Vec::new();
                for &i in starts {
                    if s.get(i).is_some_and(|&c| f(c)) {
                        *reach = (*reach).max(i + 1);
                        out.push(i + 1);
                    }
                }
                out
            }
            Re::Seq(parts) => {
                let mut cur = starts.to_vec();
                for p in parts {
                    if cur.is_empty() {
                        break;
                    }
                    cur = p.run(s, &cur, reach);
                    merge(&mut cur);
                }
                cur
            }
            Re::Alt(parts) => {
                let mut out = Vec::new();
                for p in parts {
                    out.extend(p.run(s, starts, reach));
                }
                merge(&mut out);
                out
            }
            Re::Opt(r) => {
                let mut out = starts.to_vec();
                out.extend(r.run(s, starts, reach));
                merge(&mut out);
                out
            }
            Re::Star(r) => {
                // Each round only adds new positions, so the total work is
                // linear in the number of distinct end positions.
                let mut out: BTreeSet<usize> = starts.iter().copied().collect();
                let mut frontier: Vec<usize> = out.iter().copied().collect();
                while !frontier.is_empty() {
                    let mut next = r.run(s, &frontier, reach);
                    next.retain(|&p| out.insert(p));
                    next.sort_unstable();
                    frontier = next;
                }
                out.into_iter().collect()
            }
        }
    }
}
