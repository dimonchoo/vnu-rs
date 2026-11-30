//! `org.w3c.css.values.CssFlexibleLength`: a `fr` value.

use crate::values::types;
use crate::values::units::{FLEX_UNIT, simple_dimension};

simple_dimension!(
    CssFlexibleLength,
    types::CSS_FLEX,
    FLEX_UNIT,
    true,
    "length"
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::ApplContext;

    #[test]
    fn parses_flex() {
        let ac = ApplContext::default();
        let mut v = CssFlexibleLength::new();
        v.set("1.5FR", &ac).unwrap();
        assert_eq!(v.to_string(), "1.5fr");
        assert_eq!(CssFlexibleLength::new().to_string(), "0");
        assert_eq!(v.set("1px", &ac).unwrap_err().error_type, "unit");
    }
}
