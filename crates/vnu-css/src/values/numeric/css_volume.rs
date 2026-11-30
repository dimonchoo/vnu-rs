//! `org.w3c.css.values.CssVolume`: a `dB` value.

use crate::values::types;
use crate::values::units::{VOLUME_UNIT, simple_dimension};

simple_dimension!(CssVolume, types::CSS_VOLUME, VOLUME_UNIT, false, "volume");

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::ApplContext;

    #[test]
    fn parses_volumes() {
        let mut v = CssVolume::new();
        v.set("6dB", &ApplContext::default()).unwrap();
        assert_eq!(v.to_string(), "6db");
    }
}
