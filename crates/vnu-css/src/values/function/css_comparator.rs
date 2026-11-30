//! `org.w3c.css.values.CssComparator`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::string_utils::java_trim;
use crate::values::{CssExpression, fixed_type, types};

/// `CssComparator.Comp`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Comp {
    Ge,
    Le,
    Gt,
    Lt,
    Eq,
}

impl Comp {
    const ALL: [Comp; 5] = [Comp::Ge, Comp::Le, Comp::Gt, Comp::Lt, Comp::Eq];

    pub fn as_str(self) -> &'static str {
        match self {
            Comp::Ge => ">=",
            Comp::Le => "<=",
            Comp::Gt => ">",
            Comp::Lt => "<",
            Comp::Eq => "=",
        }
    }

    /// `Comp.resolve(s)`.
    pub fn resolve(s: &str) -> Option<Comp> {
        Comp::ALL.into_iter().find(|c| c.as_str() == s)
    }
}

impl fmt::Display for Comp {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// A comparator in a media range (`width >= 600px`), with the value
/// expression it applies to.
#[derive(Clone, Debug, Default)]
pub struct CssComparator {
    /// Java's null prints as `null`.
    value: Option<Comp>,
    /// Java's null parameters are an empty expression here.
    parameters: CssExpression,
}

fixed_type!(CssComparator, types::CSS_COMPARATOR);

impl CssComparator {
    pub fn new() -> CssComparator {
        CssComparator::default()
    }

    /// `checkCompatibility(first, second)`: `=` cannot be combined.
    pub fn check_compatibility(first: &CssComparator, second: &CssComparator) -> bool {
        first.value != Some(Comp::Eq) && second.value != Some(Comp::Eq)
    }

    /// `checkUsefulness(first, second)`: both must point the same way.
    pub fn check_usefulness(first: &CssComparator, second: &CssComparator) -> bool {
        match first.value {
            Some(Comp::Ge | Comp::Gt) => matches!(second.value, Some(Comp::Ge | Comp::Gt)),
            Some(Comp::Le | Comp::Lt) => matches!(second.value, Some(Comp::Le | Comp::Lt)),
            _ => false,
        }
    }

    /// `set(s, ex, ac)`.
    pub fn set_with_parameters(
        &mut self,
        s: &str,
        ex: CssExpression,
        ac: &ApplContext,
    ) -> Result<(), InvalidParam> {
        self.set(s, ac)?;
        self.parameters = ex;
        Ok(())
    }

    /// `set(s, ac)`.
    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        let Some(c) = Comp::resolve(java_trim(s)) else {
            return Err(InvalidParam::new("value", &[s]));
        };
        self.value = Some(c);
        Ok(())
    }

    pub fn get_comp(&self) -> Option<Comp> {
        self.value
    }

    pub fn get_parameters(&self) -> &CssExpression {
        &self.parameters
    }

    pub fn get_parameters_mut(&mut self) -> &mut CssExpression {
        &mut self.parameters
    }

    pub fn set_parameters(&mut self, nex: CssExpression) {
        self.parameters = nex;
    }
}

impl fmt::Display for CssComparator {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self.value {
            Some(c) => f.write_str(c.as_str()),
            None => f.write_str("null"),
        }
    }
}

/// Java's `equals` compares the other object to its `Comp`, so it is
/// always false.
impl PartialEq for CssComparator {
    fn eq(&self, _other: &Self) -> bool {
        false
    }
}
