//! `CssCheckableValue`: the range checks shared by the numeric values.

use std::fmt;

use super::BigDecimal;
use crate::util::{ApplContext, InvalidParam};

/// `org.w3c.css.values.CssCheckableValue`. The `ac` arguments are kept for
/// call-site parity; warnings are off in v.Nu, so `warn_*` only report the
/// condition. Java's `CssProperty` / `MediaFeature` overloads take the
/// property or feature name as `callername`.
pub trait CssCheckableValue: fmt::Display {
    fn get_type(&self) -> i32;
    fn is_positive(&self) -> bool;
    fn is_strictly_positive(&self) -> bool;
    fn is_zero(&self) -> bool;
    fn has_css_variable(&self) -> bool;
    fn mark_css_variable(&mut self);
    fn set_value(&mut self, v: BigDecimal);

    fn is_integer(&self) -> bool {
        false
    }

    fn check_positiveness(&self, _ac: &ApplContext, callername: &str) -> Result<(), InvalidParam> {
        if !self.is_positive() {
            return Err(InvalidParam::new(
                "negative-value",
                &[&self.to_string(), callername],
            ));
        }
        Ok(())
    }

    fn check_strict_positiveness(
        &self,
        _ac: &ApplContext,
        callername: &str,
    ) -> Result<(), InvalidParam> {
        if !self.is_strictly_positive() {
            return Err(InvalidParam::new(
                "strictly-positive",
                &[&self.to_string(), callername],
            ));
        }
        Ok(())
    }

    fn warn_positiveness(&self, _ac: &ApplContext, _callername: &str) -> bool {
        self.is_positive()
    }

    /// `checkEqualsZero(ac, String[] messages)`.
    fn check_equals_zero_messages(
        &self,
        _ac: &ApplContext,
        messages: &[&str],
    ) -> Result<(), InvalidParam> {
        if !self.is_zero() {
            return Err(InvalidParam::new("zero", messages));
        }
        Ok(())
    }

    fn check_equals_zero(&self, ac: &ApplContext, callername: &str) -> Result<(), InvalidParam> {
        self.check_equals_zero_messages(ac, &[&self.to_string(), callername])
    }

    fn warn_equals_zero(&self, _ac: &ApplContext, _callername: &str) -> bool {
        self.is_zero()
    }

    fn check_integer(&self, _ac: &ApplContext, _callername: &str) -> Result<(), InvalidParam> {
        Ok(())
    }

    /// `checkInteger(ac, MediaFeature)`: Java checks positiveness here.
    fn check_integer_media_feature(
        &self,
        ac: &ApplContext,
        feature_name: &str,
    ) -> Result<(), InvalidParam> {
        self.check_positiveness(ac, feature_name)
    }
}
