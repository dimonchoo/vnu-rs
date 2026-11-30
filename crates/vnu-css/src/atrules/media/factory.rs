//! `CssPropertyFactory.createMediaFeature` and the `css3.media` feature
//! classes (`MediaWidth`, `MediaHover`, ...).
//!
//! The 35 Java feature classes differ only in a few checks, so each one is a
//! row of `FEATURES` with a `Kind`, and the constructors are the functions
//! below. The result is a `MediaFeature` that keeps the checked values as
//! text.

use crate::util::{ApplContext, InvalidParam};
use crate::values::{CssExpression, CssValue, types};

use super::MediaFeature;

/// `error_type` of the error returned where Java throws a
/// `ClassCastException` (`(resolution: foo)`). `handleMediaFeature` turns it
/// into an exception the oracle never prints, so the parser drops it.
pub const CLASS_CAST: &str = "java.lang.ClassCastException";

/// What a feature class checks.
#[derive(Clone, Copy, Debug)]
enum Kind {
    /// `MediaHover` and friends: one ident from the list, no `min-`/`max-`.
    Ident(&'static [&'static str]),
    /// `MediaGrid`: `0` or `1`, no `min-`/`max-`.
    Grid,
    /// `MediaWidth` (no count check) and `MediaHeight` (at most 2 values):
    /// a length or `0`.
    Length { check_count: bool },
    /// `MediaColor`, `MediaMonochrome`, `Media*ViewportSegments` (at most 1
    /// value) and `MediaColorIndex` (at most 2): an integer.
    Integer { max_count: usize },
    /// `MediaAspectRatio`: a ratio.
    Ratio,
    /// `MediaResolution`: a resolution or `infinite`.
    Resolution,
    /// `MediaDeviceWidth`, `MediaDeviceHeight`, `MediaDeviceAspectRatio`:
    /// deprecated, the value is not checked.
    Deprecated,
}

const HOVER: &[&str] = &["none", "hover"];
const POINTER: &[&str] = &["none", "coarse", "fine"];
const COLOR_GAMUT: &[&str] = &["srgb", "p3", "rec2020"];
const DYNAMIC_RANGE: &[&str] = &["standard", "high"];

/// The `mf.*` entries of `CSS3Properties.properties`.
const FEATURES: &[(&str, Kind)] = &[
    ("any-hover", Kind::Ident(HOVER)),
    ("any-pointer", Kind::Ident(POINTER)),
    ("aspect-ratio", Kind::Ratio),
    ("color", Kind::Integer { max_count: 1 }),
    ("color-gamut", Kind::Ident(COLOR_GAMUT)),
    ("color-index", Kind::Integer { max_count: 2 }),
    ("device-aspect-ratio", Kind::Deprecated),
    ("device-height", Kind::Deprecated),
    ("device-width", Kind::Deprecated),
    ("dynamic-range", Kind::Ident(DYNAMIC_RANGE)),
    (
        "environment-blending",
        Kind::Ident(&["opaque", "additive", "subtractive"]),
    ),
    ("forced-colors", Kind::Ident(&["none", "active"])),
    ("grid", Kind::Grid),
    ("height", Kind::Length { check_count: true }),
    (
        "horizontal-viewport-segments",
        Kind::Integer { max_count: 1 },
    ),
    ("hover", Kind::Ident(HOVER)),
    ("inverted-colors", Kind::Ident(&["none", "inverted"])),
    ("monochrome", Kind::Integer { max_count: 1 }),
    ("orientation", Kind::Ident(&["portrait", "landscape"])),
    ("overflow-block", Kind::Ident(&["none", "scroll", "paged"])),
    ("overflow-inline", Kind::Ident(&["none", "scroll"])),
    ("pointer", Kind::Ident(POINTER)),
    ("prefers-color-scheme", Kind::Ident(&["light", "dark"])),
    (
        "prefers-contrast",
        Kind::Ident(&["no-preference", "less", "more", "custom"]),
    ),
    (
        "prefers-reduced-motion",
        Kind::Ident(&["no-preference", "reduce"]),
    ),
    (
        "prefers-reduced-transparency",
        Kind::Ident(&["no-preference", "reduce"]),
    ),
    ("resolution", Kind::Resolution),
    ("scan", Kind::Ident(&["interlace", "progressive"])),
    (
        "scripting",
        Kind::Ident(&["none", "initial-only", "enabled"]),
    ),
    ("update", Kind::Ident(&["none", "slow", "fast"])),
    ("vertical-viewport-segments", Kind::Integer { max_count: 1 }),
    ("video-color-gamut", Kind::Ident(COLOR_GAMUT)),
    ("video-dynamic-range", Kind::Ident(DYNAMIC_RANGE)),
    (
        "view-mode",
        Kind::Ident(&[
            "windowed",
            "floating",
            "fullscreen",
            "maximized",
            "minimized",
        ]),
    ),
    ("width", Kind::Length { check_count: false }),
];

/// `createMediaFeature(ac, atRule, feature, expression)`.
///
/// `Ok(None)` is an unknown or `-vendor-` feature: Java throws the
/// `vendor-extension` warning, which v.Nu drops. `errors` receives the
/// errors Java adds to the frame without throwing (`deprecatedmediafeature`).
pub fn create_media_feature(
    ac: &ApplContext,
    feature: &str,
    expression: Option<&mut CssExpression>,
    errors: &mut Vec<InvalidParam>,
) -> Result<Option<MediaFeature>, InvalidParam> {
    // The dash position comes from the original name, as in Java.
    let dashpos = feature.find('-');
    let mut name = feature.to_lowercase();
    let mut modifier = None;
    if let Some(dashpos) = dashpos {
        if dashpos == 0 {
            return Ok(None);
        }
        // Lowercasing can change byte lengths of non-ASCII chars, so slice
        // with `get` and treat an off-boundary offset as "no prefix".
        let prefix = name.get(..dashpos).unwrap_or_default();
        if prefix == "min" || prefix == "max" {
            modifier = Some(prefix.to_string());
            name = name[dashpos + 1..].to_string();
        }
    }
    let Some(&(name, kind)) = FEATURES.iter().find(|(n, _)| *n == name) else {
        return Ok(None);
    };
    let modifier = modifier.as_deref();
    let feature = match kind {
        Kind::Ident(allowed) => ident_feature(name, allowed, modifier, expression)?,
        Kind::Grid => grid_feature(ac, modifier, expression)?,
        Kind::Deprecated => {
            let mf = MediaFeature::new_range(name);
            mf.report_deprecated_media_feature(modifier, errors);
            mf
        }
        _ => range_feature(ac, name, kind, modifier, expression)?,
    };
    Ok(Some(feature))
}

/// `MediaHover(ac, modifier, expression)` and the other ident features.
fn ident_feature(
    name: &str,
    allowed: &[&str],
    modifier: Option<&str>,
    expression: Option<&mut CssExpression>,
) -> Result<MediaFeature, InvalidParam> {
    if modifier.is_some() {
        return Err(InvalidParam::new("nomodifiermedia", &[name]));
    }
    let mut mf = MediaFeature::new(name);
    if let Some(expression) = expression {
        let val = first_value(expression, name, 1)?;
        let ok = val.get_type() == types::CSS_IDENT
            && val.get_ident().is_ok_and(|id| {
                allowed
                    .iter()
                    .any(|a| id.to_string().eq_ignore_ascii_case(a))
            });
        if !ok {
            return Err(InvalidParam::new("value", &[&val.to_string(), name]));
        }
        mf.value = Some(val.to_string());
    }
    Ok(mf)
}

/// `MediaGrid(ac, modifier, expression)`.
fn grid_feature(
    ac: &ApplContext,
    modifier: Option<&str>,
    expression: Option<&mut CssExpression>,
) -> Result<MediaFeature, InvalidParam> {
    let name = "grid";
    if modifier.is_some() {
        return Err(InvalidParam::new("nomodifiermedia", &[name]));
    }
    let mut mf = MediaFeature::new(name);
    if let Some(expression) = expression {
        let val = first_value(expression, name, 1)?;
        if val.get_type() != types::CSS_NUMBER {
            return Err(InvalidParam::new("unrecognize", &[]));
        }
        val.get_checkable_value()?.check_integer(ac, name)?;
        if let CssValue::Number(num) = val {
            let grid = num.get_int()?;
            if grid != 0 && grid != 1 {
                return Err(InvalidParam::new("grid", &[&val.to_string()]));
            }
        } else {
            val.get_checkable_value()?.check_positiveness(ac, name)?;
        }
        mf.value = Some(val.to_string());
    }
    Ok(mf)
}

/// The constructors of the `MediaRangeFeature`s: width, height, color,
/// color-index, monochrome, the viewport segments, aspect-ratio and
/// resolution.
fn range_feature(
    ac: &ApplContext,
    name: &str,
    kind: Kind,
    modifier: Option<&str>,
    expression: Option<&mut CssExpression>,
) -> Result<MediaFeature, InvalidParam> {
    let mut mf = MediaFeature::new_range(name);
    let Some(expression) = expression else {
        if modifier.is_some() {
            return Err(InvalidParam::new("nomodifiershortmedia", &[name]));
        }
        return Ok(mf);
    };
    let max_count = match kind {
        Kind::Length { check_count: false } => usize::MAX,
        Kind::Integer { max_count } => max_count,
        _ => 2,
    };
    let val = first_value(expression, name, max_count)?;
    let val_type = val.get_type();
    let direct = match kind {
        Kind::Length { .. } => val_type == types::CSS_NUMBER || val_type == types::CSS_LENGTH,
        Kind::Integer { .. } => val_type == types::CSS_NUMBER,
        Kind::Ratio => val_type == types::CSS_RATIO,
        Kind::Resolution => val_type == types::CSS_RESOLUTION || is_infinite(val),
        _ => false,
    };
    if direct {
        mf.value = Some(if is_infinite(val) {
            val.to_string()
        } else {
            check_value(ac, kind, expression, name)?
        });
    } else if val_type == types::CSS_COMPARATOR
        || (matches!(kind, Kind::Resolution) && val_type == types::CSS_IDENT)
    {
        if modifier.is_some() {
            return Err(InvalidParam::new("nomodifierrangemedia", &[name]));
        }
        // `(CssComparator) val`: an ident other than `infinite` falls through
        // to this cast in `MediaResolution`.
        let CssValue::Comparator(p) = val else {
            return Err(InvalidParam::new(CLASS_CAST, &[]));
        };
        let p = (**p).clone();
        mf.value = Some(check_value(ac, kind, p.get_parameters(), name)?);
        mf.comparator = Some(p.to_string());
        expression.next();
        if !expression.end() {
            let Some(CssValue::Comparator(p2)) = expression.get_value() else {
                return Err(InvalidParam::new("unrecognize", &[]));
            };
            let p2 = (**p2).clone();
            mf.other_value = Some(check_value(ac, kind, p2.get_parameters(), name)?);
            mf.other_comparator = Some(p2.to_string());
            check_comparators(&p.to_string(), &p2.to_string())?;
        }
    } else if matches!(kind, Kind::Resolution) {
        return Err(InvalidParam::new("unrecognize", &[]));
    } else {
        return Err(InvalidParam::new("value", &[&val.to_string(), name]));
    }
    expression.next();
    mf.set_modifier(modifier);
    Ok(mf)
}

/// The count checks every feature starts with, then `getValue()`.
fn first_value<'a>(
    expression: &'a CssExpression,
    name: &str,
    max_count: usize,
) -> Result<&'a CssValue, InvalidParam> {
    if expression.get_count() > max_count {
        return Err(InvalidParam::new("unrecognize", &[]));
    }
    if expression.get_count() == 0 {
        return Err(InvalidParam::new("few-value", &[name]));
    }
    expression
        .get_value()
        .ok_or_else(|| InvalidParam::new("few-value", &[name]))
}

/// `MediaResolution.infinite.equals(val.getIdent())`.
fn is_infinite(val: &CssValue) -> bool {
    val.get_type() == types::CSS_IDENT
        && val
            .get_ident()
            .is_ok_and(|id| id.to_string().eq_ignore_ascii_case("infinite"))
}

/// The static `checkValue(ac, expression, caller)` of each range feature.
fn check_value(
    ac: &ApplContext,
    kind: Kind,
    expression: &CssExpression,
    caller: &str,
) -> Result<String, InvalidParam> {
    if expression.get_count() == 0 {
        return Err(InvalidParam::new("few-value", &[caller]));
    }
    let Some(val) = expression.get_value() else {
        return Err(InvalidParam::new("few-value", &[caller]));
    };
    let val_type = val.get_type();
    let ok = match kind {
        Kind::Length { .. } => {
            if val_type == types::CSS_NUMBER {
                val.get_checkable_value()?.check_equals_zero(ac, caller)?;
            }
            val_type == types::CSS_NUMBER || val_type == types::CSS_LENGTH
        }
        Kind::Integer { .. } => {
            if val_type == types::CSS_NUMBER {
                val.get_checkable_value()?.check_integer(ac, caller)?;
            }
            val_type == types::CSS_NUMBER
        }
        Kind::Ratio => val_type == types::CSS_RATIO,
        Kind::Resolution => {
            if val_type != types::CSS_RESOLUTION {
                return Err(InvalidParam::new("unrecognize", &[]));
            }
            true
        }
        _ => false,
    };
    if !ok {
        return Err(InvalidParam::new("value", &[&val.to_string(), caller]));
    }
    Ok(val.to_string())
}

/// `MediaRangeFeature.checkComparators`: `=` cannot be combined. The
/// usefulness check only warns.
fn check_comparators(c1: &str, c2: &str) -> Result<(), InvalidParam> {
    if c1 == "=" || c2 == "=" {
        return Err(InvalidParam::new("comparator", &[c1, c2]));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssComparator, CssIdent, CssLength, CssNumber, CssRatio, CssResolution};

    /// One value from its text: `10px`, `2dppx`, `16/9`, `2`, or an ident.
    fn value(s: &str) -> CssValue {
        let ac = ApplContext::default();
        if s.ends_with("dppx") {
            let mut v = CssResolution::new();
            v.set(s, &ac).unwrap();
            v.into()
        } else if s.ends_with("px") {
            let mut v = CssLength::new();
            v.set(s, &ac).unwrap();
            v.into()
        } else if s.contains('/') {
            let mut v = CssRatio::new();
            v.set(s, &ac).unwrap();
            v.into()
        } else if s.starts_with(|c: char| c.is_ascii_digit() || c == '-') {
            let mut v = CssNumber::new();
            v.set(s, &ac).unwrap();
            v.into()
        } else {
            CssIdent::with_value(s).into()
        }
    }

    /// An expression of space-separated values; `>10px` is a comparator.
    fn expr(s: &str) -> CssExpression {
        let ac = ApplContext::default();
        let mut e = CssExpression::new();
        for part in s.split(' ') {
            match part.find(|c: char| !matches!(c, '<' | '>' | '=')) {
                Some(n) if n > 0 => {
                    let mut c = CssComparator::new();
                    c.set_with_parameters(&part[..n], expr(&part[n..]), &ac)
                        .unwrap();
                    e.add_value(c);
                }
                _ => e.add_value(value(part)),
            }
        }
        e.reset();
        e
    }

    /// `(feature: value)`: the error message, or `OK` / `nothing`.
    fn check(feature: &str, value: Option<&str>) -> String {
        let ac = ApplContext::default();
        let mut e = value.map(expr);
        let mut errors = Vec::new();
        match create_media_feature(&ac, feature, e.as_mut(), &mut errors) {
            Ok(Some(_)) if errors.is_empty() => "OK".to_string(),
            Ok(Some(_)) => errors[0].message.clone(),
            Ok(None) => "dropped".to_string(),
            Err(e) if e.error_type == CLASS_CAST => "nothing".to_string(),
            Err(e) => e.message,
        }
    }

    /// Texts from the Java oracle for `@media (feature: value)`.
    #[test]
    fn oracle_texts() {
        let unrecognize = "Parse Error";
        let cases: &[(&str, Option<&str>, &str)] = &[
            ("min-resolution", Some("2"), unrecognize),
            ("resolution", Some("2dppx"), "OK"),
            ("resolution", Some("foo"), "nothing"),
            ("resolution", Some("infinite"), "OK"),
            ("resolution", Some(">2"), unrecognize),
            (
                "max-hover",
                Some("none"),
                "The media feature “hover” does not support prefixes",
            ),
            (
                "grid",
                Some("2"),
                "Only “0” and “1” are acceptable values for grid",
            ),
            ("grid", Some("1.5"), "This number should be an integer."),
            ("color", Some("1.5"), "This number should be an integer."),
            ("min-color", Some("-1"), "OK"),
            (
                "aspect-ratio",
                Some("2"),
                "“2” is not a “aspect-ratio” value",
            ),
            ("aspect-ratio", Some("16/9"), "OK"),
            ("color-index", Some("1 2"), "OK"),
            ("hover", Some("none fine"), unrecognize),
            ("view-mode", Some("fullscreen"), "OK"),
            ("view-mode", Some("foo"), "“foo” is not a “view-mode” value"),
            ("width", Some("1px 2px"), "OK"),
            ("height", Some("1px 2px"), "OK"),
            ("orientation", None, "OK"),
            (
                "min-orientation",
                Some("portrait"),
                "The media feature “orientation” does not support prefixes",
            ),
            ("Hover", Some("NONE"), "OK"),
            ("min-width", Some("0"), "OK"),
            (
                "width",
                Some("<10"),
                "only “0” can be a “unit”. You must put a unit after your number",
            ),
            ("width", Some(">10px <20px"), "OK"),
            ("width", Some("=10px =20px"), "comparator"),
            (
                "prefers-color-scheme",
                Some("5"),
                "“5” is not a “prefers-color-scheme” value",
            ),
            (
                "monochrome",
                Some("2px"),
                "“2px” is not a “monochrome” value",
            ),
            ("-webkit-min-device-pixel-ratio", Some("2"), "dropped"),
            ("foo", Some("2"), "dropped"),
        ];
        for (feature, value, want) in cases {
            let got = check(feature, *value);
            let got = if got == InvalidParam::new("unrecognize", &[]).message {
                unrecognize.to_string()
            } else if got == InvalidParam::new("comparator", &["=", "="]).message {
                "comparator".to_string()
            } else {
                got
            };
            assert_eq!(&got, want, "({feature}: {value:?})");
        }
    }

    #[test]
    fn deprecated_features() {
        let msg = check("min-device-width", Some("10px"));
        assert!(msg.contains("“min-device-width”"), "{msg}");
        assert!(check("device-height", None).contains("“device-height”"));
    }
}
