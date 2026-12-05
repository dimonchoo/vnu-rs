//! Jing's `ValidatorPatternBuilder` and `PatternMemo`: the builder the validator
//! derives patterns with, and the per-pattern memo of derivatives.

use crate::data_deriv::DataDerivType;
use crate::datatype::{Datatype, DatatypeLibraryFactory};
use crate::fx_hash::{FxHashMap, FxHashSet};
use crate::name::Name;
use crate::pattern::*;
use crate::pattern_builder::*;
use crate::schema::Schema;

/// `PatternMemo`. Java keeps one memo object per pattern; here the memo of pattern
/// `p` is `memos[p]`, and the memoized derivatives are pattern ids, [`UNSET`] until
/// computed. The memos keyed by a name are in the builder's tables. Most memos get
/// no data derivative type and share their name filter with many others, so both
/// are indexes into tables of the builder, [`NO_INDEX`] until computed.
#[derive(Debug, Clone, Copy)]
pub(crate) struct PatternMemo {
    pub end_attributes: PatternId,
    pub text_only: PatternId,
    pub end_tag_deriv: PatternId,
    pub mixed_text_deriv: PatternId,
    pub ignore_missing_attributes: PatternId,
    /// Index in `data_deriv_types`, or the kind alone (see `KIND_ONLY`).
    pub data_deriv_type: u32,
    /// Index in `name_filters`. See `may_start`.
    pub name_filter: u32,
}

/// A memoized derivative not computed yet.
pub(crate) const UNSET: PatternId = PatternId(u32::MAX);
/// A memo index not set yet.
pub(crate) const NO_INDEX: u32 = u32::MAX;

impl Default for PatternMemo {
    fn default() -> Self {
        Self {
            end_attributes: UNSET,
            text_only: UNSET,
            end_tag_deriv: UNSET,
            mixed_text_deriv: UNSET,
            ignore_missing_attributes: UNSET,
            data_deriv_type: NO_INDEX,
            name_filter: NO_INDEX,
        }
    }
}

pub struct ValidatorPatternBuilder {
    pub pb: PatternBuilder,
    pub(crate) memos: Vec<PatternMemo>,
    /// The memos keyed by a name (`startTagOpenDeriv`, `startTagOpenRecoverDeriv`,
    /// `startAttributeDeriv`), one table each for all the patterns: a table per
    /// pattern costs an allocation and a few rehashes for a name or two.
    start_tag_open_memo: FxHashMap<(PatternId, Name), PatternId>,
    start_tag_open_recover_memo: FxHashMap<(PatternId, Name), PatternId>,
    start_attribute_memo: FxHashMap<(PatternId, Name), PatternId>,
    /// `choiceMap` of `NoteChoicesFunction` / `RemoveChoicesFunction`.
    choice_map: FxHashSet<PatternId>,
    pub(crate) datatypes: Vec<Box<dyn Datatype>>,
    /// `ValuePattern.getValue()`: the values of the schema's literals.
    pub(crate) values: Vec<Option<String>>,
    /// The memos' data derivative types.
    pub(crate) data_deriv_types: Vec<DataDerivType>,
    /// The memos' value tables of `ValueDataDerivType`, by pattern (see
    /// `clear_value_tables`).
    pub(crate) value_tables: FxHashMap<PatternId, FxHashMap<String, PatternId>>,
    /// The distinct name filters of the memos, and their indexes.
    pub(crate) name_filters: Vec<[u64; 4]>,
    pub(crate) name_filter_ids: FxHashMap<[u64; 4], u32>,
    base_len: usize,
    base_namespaces: usize,
    base_names: usize,
}

impl ValidatorPatternBuilder {
    pub fn new(schema: &Schema, factory: &dyn DatatypeLibraryFactory) -> Self {
        let pb = schema.pb.clone();
        let datatypes: Vec<Box<dyn Datatype>> = pb
            .datatypes
            .iter()
            .map(|dt| factory.create_datatype(dt))
            .collect();
        let values = pb
            .values
            .iter()
            .map(|(dt, lexical)| datatypes[dt.0 as usize].create_value(lexical))
            .collect();
        let base_len = pb.len();
        let base_namespaces = pb.names.namespaces().len();
        let base_names = pb.names.len();
        Self {
            pb,
            memos: Vec::new(),
            start_tag_open_memo: FxHashMap::default(),
            start_tag_open_recover_memo: FxHashMap::default(),
            start_attribute_memo: FxHashMap::default(),
            choice_map: FxHashSet::default(),
            datatypes,
            values,
            data_deriv_types: Vec::new(),
            value_tables: FxHashMap::default(),
            name_filters: Vec::new(),
            name_filter_ids: FxHashMap::default(),
            base_len,
            base_namespaces,
            base_names,
        }
    }

    /// Patterns made while validating, beyond the schema's.
    pub fn made_patterns(&self) -> usize {
        self.pb.len() - self.base_len
    }

    /// Called between documents. Java builds a new builder per document; here the
    /// memos are kept as a cache, except the ones keyed by attribute values, and
    /// everything made while validating is dropped when `over_budget` or once
    /// there are more than `max_names` names. Returns whether it was dropped.
    pub fn reset(&mut self, over_budget: bool, max_names: usize) -> bool {
        self.clear_value_tables();
        let reset = over_budget || self.pb.names.len() > self.base_names + max_names;
        if reset {
            self.pb.truncate(self.base_len);
            self.pb
                .names
                .truncate(self.base_namespaces, self.base_names);
            self.memos.clear();
            self.start_tag_open_memo.clear();
            self.start_tag_open_recover_memo.clear();
            self.start_attribute_memo.clear();
            self.data_deriv_types.clear();
            self.name_filters.clear();
            self.name_filter_ids.clear();
            // Else the tables keep the size they grew to, which other validators
            // of the process may need.
            self.pb.shrink_to(self.base_len);
            self.memos.shrink_to(self.base_len);
            self.data_deriv_types.shrink_to_fit();
            self.name_filters.shrink_to_fit();
            self.name_filter_ids.shrink_to_fit();
            self.start_tag_open_memo.shrink_to_fit();
            self.start_tag_open_recover_memo.shrink_to_fit();
            self.start_attribute_memo.shrink_to_fit();
        }
        reset
    }

    #[inline]
    pub(crate) fn memo(&mut self, p: PatternId) -> &mut PatternMemo {
        let i = p.0 as usize;
        if self.memos.len() <= i {
            self.memos
                .resize_with(self.pb.len().max(i + 1), PatternMemo::default);
        }
        &mut self.memos[i]
    }

    pub fn make_after(&mut self, p1: PatternId, p2: PatternId) -> PatternId {
        self.pb.intern(Pattern::After(p1, p2))
    }

    pub fn make_group(&mut self, p1: PatternId, p2: PatternId) -> PatternId {
        self.pb.make_group(p1, p2)
    }

    pub fn make_interleave(&mut self, p1: PatternId, p2: PatternId) -> PatternId {
        self.pb.make_interleave(p1, p2)
    }

    pub fn make_one_or_more(&mut self, p: PatternId) -> PatternId {
        self.pb.make_one_or_more_base(p)
    }

    pub fn make_optional(&mut self, p: PatternId) -> PatternId {
        self.make_choice(p, EMPTY)
    }

    /// `ValidatorPatternBuilder.makeChoice`.
    pub fn make_choice(&mut self, p1: PatternId, mut p2: PatternId) -> PatternId {
        if p1 == p2 {
            return p1;
        }
        if p1 == NOT_ALLOWED {
            return p2;
        }
        if p2 == NOT_ALLOWED {
            return p1;
        }
        let p1_choice = matches!(self.pb.pattern(p1), Pattern::Choice(..));
        let p2_choice = matches!(self.pb.pattern(p2), Pattern::Choice(..));
        if !p1_choice {
            if self.pb.contains_choice(p2, p1) {
                return p2;
            }
        } else if !p2_choice {
            if self.pb.contains_choice(p1, p2) {
                return p1;
            }
        } else {
            self.note_choices(p1);
            p2 = self.remove_choices(p2);
            self.choice_map.clear();
        }
        if let (Pattern::After(a1, a2), Pattern::After(b1, b2)) =
            (self.pb.pattern(p1), self.pb.pattern(p2))
        {
            if a1 == b1 {
                let c = self.make_choice(a2, b2);
                return self.make_after(a1, c);
            }
            if a1 == NOT_ALLOWED {
                return p2;
            }
            if b1 == NOT_ALLOWED {
                return p1;
            }
            if a2 == b2 {
                let c = self.make_choice(a1, b1);
                return self.make_after(c, a2);
            }
        }
        self.pb.make_choice_base(p1, p2)
    }

    /// `NoteChoicesFunction`.
    fn note_choices(&mut self, p: PatternId) {
        match self.pb.pattern(p) {
            Pattern::Choice(p1, p2) => {
                self.note_choices(p1);
                self.note_choices(p2);
            }
            _ => {
                self.choice_map.insert(p);
            }
        }
    }

    /// `RemoveChoicesFunction`.
    fn remove_choices(&mut self, p: PatternId) -> PatternId {
        match self.pb.pattern(p) {
            Pattern::Choice(o1, o2) => {
                let p1 = self.remove_choices(o1);
                let p2 = self.remove_choices(o2);
                if p1 == o1 && p2 == o2 {
                    return p;
                }
                if p1 == NOT_ALLOWED {
                    return p2;
                }
                if p2 == NOT_ALLOWED {
                    return p1;
                }
                self.pb.intern(Pattern::Choice(p1, p2))
            }
            _ => {
                if self.choice_map.contains(&p) {
                    NOT_ALLOWED
                } else {
                    p
                }
            }
        }
    }

    // ------------------------------------------------------------------- memo

    /// `PatternMemo.endAttributes()`.
    pub fn end_attributes(&mut self, p: PatternId) -> PatternId {
        let r = self.memo(p).end_attributes;
        if r != UNSET {
            return r;
        }
        let r = self.end_attributes_function(p);
        self.memo(p).end_attributes = r;
        r
    }

    /// `PatternMemo.ignoreMissingAttributes()`.
    pub fn ignore_missing_attributes(&mut self, p: PatternId) -> PatternId {
        let r = self.memo(p).ignore_missing_attributes;
        if r != UNSET {
            return r;
        }
        let r = self.ignore_missing_attributes_function(p);
        self.memo(p).ignore_missing_attributes = r;
        r
    }

    /// `PatternMemo.textOnly()`.
    pub fn text_only(&mut self, p: PatternId) -> PatternId {
        let r = self.memo(p).text_only;
        if r != UNSET {
            return r;
        }
        let r = self.text_only_function(p);
        self.memo(p).text_only = r;
        r
    }

    /// `PatternMemo.endTagDeriv()`.
    pub fn end_tag_deriv(&mut self, p: PatternId) -> PatternId {
        let r = self.memo(p).end_tag_deriv;
        if r != UNSET {
            return r;
        }
        let r = self.end_tag_deriv_function(p);
        self.memo(p).end_tag_deriv = r;
        r
    }

    /// `PatternMemo.mixedTextDeriv()`.
    pub fn mixed_text_deriv(&mut self, p: PatternId) -> PatternId {
        let r = self.memo(p).mixed_text_deriv;
        if r != UNSET {
            return r;
        }
        let r = self.mixed_text_deriv_function(p);
        self.memo(p).mixed_text_deriv = r;
        r
    }

    /// `PatternMemo.startTagOpenDeriv(Name)`.
    pub fn start_tag_open_deriv(&mut self, p: PatternId, name: Name) -> PatternId {
        if !self.may_start(p, name) {
            return NOT_ALLOWED;
        }
        if let Some(&r) = self.start_tag_open_memo.get(&(p, name)) {
            return r;
        }
        let r = self.start_tag_open_deriv_function(p, name);
        self.start_tag_open_memo.insert((p, name), r);
        r
    }

    /// `PatternMemo.startTagOpenRecoverDeriv(Name)`.
    pub fn start_tag_open_recover_deriv(&mut self, p: PatternId, name: Name) -> PatternId {
        if !self.may_start(p, name) {
            return NOT_ALLOWED;
        }
        if let Some(&r) = self.start_tag_open_recover_memo.get(&(p, name)) {
            return r;
        }
        let r = self.start_tag_open_recover_deriv_function(p, name);
        self.start_tag_open_recover_memo.insert((p, name), r);
        r
    }

    /// `PatternMemo.startAttributeDeriv(Name)`.
    pub fn start_attribute_deriv(&mut self, p: PatternId, name: Name) -> PatternId {
        if !self.may_start(p, name) {
            return NOT_ALLOWED;
        }
        if let Some(&r) = self.start_attribute_memo.get(&(p, name)) {
            return r;
        }
        let r = self.start_attribute_deriv_function(p, name);
        self.start_attribute_memo.insert((p, name), r);
        r
    }

    /// `PatternMemo.recoverAfter()` (not memoized in Java either).
    pub fn recover_after(&mut self, p: PatternId) -> PatternId {
        self.recover_after_function(p)
    }
}
