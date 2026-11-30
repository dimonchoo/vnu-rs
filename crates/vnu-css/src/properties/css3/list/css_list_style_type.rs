//! Port of `org.w3c.css.properties.css3.CssListStyleType`.

use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssFunction, CssIdent, CssValue, types};

pub const NAME: &str = "list-style-type";

pub const ALLOWED_VALUES: &[&str] = &[
    "none",
    "decimal",
    "decimal-leading-zero",
    "arabic-indic",
    "armenian",
    "upper-armenian",
    "lower-armenian",
    "bengali",
    "cambodian",
    "khmer",
    "cjk-decimal",
    "devanagari",
    "georgian",
    "gujarati",
    "gurmukhi",
    "hebrew",
    "kannada",
    "lao",
    "malayalam",
    "mongolian",
    "myanmar",
    "oriya",
    "persian",
    "lower-roman",
    "upper-roman",
    "tamil",
    "telugu",
    "thai",
    "tibetan",
    "lower-alpha",
    "lower-latin",
    "upper-alpha",
    "upper-latin",
    "lower-greek",
    "hiragana",
    "hiragana-iroha",
    "katakana",
    "katakana-iroha",
    "disc",
    "circle",
    "square",
    "disclosure-open",
    "disclosure-closed",
    "cjk-earthly-branch",
    "cjk-heavenly-stem",
    "japanese-informal",
    "japanese-formal",
    "korean-hangul-formal",
    "korean-hanja-informal",
    "cjk-ideographic",
    "korean-hanja-formal",
    "simp-chinese-informal",
    "simp-chinese-formal",
    "trad-chinese-informal",
    "trad-chinese-formal",
    "ethiopic-numeric",
];

pub const SYMBOLS_TYPE: &[&str] = &["cyclic", "numeric", "alphabetic", "symbolic", "fixed"];

/// `getAllowedIdent(ident)` (Java binary-searches a sorted copy).
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `getSymbolsFunctionAllowedIdent(ident)`.
pub fn get_symbols_function_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, SYMBOLS_TYPE)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 1 {
        return Err(unrecognize());
    }
    let val = current_value(expression)?;
    match val.get_type() {
        types::CSS_FUNCTION => {
            parse_symbols_function(ac, &val, NAME)?;
        }
        // Any identifier is a <counter-style-name>.
        types::CSS_STRING | types::CSS_IDENT => {}
        _ => return Err(value_error(&val, NAME)),
    }
    expression.next();
    Ok(())
}

/// `parseSymbolsFunction(ac, value, caller)`: `symbols( <type>? [<string> | <image>]+ )`.
pub fn parse_symbols_function(
    _ac: &mut ApplContext,
    value: &CssValue,
    caller: &str,
) -> Result<CssFunction, InvalidParam> {
    let mut function = value.get_function()?;
    let mut got_symbol = false;
    if function.get_name() != "symbols" {
        return Err(unrecognize());
    }
    let exp = function.get_parameters_mut();
    while !exp.end() {
        let val = current_value(exp)?;
        let op = exp.get_operator();
        match val.get_type() {
            types::CSS_IDENT => {
                if got_symbol {
                    return Err(value_error(&val, caller));
                }
                if get_symbols_function_allowed_ident(val.get_ident()?).is_none() {
                    return Err(value_error(&val, caller));
                }
            }
            types::CSS_URL | types::CSS_IMAGE | types::CSS_STRING => got_symbol = true,
            _ => return Err(value_error(&val, caller)),
        }
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string(), caller]));
        }
        exp.next();
    }
    if !got_symbol {
        return Err(unrecognize());
    }
    Ok(function)
}
