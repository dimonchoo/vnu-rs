//! `org.w3c.css.values.CssAnchor`: `anchor()` and `anchor-size()`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::find_ident;
use crate::values::{CssCheckableValue, CssExpression, CssValue, operator, types, variable_flag};

/// `anchor_sides`: the `anchor()` side keywords.
pub const ANCHOR_SIDES: &[&str] = &[
    "inside",
    "outside",
    "top",
    "left",
    "right",
    "bottom",
    "start",
    "end",
    "self-start",
    "self-end",
    "center",
];

/// `anchor_sizes`: the `anchor-size()` size keywords.
pub const ANCHOR_SIZES: &[&str] = &[
    "width",
    "height",
    "block",
    "inline",
    "self-block",
    "self-inline",
];

/// `isOneOf`, case-insensitive as `CssIdent` equality is.
/// Always a length. With a `var()` among the arguments, they are not checked.
#[derive(Clone, Debug, Default)]
pub struct CssAnchor {
    is_size: bool,
    arguments: Option<CssExpression>,
    contains_variable: bool,
}

impl CssAnchor {
    pub const TYPE: i32 = types::CSS_ANCHOR;

    pub fn new() -> CssAnchor {
        CssAnchor::default()
    }

    /// `new CssAnchor(ac, function, arguments)`.
    pub fn with_arguments(
        function: &str,
        arguments: Option<CssExpression>,
        ac: &ApplContext,
    ) -> Result<CssAnchor, InvalidParam> {
        let mut a = CssAnchor {
            is_size: function.to_lowercase().starts_with("anchor-size"),
            arguments,
            contains_variable: false,
        };
        if a.arguments
            .as_ref()
            .is_some_and(CssExpression::has_css_variable)
        {
            a.contains_variable = true;
        } else {
            a.check_arguments(ac)?;
        }
        Ok(a)
    }

    pub fn get_raw_type(&self) -> i32 {
        types::CSS_ANCHOR
    }

    pub fn get_type(&self) -> i32 {
        types::CSS_LENGTH
    }

    pub fn is_size(&self) -> bool {
        self.is_size
    }

    pub fn get_arguments(&self) -> Option<&CssExpression> {
        self.arguments.as_ref()
    }

    fn function_name(&self) -> &'static str {
        if self.is_size {
            "anchor-size()"
        } else {
            "anchor()"
        }
    }

    fn value_error(&self, val: &CssValue) -> InvalidParam {
        InvalidParam::new("value", &[&val.to_string(), self.function_name()])
    }

    /// `checkArguments`: `[name || side-or-size], fallback`.
    fn check_arguments(&mut self, ac: &ApplContext) -> Result<(), InvalidParam> {
        let mut got_name = false;
        let mut got_keyword = false;
        let mut got_fallback = false;
        let mut after_comma = false;
        let is_size = self.is_size;
        let Some(mut args) = self.arguments.take().filter(|a| a.get_count() != 0) else {
            if !is_size {
                return Err(InvalidParam::new("unrecognize", &[]));
            }
            return Ok(());
        };
        let count = args.get_count();
        args.starts();
        let result = (|| {
            while !args.end() {
                let Some(val) = args.get_value() else { break };
                let op = args.get_operator();
                let vt = val.get_type();
                // Java keeps the fallback check in two branches.
                #[allow(clippy::if_same_then_else)]
                if after_comma {
                    if got_fallback {
                        return Err(self.value_error(val));
                    }
                    self.check_fallback(val, ac)?;
                    got_fallback = true;
                } else if vt == types::CSS_DASHED_IDENT && !got_name {
                    got_name = true;
                } else if vt == types::CSS_IDENT
                    && !got_keyword
                    && find_ident(
                        val.get_ident()?,
                        if is_size { ANCHOR_SIZES } else { ANCHOR_SIDES },
                    )
                    .is_some()
                {
                    got_keyword = true;
                } else if !is_size && vt == types::CSS_PERCENTAGE && !got_keyword {
                    got_keyword = true;
                } else if is_size && !got_name && !got_keyword && count == 1 {
                    self.check_fallback(val, ac)?;
                    got_fallback = true;
                } else {
                    return Err(self.value_error(val));
                }
                args.next();
                if !args.end() {
                    if op == operator::COMMA && !after_comma {
                        after_comma = true;
                    } else if op != operator::SPACE || after_comma {
                        return Err(InvalidParam::new("operator", &[&op.to_string()]));
                    }
                }
            }
            args.starts();
            if !is_size && !got_keyword {
                return Err(InvalidParam::new("unrecognize", &[]));
            }
            if after_comma && !got_fallback {
                return Err(InvalidParam::new("unrecognize", &[]));
            }
            Ok(())
        })();
        self.arguments = Some(args);
        result
    }

    /// `checkFallback`: a length, a percentage or `0`.
    fn check_fallback(&self, val: &CssValue, ac: &ApplContext) -> Result<(), InvalidParam> {
        match val.get_type() {
            types::CSS_LENGTH | types::CSS_PERCENTAGE => Ok(()),
            types::CSS_NUMBER => val
                .get_checkable_value()?
                .check_equals_zero(ac, self.function_name()),
            _ => Err(self.value_error(val)),
        }
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        Err(InvalidParam::new("unrecognize", &[s]))
    }

    /// `get()`: `toString()`.
    pub fn get(&self) -> String {
        self.to_string()
    }
}

/// Positive, never zero, and the zero checks pass.
impl CssCheckableValue for CssAnchor {
    fn get_type(&self) -> i32 {
        CssAnchor::get_type(self)
    }
    variable_flag!();

    fn set_value(&mut self, _v: BigDecimal) {}

    fn is_positive(&self) -> bool {
        true
    }

    fn is_strictly_positive(&self) -> bool {
        true
    }

    fn is_zero(&self) -> bool {
        false
    }

    fn check_equals_zero_messages(
        &self,
        _ac: &ApplContext,
        _messages: &[&str],
    ) -> Result<(), InvalidParam> {
        Ok(())
    }

    fn warn_equals_zero(&self, _ac: &ApplContext, _callername: &str) -> bool {
        true
    }
}

impl fmt::Display for CssAnchor {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(if self.is_size {
            "anchor-size("
        } else {
            "anchor("
        })?;
        if let Some(a) = &self.arguments {
            f.write_str(&a.to_string_from_start())?;
        }
        f.write_str(")")
    }
}

/// Java compares the printed forms.
impl PartialEq for CssAnchor {
    fn eq(&self, other: &Self) -> bool {
        self.to_string() == other.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssDashedIdent, CssIdent, CssLength};

    fn anchor(function: &str, parts: Vec<(CssValue, char)>) -> Result<CssAnchor, InvalidParam> {
        let mut exp = CssExpression::new();
        for (v, op) in parts {
            exp.add_value(v);
            exp.set_operator(op);
        }
        CssAnchor::with_arguments(function, Some(exp), &ApplContext::default())
    }

    #[test]
    fn checks_arguments() {
        let ac = ApplContext::default();
        let id = |s: &str| CssValue::from(CssIdent::with_value(s));
        let mut name = CssDashedIdent::new();
        name.set("--a", &ac);
        let mut len = CssLength::new();
        len.set("1px", &ac).unwrap();

        let a = anchor(
            "anchor",
            vec![
                (name.clone().into(), ' '),
                (id("top"), ','),
                (len.clone().into(), ' '),
            ],
        )
        .unwrap();
        assert_eq!(a.to_string(), "anchor(--a top,1px)");
        assert_eq!(a.get_type(), types::CSS_LENGTH);

        let e = anchor("anchor", vec![(name.clone().into(), ' ')]).unwrap_err();
        assert_eq!(e.error_type, "unrecognize");
        let e = anchor("anchor", vec![(id("width"), ' ')]).unwrap_err();
        assert_eq!(e.error_type, "value");

        assert!(anchor("anchor-size", vec![(id("width"), ' ')]).is_ok());
        assert!(anchor("anchor-size", vec![(len.into(), ' ')]).is_ok());
        let e = CssAnchor::with_arguments("anchor", None, &ac).unwrap_err();
        assert_eq!(e.error_type, "unrecognize");
        let a = CssAnchor::with_arguments("anchor-size", None, &ac).unwrap();
        assert_eq!(a.to_string(), "anchor-size()");
    }
}
