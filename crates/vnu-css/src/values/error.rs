//! The errors value methods return: Java's `InvalidParamException` and the
//! runtime exceptions callers catch as plain `Exception`.

use std::fmt::{self, Display};

use crate::util::InvalidParam;

/// What a value method can throw: Java's `InvalidParamException`, or one of
/// the runtime exceptions (`ClassCastException("unknown")`, a
/// `NullPointerException`, ...) that callers catch as plain `Exception`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ValueError {
    Invalid(InvalidParam),
    /// `ClassCastException` with its message (always `unknown` here).
    ClassCast(String),
    /// Any other Java runtime exception, with its `getMessage()`.
    Java(String),
}

impl ValueError {
    /// `new ClassCastException("unknown")`.
    pub fn class_cast() -> ValueError {
        ValueError::ClassCast("unknown".to_string())
    }

    /// The `NullPointerException` Java throws on a missing value, where the
    /// caller expects any exception.
    pub fn null_pointer() -> ValueError {
        ValueError::Java(NULL_POINTER.to_string())
    }

    /// The helpful `NullPointerException` text for `<target>.getType()` on a
    /// null field, e.g. `npe_get_type("this.val2")`.
    pub fn npe_get_type(target: &str) -> ValueError {
        ValueError::Java(format!(
            "Cannot invoke \"org.w3c.css.values.CssValue.getType()\" because \"{target}\" is null"
        ))
    }

    /// The `InvalidParamException` inside, if that is what this is.
    pub fn invalid(&self) -> Option<&InvalidParam> {
        match self {
            ValueError::Invalid(e) => Some(e),
            _ => None,
        }
    }
}

impl From<InvalidParam> for ValueError {
    fn from(e: InvalidParam) -> Self {
        ValueError::Invalid(e)
    }
}

/// Lets code that returns `InvalidParamException` use `?` on a value
/// method: the runtime exceptions keep their Java class name.
impl From<ValueError> for InvalidParam {
    fn from(e: ValueError) -> Self {
        match e {
            ValueError::Invalid(e) => e,
            ValueError::ClassCast(m) => InvalidParam::runtime("java.lang.ClassCastException", m),
            ValueError::Java(m) => InvalidParam::runtime("java.lang.RuntimeException", m),
        }
    }
}

impl fmt::Display for ValueError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ValueError::Invalid(e) => f.write_str(&e.message),
            ValueError::ClassCast(m) | ValueError::Java(m) => f.write_str(m),
        }
    }
}

const NULL_POINTER: &str = "java.lang.NullPointerException";

/// The `NullPointerException` Java throws on a missing value, where the
/// caller expects an `InvalidParamException`.
pub fn null_pointer() -> InvalidParam {
    InvalidParam::runtime(NULL_POINTER, "")
}

/// The `IndexOutOfBoundsException` of `list.get(0)` on an empty list.
pub fn empty_list_get() -> InvalidParam {
    InvalidParam::runtime(
        "java.lang.IndexOutOfBoundsException",
        "Index 0 out of bounds for length 0",
    )
}

/// `new InvalidParamException("value", val, caller, ac)`.
pub fn value_error(val: &dyn Display, caller: &str) -> InvalidParam {
    InvalidParam::new("value", &[&val.to_string(), caller])
}

/// `new InvalidParamException("operator", Character.toString(op), ac)`.
pub fn operator_error(op: char) -> InvalidParam {
    InvalidParam::new("operator", &[&op.to_string()])
}

/// `new InvalidParamException("unrecognize", ac)`.
pub fn unrecognize() -> InvalidParam {
    InvalidParam::new("unrecognize", &[])
}
