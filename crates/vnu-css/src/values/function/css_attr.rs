//! `org.w3c.css.values.CssAttr`: `attr(name type, fallback)`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::{
    CssAngle, CssCheckableValue, CssExpression, CssFrequency, CssIdent, CssLength, CssNumber,
    CssPercentage, CssTime, CssValue, ValueError, operator, types, variable_flag,
};
use crate::values::{null_pointer, or_null};

/// `typeMap`: the `attr()` type keywords and units, with the type each
/// gives. Lookup is case-insensitive, as `CssIdent` equality is.
const TYPE_MAP: &[(&str, i32)] = &[
    ("color", types::CSS_COLOR),
    ("string", types::CSS_STRING),
    ("url", types::CSS_URL),
    ("integer", types::CSS_NUMBER),
    ("number", types::CSS_NUMBER),
    ("%", types::CSS_PERCENTAGE),
    ("length", types::CSS_LENGTH),
    ("em", types::CSS_LENGTH),
    ("ex", types::CSS_LENGTH),
    ("ch", types::CSS_LENGTH),
    ("rem", types::CSS_LENGTH),
    ("vw", types::CSS_LENGTH),
    ("vh", types::CSS_LENGTH),
    ("vmin", types::CSS_LENGTH),
    ("vmax", types::CSS_LENGTH),
    ("mm", types::CSS_LENGTH),
    ("cm", types::CSS_LENGTH),
    ("q", types::CSS_LENGTH),
    ("in", types::CSS_LENGTH),
    ("pt", types::CSS_LENGTH),
    ("pc", types::CSS_LENGTH),
    ("px", types::CSS_LENGTH),
    ("angle", types::CSS_ANGLE),
    ("deg", types::CSS_ANGLE),
    ("rad", types::CSS_ANGLE),
    ("grad", types::CSS_ANGLE),
    ("turn", types::CSS_ANGLE),
    ("time", types::CSS_TIME),
    ("ms", types::CSS_TIME),
    ("s", types::CSS_TIME),
    ("frequency", types::CSS_FREQUENCY),
    ("Hz", types::CSS_FREQUENCY),
    ("kHz", types::CSS_FREQUENCY),
];

#[derive(Clone, Debug)]
pub struct CssAttr {
    computed_type: i32,
    value: Option<CssValue>,
    value_type: Option<CssValue>,
    fallback_value: Option<CssValue>,
    contains_variable: bool,
}

impl Default for CssAttr {
    fn default() -> Self {
        CssAttr::new()
    }
}

/// Java prints a null value as `null`.
impl CssAttr {
    pub const TYPE: i32 = types::CSS_ATTR;

    pub fn new() -> CssAttr {
        CssAttr {
            computed_type: types::CSS_UNKNOWN,
            value: None,
            value_type: None,
            fallback_value: None,
            contains_variable: false,
        }
    }

    pub fn get_raw_type(&self) -> i32 {
        types::CSS_ATTR
    }

    pub fn get_type(&self) -> i32 {
        if self.computed_type == types::CSS_UNKNOWN {
            return types::CSS_ATTR;
        }
        self.computed_type
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        Err(InvalidParam::new("unrecognize", &[s]))
    }

    /// `setValue(CssExpression, ac)`: reads the `attr()` arguments.
    pub fn set_value_expression(
        &mut self,
        exp: &mut CssExpression,
        ac: &ApplContext,
    ) -> Result<(), InvalidParam> {
        if exp.get_count() > 3 {
            return Err(InvalidParam::new("unrecognize", &[]));
        }
        let Some(val) = exp.get_value() else {
            return Err(null_pointer());
        };
        let mut op = exp.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(InvalidParam::new("value", &[&val.to_string(), "attr()"]));
        }
        self.value = Some(val.clone());
        self.computed_type = types::CSS_STRING;
        exp.next();
        while !exp.end() {
            let Some(val) = exp.get_value() else { break };
            match op {
                operator::SPACE => {
                    if self.fallback_value.is_some() || self.value_type.is_some() {
                        return Err(InvalidParam::new("unrecognize", &[]));
                    }
                    if val.get_type() != types::CSS_IDENT {
                        return Err(InvalidParam::new("value", &[&val.to_string(), "attr()"]));
                    }
                    self.computed_type = check_type(val.get_ident()?)?;
                    self.value_type = Some(val.clone());
                }
                operator::COMMA => {
                    let fb_type = val.get_type();
                    self.fallback_value = Some(val.clone());
                    if fb_type != self.computed_type {
                        if fb_type == types::CSS_NUMBER {
                            val.get_checkable_value()?.check_equals_zero(ac, "")?;
                        }
                        let numeric = matches!(
                            self.computed_type,
                            types::CSS_LENGTH
                                | types::CSS_ANGLE
                                | types::CSS_FREQUENCY
                                | types::CSS_NUMBER
                                | types::CSS_TIME
                        );
                        if !(numeric
                            && (fb_type == types::CSS_PERCENTAGE || fb_type == types::CSS_NUMBER))
                        {
                            return Err(InvalidParam::new(
                                "typevaluemismatch",
                                &[&val.to_string(), &or_null(&self.value_type)],
                            ));
                        }
                    }
                }
                _ => return Err(InvalidParam::new("operator", &[&op.to_string()])),
            }
            op = exp.get_operator();
            exp.next();
        }
        Ok(())
    }

    /// `get()`: `toString()`.
    pub fn get(&self) -> String {
        self.to_string()
    }

    // Java's getters check the type, then throw anyway.
    pub fn get_length(&self) -> Result<CssLength, ValueError> {
        Err(ValueError::class_cast())
    }

    pub fn get_percentage(&self) -> Result<CssPercentage, ValueError> {
        Err(ValueError::class_cast())
    }

    pub fn get_number(&self) -> Result<CssNumber, ValueError> {
        Err(ValueError::class_cast())
    }

    pub fn get_time(&self) -> Result<CssTime, ValueError> {
        Err(ValueError::class_cast())
    }

    pub fn get_angle(&self) -> Result<CssAngle, ValueError> {
        Err(ValueError::class_cast())
    }

    pub fn get_frequency(&self) -> Result<CssFrequency, ValueError> {
        Err(ValueError::class_cast())
    }
}

/// `_checkType`.
fn check_type(ident: &CssIdent) -> Result<i32, InvalidParam> {
    TYPE_MAP
        .iter()
        .find(|(k, _)| CssIdent::get_ident(k) == *ident)
        .map(|(_, t)| *t)
        .ok_or_else(|| InvalidParam::new("invalidtype", &[&ident.to_string(), "attr()"]))
}

/// The value is dynamic: the checks pass, `isPositive` and friends are false.
impl CssCheckableValue for CssAttr {
    fn get_type(&self) -> i32 {
        CssAttr::get_type(self)
    }
    variable_flag!();

    fn set_value(&mut self, _v: BigDecimal) {}

    fn is_positive(&self) -> bool {
        false
    }

    fn is_strictly_positive(&self) -> bool {
        false
    }

    fn is_zero(&self) -> bool {
        false
    }

    fn check_positiveness(&self, _ac: &ApplContext, _callername: &str) -> Result<(), InvalidParam> {
        Ok(())
    }

    fn check_strict_positiveness(
        &self,
        _ac: &ApplContext,
        _callername: &str,
    ) -> Result<(), InvalidParam> {
        Ok(())
    }

    /// Java only adds a `dynamic` warning.
    fn check_equals_zero(&self, _ac: &ApplContext, _callername: &str) -> Result<(), InvalidParam> {
        Ok(())
    }
}

impl fmt::Display for CssAttr {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "attr({}", or_null(&self.value))?;
        if let Some(t) = &self.value_type {
            write!(f, " {t}")?;
        }
        if let Some(fb) = &self.fallback_value {
            write!(f, ", {fb}")?;
        }
        f.write_str(")")
    }
}

/// Java compares the printed forms.
impl PartialEq for CssAttr {
    fn eq(&self, other: &Self) -> bool {
        self.to_string() == other.to_string()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn attr(parts: &[(CssValue, char)]) -> Result<CssAttr, InvalidParam> {
        let mut exp = CssExpression::new();
        for (v, op) in parts {
            exp.add_value(v.clone());
            exp.set_operator(*op);
        }
        exp.starts();
        let mut a = CssAttr::new();
        a.set_value_expression(&mut exp, &ApplContext::default())?;
        Ok(a)
    }

    #[test]
    fn parses_arguments() {
        let ac = ApplContext::default();
        let id = |s: &str| CssValue::from(CssIdent::with_value(s));
        let a = attr(&[(id("data-x"), ' '), (id("PX"), ',')]).unwrap();
        assert_eq!(a.get_type(), types::CSS_LENGTH);
        assert_eq!(a.to_string(), "attr(data-x PX)");

        let mut zero = CssNumber::new();
        zero.set("0", &ac).unwrap();
        let a = attr(&[(id("w"), ' '), (id("em"), ','), (zero.into(), ' ')]).unwrap();
        assert_eq!(a.to_string(), "attr(w em, 0)");

        let e = attr(&[(id("w"), ' '), (id("foo"), ' ')]).unwrap_err();
        assert_eq!(e.error_type, "invalidtype");
        let e = attr(&[(id("w"), ','), (id("x"), ' ')]).unwrap_err();
        assert_eq!(e.error_type, "typevaluemismatch");
    }
}
