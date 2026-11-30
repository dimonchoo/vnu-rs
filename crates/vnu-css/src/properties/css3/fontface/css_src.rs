//! Port of `org.w3c.css.properties.css3.fontface.CssSrc`.

use crate::properties::common::find_ident;
use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssFunction, CssIdent, types};

pub const NAME: &str = "src";

/// `_allowed_font_format_values`.
pub const ALLOWED_FONT_FORMAT: &[&str] = &[
    "woff",
    "truetype",
    "opentype",
    "woff2",
    "embedded-opentype",
    "collection",
    "svg",
];

/// `_allowed_font_technologies`.
pub const ALLOWED_FONT_TECHNOLOGIES: &[&str] = &["variations", "palettes", "incremental"];

/// `_allowed_font_feature_technologies`.
pub const ALLOWED_FONT_FEATURE_TECHNOLOGIES: &[&str] =
    &["features-opentype", "features-aat", "features-graphite"];

/// `_allowed_color_font_technologies`.
pub const ALLOWED_COLOR_FONT_TECHNOLOGIES: &[&str] = &[
    "color-COLRv0",
    "color-COLRv1",
    "color-SVG",
    "color-sbix",
    "color-CBDT",
];

/// `getMatchingFontFormat(ident)`.
pub fn get_matching_font_format(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_FONT_FORMAT)
}

/// `getMatchingColorFontTechnology(ident)`.
pub fn get_matching_color_font_technology(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_COLOR_FONT_TECHNOLOGIES)
}

/// `getMatchingFontTechnology(ident)`.
pub fn get_matching_font_technology(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_FONT_TECHNOLOGIES)
}

/// `getMatchingFontFeatureTechnology(ident)`.
pub fn get_matching_font_feature_technology(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_FONT_FEATURE_TECHNOLOGIES)
}

/// `isSingleTech(ident)`.
pub fn is_single_tech(ident: &CssIdent) -> bool {
    get_matching_font_technology(ident).is_some()
        || get_matching_font_feature_technology(ident).is_some()
        || get_matching_color_font_technology(ident).is_some()
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    while !expression.end() {
        let mut nex = CssExpression::new();
        while !expression.end() && expression.get_operator() == SPACE {
            nex.add_value(current_value(expression)?);
            expression.next();
        }
        if !expression.end() {
            nex.add_value(current_value(expression)?);
        }
        parse_src_layer(ac, &mut nex, check)?;
        if !expression.end() {
            let op = expression.get_operator();
            if op != COMMA {
                return Err(operator_error(op));
            }
            expression.next();
        }
    }
    Ok(())
}

/// `parseSrcLayer(ac, expression, check)`.
fn parse_src_layer(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    let mut got_url = false;
    let mut got_format = false;
    while !expression.end() {
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_URL => {
                if got_url {
                    return Err(value_error(&val, NAME));
                }
                got_url = true;
            }
            types::CSS_FUNCTION => {
                let f = val.get_function()?;
                match f.get_name().to_lowercase().as_str() {
                    "local" => {
                        if expression.get_count() > 1 {
                            return Err(unrecognize());
                        }
                        parse_local_function(ac, &f)?;
                    }
                    "tech" => parse_tech_function(ac, &f)?,
                    "format" => {
                        if got_format {
                            return Err(value_error(&val, NAME));
                        }
                        parse_format_function(ac, &f)?;
                        got_format = true;
                    }
                    _ => return Err(value_error(&val, NAME)),
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        expression.next();
    }
    Ok(())
}

/// `parseTechFunction(ac, f)`.
fn parse_tech_function(_ac: &mut ApplContext, f: &CssFunction) -> Result<(), InvalidParam> {
    let mut exp = f.get_parameters().clone();
    while !exp.end() {
        let val = current_value(&exp)?;
        let op = exp.get_operator();
        if !is_single_tech(val.get_ident()?) {
            return Err(value_error(&val, f.get_name()));
        }
        exp.next();
        if !exp.end() && op != COMMA {
            return Err(operator_error(op));
        }
    }
    Ok(())
}

/// `parseFormatFunction(ac, f)`.
fn parse_format_function(ac: &mut ApplContext, f: &CssFunction) -> Result<(), InvalidParam> {
    let mut exp = f.get_parameters().clone();
    let mut val = current_value(&exp)?;
    let mut op = exp.get_operator();
    match val.get_type() {
        types::CSS_STRING => {}
        types::CSS_IDENT if get_matching_font_format(val.get_ident()?).is_some() => {}
        _ => return Err(value_error(&val, f.get_name())),
    }
    exp.next();
    if !exp.end() {
        if op != SPACE {
            return Err(operator_error(op));
        }
        val = current_value(&exp)?;
        op = exp.get_operator();
        if val.get_type() != types::CSS_IDENT
            || *val.get_ident()? != CssIdent::get_ident("supports")
        {
            return Err(value_error(&val, f.get_name()));
        }
        exp.next();
        if op != SPACE || exp.end() {
            return Err(operator_error(op));
        }
        while !exp.end() {
            val = current_value(&exp)?;
            op = exp.get_operator();
            match val.get_type() {
                types::CSS_FUNCTION => {
                    let subf = val.get_function()?;
                    match subf.get_name().to_lowercase().as_str() {
                        "features" => parse_font_feature_technology(ac, &subf)?,
                        "color" => parse_color_font_technology(ac, &subf)?,
                        _ => return Err(value_error(&val, f.get_name())),
                    }
                }
                types::CSS_IDENT if get_matching_font_technology(val.get_ident()?).is_some() => {}
                _ => return Err(value_error(&val, f.get_name())),
            }
            exp.next();
            if op != COMMA && !exp.end() {
                return Err(operator_error(op));
            }
        }
    }
    Ok(())
}

/// `parseFontFeatureTechnology` / `parseColorFontTechnology`: one ident
/// from `table`.
fn parse_single_technology(f: &CssFunction, table: &[&'static str]) -> Result<(), InvalidParam> {
    let exp = f.get_parameters();
    if exp.get_count() > 1 {
        return Err(value_error(&exp.to_string_from_start(), f.get_name()));
    }
    let val = current_value(exp)?;
    if val.get_type() != types::CSS_IDENT {
        return Err(value_error(&val, f.get_name()));
    }
    if find_ident(val.get_ident()?, table).is_none() {
        return Err(value_error(&val, f.get_name()));
    }
    Ok(())
}

/// `parseFontFeatureTechnology(ac, f)`.
fn parse_font_feature_technology(
    _ac: &mut ApplContext,
    f: &CssFunction,
) -> Result<(), InvalidParam> {
    parse_single_technology(f, ALLOWED_FONT_FEATURE_TECHNOLOGIES)
}

/// `parseColorFontTechnology(ac, f)`.
fn parse_color_font_technology(_ac: &mut ApplContext, f: &CssFunction) -> Result<(), InvalidParam> {
    parse_single_technology(f, ALLOWED_COLOR_FONT_TECHNOLOGIES)
}

/// `parseLocalFunction(ac, f)`.
fn parse_local_function(_ac: &mut ApplContext, f: &CssFunction) -> Result<(), InvalidParam> {
    let mut exp = f.get_parameters().clone();
    while !exp.end() {
        let val = current_value(&exp)?;
        let op = exp.get_operator();
        match val.get_type() {
            types::CSS_STRING => {
                if exp.get_count() > 1 {
                    return Err(unrecognize());
                }
            }
            types::CSS_IDENT => {}
            _ => return Err(value_error(&val, f.get_name())),
        }
        if op != SPACE && exp.get_remaining_count() > 1 {
            return Err(operator_error(op));
        }
        exp.next();
    }
    Ok(())
}
