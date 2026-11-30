//! `org.w3c.css.values.CssSemitone`: a `st` value.

use crate::values::types;
use crate::values::units::{SEMITONE_UNIT, simple_dimension};

simple_dimension!(
    CssSemitone,
    types::CSS_SEMITONE,
    SEMITONE_UNIT,
    false,
    "semitone"
);

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::ApplContext;

    #[test]
    fn parses_semitones() {
        let mut v = CssSemitone::new();
        v.set("-2st", &ApplContext::default()).unwrap();
        assert_eq!(v.to_string(), "-2st");
        assert_eq!(CssSemitone::new().to_string(), "0null");
    }
}
