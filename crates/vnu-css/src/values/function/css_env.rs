//! `org.w3c.css.values.CssEnv`: `env(name numbers, fallback)`.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::decimal::BigDecimal;
use crate::values::{
    CssAngle, CssCheckableValue, CssExpression, CssFrequency, CssFunction, CssHashIdent, CssIdent,
    CssLength, CssNumber, CssPercentage, CssString, CssTime, CssValue, ValueError, types,
    variable_flag,
};
use crate::values::{is_checkable_type, null_pointer, or_null};

/// `defaultTypes` and `defaultNumValues`: the known environment variables,
/// all lengths, with how many integer indices each takes.
const DEFAULTS: &[(&str, usize)] = &[
    ("safe-area-inset-top", 0),
    ("safe-area-inset-left", 0),
    ("safe-area-inset-bottom", 0),
    ("safe-area-inset-right", 0),
    ("viewport-segment-width", 2),
    ("viewport-segment-height", 2),
    ("viewport-segment-top", 2),
    ("viewport-segment-left", 2),
    ("viewport-segment-bottom", 2),
    ("viewport-segment-right", 2),
];

fn default_num_values(name: Option<&str>) -> Option<usize> {
    let name = name?;
    DEFAULTS.iter().find(|(k, _)| *k == name).map(|(_, n)| *n)
}

#[derive(Clone, Debug)]
pub struct CssEnv {
    /// Java leaves it null with the default constructor; prints as `null`.
    env_name: Option<String>,
    computed_type: i32,
    declaration: Option<CssExpression>,
    num_exp: Option<CssExpression>,
    /// The single fallback value, when there is one.
    exp_value: Option<CssValue>,
    /// The error Java's `getType()` adds to the frame when the fallback
    /// does not match the variable's type.
    type_error: Option<InvalidParam>,
    contains_variable: bool,
}

impl Default for CssEnv {
    fn default() -> Self {
        CssEnv::new()
    }
}

impl CssEnv {
    pub const TYPE: i32 = types::CSS_ENV;

    pub fn new() -> CssEnv {
        CssEnv {
            env_name: None,
            computed_type: types::CSS_UNKNOWN,
            declaration: None,
            num_exp: None,
            exp_value: None,
            type_error: None,
            contains_variable: false,
        }
    }

    /// `new CssEnv(ac, env_name)`.
    pub fn with_name(env_name: &str) -> CssEnv {
        CssEnv::with_expressions(env_name, None, None)
    }

    /// `new CssEnv(ac, env_name, num_exp, declaration)`.
    pub fn with_expressions(
        env_name: &str,
        num_exp: Option<CssExpression>,
        declaration: Option<CssExpression>,
    ) -> CssEnv {
        let mut e = CssEnv {
            env_name: Some(env_name.to_string()),
            num_exp: num_exp.filter(|n| n.get_count() != 0),
            declaration,
            ..CssEnv::new()
        };
        e.compute_type();
        e
    }

    pub fn get_raw_type(&self) -> i32 {
        types::CSS_ENV
    }

    /// Java computes the type lazily on the first `getType()`; here it is
    /// computed whenever the name or fallback changes.
    pub fn get_type(&self) -> i32 {
        if self.computed_type == types::CSS_UNKNOWN {
            return types::CSS_ENV;
        }
        self.computed_type
    }

    /// The `value` error Java's `getType()` adds to the frame when the
    /// fallback does not match a known variable's type.
    pub fn get_type_error(&self) -> Option<&InvalidParam> {
        self.type_error.as_ref()
    }

    fn compute_type(&mut self) {
        self.computed_type = types::CSS_UNKNOWN;
        self.exp_value = None;
        self.type_error = None;
        let single = self
            .declaration
            .as_ref()
            .filter(|d| d.get_count() == 1)
            .and_then(|d| d.get_value().cloned());
        if default_num_values(self.env_name.as_deref()).is_none() {
            if let Some(v) = single {
                self.computed_type = v.get_type();
                self.exp_value = Some(v);
            }
            return;
        }
        self.computed_type = types::CSS_LENGTH;
        let Some(v) = single else { return };
        let vt = v.get_type();
        let zero_number =
            vt == types::CSS_NUMBER && v.get_checkable_value().is_ok_and(|c| c.is_zero());
        if vt != types::CSS_LENGTH && !zero_number {
            self.type_error = Some(InvalidParam::new(
                "value",
                &[&v.to_string(), &self.to_string_empty()],
            ));
        }
        self.exp_value = Some(v);
    }

    pub fn set(&mut self, s: &str, _ac: &ApplContext) -> Result<(), InvalidParam> {
        Err(InvalidParam::new("unrecognize", &[s]))
    }

    /// `setDeclaration`: the fallback.
    pub fn set_declaration(&mut self, exp: Option<CssExpression>) {
        self.declaration = exp;
        self.compute_type();
    }

    /// `setNumberExp`: the indices, which must all be numbers.
    pub fn set_number_exp(&mut self, exp: Option<CssExpression>) -> Result<(), InvalidParam> {
        self.num_exp = exp;
        self.compute_type();
        if let Some(n) = &mut self.num_exp {
            n.starts();
            while !n.end() {
                if let Some(v) = n.get_value()
                    && v.get_type() != types::CSS_NUMBER
                {
                    return Err(InvalidParam::new("value", &[&v.to_string(), "env()"]));
                }
                n.next();
            }
            n.starts();
        }
        Ok(())
    }

    pub fn get_env_name(&self) -> Option<&str> {
        self.env_name.as_deref()
    }

    /// `get()`: `toString()`.
    pub fn get(&self) -> String {
        self.to_string()
    }

    /// `toStringEmpty()`: `env(name)`.
    pub fn to_string_empty(&self) -> String {
        format!("env({})", self.env_name.as_deref().unwrap_or("null"))
    }

    /// `checkDefinedVariableSyntax`: a known variable has the right number
    /// of integer indices.
    fn check_defined_variable_syntax(&self, ac: &ApplContext) -> Result<(), InvalidParam> {
        let Some(num_values) = default_num_values(self.env_name.as_deref()) else {
            return Ok(());
        };
        let count = self.num_exp.as_ref().map_or(0, CssExpression::get_count);
        if num_values == 0 && count > 0 {
            let v = self.num_exp.as_ref().and_then(CssExpression::get_value);
            return Err(InvalidParam::new(
                "value",
                &[&or_null(&v), &self.to_string_empty()],
            ));
        }
        if num_values == 0 {
            return Ok(());
        }
        // Java dereferences the missing expression for the message.
        let Some(num_exp) = &self.num_exp else {
            return Err(null_pointer());
        };
        if count != num_values {
            let v = num_exp.get_last_value();
            return Err(InvalidParam::new(
                "value",
                &[&or_null(&v), &self.to_string_empty()],
            ));
        }
        let mut n = num_exp.clone();
        n.starts();
        while !n.end() {
            if let Some(v) = n.get_value() {
                let name = self.env_name.as_deref().unwrap_or("null");
                v.get_number()?.check_integer(ac, name)?;
            }
            n.next();
        }
        Ok(())
    }

    /// The fallback as a checkable value; `None` when the type is not one.
    fn checkable(&self) -> Option<Option<Result<&dyn CssCheckableValue, ValueError>>> {
        if !is_checkable_type(self.computed_type) {
            return None;
        }
        Some(self.exp_value.as_ref().map(CssValue::get_checkable_value))
    }

    /// The shared shape of the `check*` methods: delegate to the fallback,
    /// or check the indices when there is none.
    fn check_with(
        &self,
        ac: &ApplContext,
        check: impl Fn(&dyn CssCheckableValue) -> Result<(), InvalidParam>,
    ) -> Result<(), InvalidParam> {
        match self.checkable() {
            None => Ok(()),
            Some(Some(c)) => check(c?),
            Some(None) => self.check_defined_variable_syntax(ac),
        }
    }

    /// `getCheckableValue()`: itself when the type is checkable.
    pub fn get_checkable_value(&self) -> Result<&dyn CssCheckableValue, ValueError> {
        if is_checkable_type(self.computed_type) {
            return Ok(self);
        }
        Err(ValueError::class_cast())
    }

    pub fn get_checkable_value_mut(&mut self) -> Result<&mut dyn CssCheckableValue, ValueError> {
        if is_checkable_type(self.computed_type) {
            return Ok(self);
        }
        Err(ValueError::class_cast())
    }

    fn exp_value(&self) -> Result<&CssValue, ValueError> {
        self.exp_value.as_ref().ok_or_else(ValueError::null_pointer)
    }

    fn fallback<T>(
        &self,
        allowed: &[i32],
        get: impl Fn(&CssValue) -> Result<T, ValueError>,
    ) -> Result<T, ValueError> {
        if !allowed.contains(&self.computed_type) {
            return Err(ValueError::class_cast());
        }
        get(self.exp_value()?)
    }

    /// Without a fallback, a known variable is a length: Java returns a
    /// fresh `CssLength`.
    pub fn get_length(&self) -> Result<CssLength, ValueError> {
        if self.computed_type != types::CSS_LENGTH && self.computed_type != types::CSS_NUMBER {
            return Err(ValueError::class_cast());
        }
        match &self.exp_value {
            Some(v) => v.get_length(),
            None => Ok(CssLength::new()),
        }
    }

    pub fn get_percentage(&self) -> Result<CssPercentage, ValueError> {
        self.fallback(&[types::CSS_PERCENTAGE], CssValue::get_percentage)
    }

    pub fn get_number(&self) -> Result<CssNumber, ValueError> {
        self.fallback(&[types::CSS_NUMBER], CssValue::get_number)
    }

    pub fn get_time(&self) -> Result<CssTime, ValueError> {
        self.fallback(&[types::CSS_TIME, types::CSS_NUMBER], CssValue::get_time)
    }

    pub fn get_angle(&self) -> Result<CssAngle, ValueError> {
        self.fallback(&[types::CSS_ANGLE, types::CSS_NUMBER], CssValue::get_angle)
    }

    pub fn get_frequency(&self) -> Result<CssFrequency, ValueError> {
        self.fallback(
            &[types::CSS_FREQUENCY, types::CSS_NUMBER],
            CssValue::get_frequency,
        )
    }

    pub fn get_ident(&self) -> Result<&CssIdent, ValueError> {
        if self.computed_type != types::CSS_IDENT {
            return Err(ValueError::class_cast());
        }
        self.exp_value()?.get_ident()
    }

    pub fn get_hash_ident(&self) -> Result<&CssHashIdent, ValueError> {
        if self.computed_type != types::CSS_HASH_IDENT {
            return Err(ValueError::class_cast());
        }
        self.exp_value()?.get_hash_ident()
    }

    pub fn get_string(&self) -> Result<&CssString, ValueError> {
        if self.computed_type != types::CSS_STRING {
            return Err(ValueError::class_cast());
        }
        self.exp_value()?.get_string()
    }

    /// `getFunction()`, with its parameters rewound.
    pub fn get_function(&self) -> Result<CssFunction, ValueError> {
        if self.computed_type != types::CSS_FUNCTION {
            return Err(ValueError::class_cast());
        }
        let mut f = self.exp_value()?.get_function()?;
        f.get_parameters_mut().starts();
        Ok(f)
    }
}

impl CssCheckableValue for CssEnv {
    fn get_type(&self) -> i32 {
        CssEnv::get_type(self)
    }
    variable_flag!();

    fn set_value(&mut self, _v: BigDecimal) {}

    fn is_positive(&self) -> bool {
        matches!(self.checkable(), Some(Some(Ok(c))) if c.is_positive())
    }

    fn is_strictly_positive(&self) -> bool {
        matches!(self.checkable(), Some(Some(Ok(c))) if c.is_strictly_positive())
    }

    fn is_zero(&self) -> bool {
        matches!(self.checkable(), Some(Some(Ok(c))) if c.is_zero())
    }

    fn check_positiveness(&self, ac: &ApplContext, callername: &str) -> Result<(), InvalidParam> {
        self.check_with(ac, |c| c.check_positiveness(ac, callername))
    }

    fn check_strict_positiveness(
        &self,
        ac: &ApplContext,
        callername: &str,
    ) -> Result<(), InvalidParam> {
        self.check_with(ac, |c| c.check_strict_positiveness(ac, callername))
    }

    fn warn_positiveness(&self, ac: &ApplContext, callername: &str) -> bool {
        matches!(self.checkable(), Some(Some(Ok(c))) if c.warn_positiveness(ac, callername))
    }

    fn check_equals_zero(&self, ac: &ApplContext, callername: &str) -> Result<(), InvalidParam> {
        self.check_with(ac, |c| c.check_equals_zero(ac, callername))
    }

    fn warn_equals_zero(&self, ac: &ApplContext, callername: &str) -> bool {
        matches!(self.checkable(), Some(Some(Ok(c))) if c.warn_equals_zero(ac, callername))
    }

    fn check_integer(&self, ac: &ApplContext, callername: &str) -> Result<(), InvalidParam> {
        self.check_with(ac, |c| c.check_integer(ac, callername))
    }
}

impl fmt::Display for CssEnv {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "env({}", self.env_name.as_deref().unwrap_or("null"))?;
        if let Some(n) = self.num_exp.as_ref().filter(|n| n.get_count() > 0) {
            write!(f, " {}", n.to_string_from_start())?;
        }
        if let Some(d) = &self.declaration {
            write!(f, ", {}", d.to_string_from_start())?;
        }
        f.write_str(")")
    }
}

/// Java compares the names only.
impl PartialEq for CssEnv {
    fn eq(&self, other: &Self) -> bool {
        self.env_name == other.env_name
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn num(s: &str) -> CssNumber {
        let mut n = CssNumber::new();
        n.set(s, &ApplContext::default()).unwrap();
        n
    }

    #[test]
    fn known_variables() {
        let ac = ApplContext::default();
        let e = CssEnv::with_name("safe-area-inset-top");
        assert_eq!(e.get_type(), types::CSS_LENGTH);
        assert_eq!(e.to_string(), "env(safe-area-inset-top)");
        assert!(e.check_positiveness(&ac, "x").is_ok());
        assert_eq!(e.get_length().unwrap().to_string(), "0");

        let mut idx = CssExpression::new();
        idx.add_value(num("1"));
        let e = CssEnv::with_expressions("viewport-segment-width", Some(idx), None);
        assert_eq!(e.to_string(), "env(viewport-segment-width 1)");
        let err = e.check_positiveness(&ac, "x").unwrap_err();
        assert_eq!(err.error_type, "value");

        let mut fb = CssExpression::new();
        fb.add_value(CssIdent::with_value("auto"));
        let e = CssEnv::with_expressions("safe-area-inset-top", None, Some(fb));
        assert_eq!(e.get_type_error().unwrap().error_type, "value");
        assert_eq!(e.to_string(), "env(safe-area-inset-top, auto)");

        let mut fb = CssExpression::new();
        fb.add_value(CssIdent::with_value("auto"));
        let e = CssEnv::with_expressions("foo", None, Some(fb));
        assert_eq!(e.get_type(), types::CSS_IDENT);
        assert_eq!(e.get_ident().unwrap().to_string(), "auto");
        assert_eq!(CssEnv::with_name("foo").get_type(), types::CSS_ENV);
    }
}
