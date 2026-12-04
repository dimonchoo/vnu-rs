//! `org.w3c.css.values`: the CSS value classes.
//!
//! Java's class hierarchy becomes the [`CssValue`] enum, one variant per
//! concrete class. `CssCheckableValue` becomes a trait that the numeric-like
//! values implement. Method names are Java's in snake case; `Display` prints
//! exactly what Java's `toString()` prints.
//!
//! Only the CSS3 code paths are ported (v.Nu always validates with profile
//! `css3svg`); the CSS1/CSS2/CSS21 branches are not.

use std::fmt;

mod macros;

pub mod color;
pub mod decimal;
pub mod image;
pub mod operator;
pub mod types;

mod checkable;
mod error;
mod function;
mod helpers;
mod ident;
mod list;
mod numeric;

pub use checkable::CssCheckableValue;
pub use error::{
    ValueError, empty_list_get, null_pointer, operator_error, unrecognize, value_error,
};
pub use helpers::{current_value, find_ident, value_is_ident};
pub(crate) use helpers::{
    int_number, is_checkable_type, is_ident, is_one_of, java_lower, java_lower_hash_code, need,
    need_val, or_null,
};
use macros::{
    checkable_variant, each_variant, from_boxed_value, from_value, numeric_getter,
    plain_checkable_variant,
};
pub(crate) use macros::{fixed_type, variable_flag};

pub use color::CssColor;
pub use decimal::BigDecimal;
pub use function::{
    Comp, CssAnchor, CssAttr, CssCalc, CssComparator, CssEnv, CssFunction, CssMathFunction,
    CssVariable, CssVariableDefinition,
};
pub use ident::{
    CssDashedIdent, CssHashIdent, CssIdent, CssString, CssURL, CssUnicodeRange, string_utils,
};
pub use image::CssImage;
pub use list::{CssANPlusB, CssBracket, CssExpression, CssLayerList, CssSwitch, CssValueList};
pub use numeric::{
    CssAngle, CssFlexibleLength, CssFrequency, CssLength, CssNumber, CssPercentage, CssRatio,
    CssResolution, CssSemitone, CssTime, CssVolume, units,
};

/// `org.w3c.css.values.CssValue`: one variant per concrete Java class.
#[derive(Clone, Debug, PartialEq)]
pub enum CssValue {
    Ident(CssIdent),
    String(CssString),
    Url(CssURL),
    Color(Box<CssColor>),
    Percentage(CssPercentage),
    Number(CssNumber),
    Length(CssLength),
    Angle(CssAngle),
    Time(CssTime),
    Frequency(CssFrequency),
    Resolution(CssResolution),
    Function(Box<CssFunction>),
    UnicodeRange(CssUnicodeRange),
    Ratio(Box<CssRatio>),
    Switch(CssSwitch),
    HashIdent(CssHashIdent),
    Image(Box<CssImage>),
    Volume(CssVolume),
    Semitone(CssSemitone),
    Calc(Box<CssCalc>),
    Attr(Box<CssAttr>),
    Flex(CssFlexibleLength),
    Bracket(CssBracket),
    Comparator(Box<CssComparator>),
    MathFunction(Box<CssMathFunction>),
    Variable(Box<CssVariable>),
    VariableDefinition(Box<CssVariableDefinition>),
    Env(Box<CssEnv>),
    DashedIdent(CssDashedIdent),
    Anchor(Box<CssAnchor>),
    ANPlusB(Box<CssANPlusB>),
    ValueList(CssValueList),
    LayerList(CssLayerList),
}

from_value!(
    Ident(CssIdent),
    String(CssString),
    Url(CssURL),
    Percentage(CssPercentage),
    Number(CssNumber),
    Length(CssLength),
    Angle(CssAngle),
    Time(CssTime),
    Frequency(CssFrequency),
    Resolution(CssResolution),
    UnicodeRange(CssUnicodeRange),
    Switch(CssSwitch),
    HashIdent(CssHashIdent),
    Volume(CssVolume),
    Semitone(CssSemitone),
    Flex(CssFlexibleLength),
    Bracket(CssBracket),
    DashedIdent(CssDashedIdent),
    ValueList(CssValueList),
    LayerList(CssLayerList),
);

from_boxed_value!(
    Color(CssColor),
    Function(CssFunction),
    Ratio(CssRatio),
    Image(CssImage),
    Calc(CssCalc),
    Attr(CssAttr),
    Comparator(CssComparator),
    MathFunction(CssMathFunction),
    Variable(CssVariable),
    VariableDefinition(CssVariableDefinition),
    Env(CssEnv),
    Anchor(CssAnchor),
    ANPlusB(CssANPlusB),
);

impl CssValue {
    /// `getType()`: the computed type (a `calc()` or `var()` reports what it
    /// resolves to).
    pub fn get_type(&self) -> i32 {
        each_variant!(self, v => v.get_type())
    }

    /// `getRawType()`: the class's own type id.
    pub fn get_raw_type(&self) -> i32 {
        each_variant!(self, v => v.get_raw_type())
    }

    /// `isDefault()`: no CSS3 value class overrides it.
    pub fn is_default(&self) -> bool {
        false
    }

    pub fn has_backslash9_hack(&self) -> bool {
        match self {
            CssValue::Ident(v) => v.has_backslash9_hack(),
            CssValue::HashIdent(v) => v.has_backslash9_hack(),
            CssValue::DashedIdent(v) => v.has_backslash9_hack(),
            _ => false,
        }
    }

    pub fn is_checkable_value(&self) -> bool {
        checkable_variant!(self, _v => true, _ => false)
    }

    pub fn get_checkable_value(&self) -> Result<&dyn CssCheckableValue, ValueError> {
        match self {
            CssValue::Variable(v) => v.get_checkable_value(),
            CssValue::Env(v) => v.get_checkable_value(),
            CssValue::Anchor(v) => Ok(&**v),
            CssValue::Attr(v) => Ok(&**v),
            CssValue::Calc(v) => Ok(&**v),
            CssValue::MathFunction(v) => Ok(&**v),
            _ => plain_checkable_variant!(self, v => Ok(v), _ => Err(ValueError::class_cast())),
        }
    }

    pub fn get_checkable_value_mut(&mut self) -> Result<&mut dyn CssCheckableValue, ValueError> {
        match self {
            CssValue::Variable(v) => v.get_checkable_value_mut(),
            CssValue::Env(v) => v.get_checkable_value_mut(),
            CssValue::Anchor(v) => Ok(&mut **v),
            CssValue::Attr(v) => Ok(&mut **v),
            CssValue::Calc(v) => Ok(&mut **v),
            CssValue::MathFunction(v) => Ok(&mut **v),
            _ => plain_checkable_variant!(self, v => Ok(v), _ => Err(ValueError::class_cast())),
        }
    }

    numeric_getter!(get_length, CssLength, Length);
    numeric_getter!(get_percentage, CssPercentage, Percentage);
    numeric_getter!(get_time, CssTime, Time);
    numeric_getter!(get_angle, CssAngle, Angle);
    numeric_getter!(get_frequency, CssFrequency, Frequency);

    pub fn get_number(&self) -> Result<CssNumber, ValueError> {
        match self {
            CssValue::Number(v) => Ok(v.clone()),
            CssValue::Attr(v) => v.get_number(),
            CssValue::Calc(v) => v.get_number(),
            CssValue::Env(v) => v.get_number(),
            CssValue::MathFunction(v) => v.get_number(),
            CssValue::Variable(v) => v.get_number(),
            _ => Err(ValueError::class_cast()),
        }
    }

    pub fn get_ident(&self) -> Result<&CssIdent, ValueError> {
        match self {
            CssValue::Ident(v) => Ok(v),
            CssValue::Env(v) => v.get_ident(),
            CssValue::Variable(v) => v.get_ident(),
            _ => Err(ValueError::class_cast()),
        }
    }

    pub fn get_hash_ident(&self) -> Result<&CssHashIdent, ValueError> {
        match self {
            CssValue::HashIdent(v) => Ok(v),
            CssValue::Env(v) => v.get_hash_ident(),
            CssValue::Variable(v) => v.get_hash_ident(),
            _ => Err(ValueError::class_cast()),
        }
    }

    pub fn get_string(&self) -> Result<&CssString, ValueError> {
        match self {
            CssValue::String(v) => Ok(v),
            CssValue::Env(v) => v.get_string(),
            CssValue::Variable(v) => v.get_string(),
            _ => Err(ValueError::class_cast()),
        }
    }

    /// `getFunction()`. Returns a copy: `var()` resets the copy's parameter
    /// position the way Java resets the shared one.
    pub fn get_function(&self) -> Result<CssFunction, ValueError> {
        match self {
            CssValue::Function(v) => Ok((**v).clone()),
            CssValue::Env(v) => v.get_function(),
            CssValue::Variable(v) => v.get_function(),
            _ => Err(ValueError::class_cast()),
        }
    }
}

impl fmt::Display for CssValue {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        each_variant!(self, v => fmt::Display::fmt(v, f))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::ApplContext;
    use helpers::java_hash_code;

    #[test]
    fn java_hash() {
        assert_eq!(java_hash_code("auto"), 3005871);
        assert_eq!(java_hash_code(""), 0);
        for s in [
            "Auto",
            "",
            "REVERT-Layer",
            "\u{c9}T\u{c9}",
            "\u{3a3}A\u{3a3}",
        ] {
            assert_eq!(java_lower_hash_code(s), java_hash_code(&java_lower(s)));
        }
    }

    #[test]
    fn dispatches_getters() {
        let ac = ApplContext::default();
        let mut n = CssNumber::new();
        n.set("0", &ac).unwrap();
        let v = CssValue::from(n);
        assert_eq!(v.get_type(), types::CSS_NUMBER);
        assert_eq!(v.get_length().unwrap().to_string(), "0");
        assert!(v.is_checkable_value());
        assert!(v.get_checkable_value().unwrap().is_zero());
        assert_eq!(v.get_ident().unwrap_err(), ValueError::class_cast());
        let id = CssValue::from(CssIdent::get_ident("auto"));
        assert_eq!(id.to_string(), "auto");
        assert!(!id.is_checkable_value());
    }
}
