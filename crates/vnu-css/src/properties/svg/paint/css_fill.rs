//! Port of `org.w3c.css.properties.svg.CssFill`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::properties::css3::color::css_color;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{CssExpression, CssFunction, CssIdent, types};

pub const NAME: &str = "fill";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_paint(ac, expression, check, NAME)
}

/// `parsePaint(ac, expression, check, property)`, shared with `stroke` and
/// `stop-color`.
pub fn parse_paint(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    let mut got_values = false;
    let mut got_color = false;
    let mut got_func_iri = false;
    let mut got_icc_color = false;
    while !expression.end() {
        let op = expression.get_operator();
        let val = current_value(expression)?;
        let count = expression.get_count();
        let too_many = (count > 1 && !got_func_iri) || (count > 2 && got_func_iri);
        match val.get_type() {
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    if count > 1 {
                        return Err(value_error(&val, caller));
                    }
                } else if *id == CssIdent::get_ident("none") {
                    if too_many {
                        return Err(value_error(&val, caller));
                    }
                    got_values = true;
                } else if *id == CssIdent::get_ident("currentColor") {
                    if too_many {
                        return Err(value_error(&val, caller));
                    }
                    got_values = true;
                    got_color = true;
                } else {
                    if count > 1 || got_color {
                        return Err(value_error(&val, caller));
                    }
                    let mut nex = CssExpression::new();
                    nex.add_value(val.clone());
                    // TODO(css-version): CSS1 is "unrecognize" and CSS2/2.1
                    // use the css21 color; CSS3 or later is assumed.
                    css_color::parse(ac, &mut nex, check)?;
                    got_values = true;
                    got_color = true;
                }
            }
            types::CSS_HASH_IDENT => {
                if got_color {
                    return Err(value_error(&val, caller));
                }
                // `setShortRGBColor`, which the css3 color parser runs too.
                let mut nex = CssExpression::new();
                nex.add_value(val.clone());
                css_color::parse(ac, &mut nex, false)?;
                got_color = true;
                got_values = true;
            }
            types::CSS_COLOR => {
                if got_color {
                    return Err(value_error(&val, caller));
                }
                got_color = true;
                got_values = true;
            }
            types::CSS_URL => {
                if got_color || got_func_iri || got_values {
                    return Err(value_error(&val, caller));
                }
                got_func_iri = true;
                got_values = true;
            }
            types::CSS_FUNCTION => {
                let f = val.get_function()?;
                if got_color || got_func_iri || got_icc_color || f.get_name() != "icc-color" {
                    return Err(value_error(&val, caller));
                }
                parse_icc_color(ac, &f, check)?;
                got_icc_color = true;
                got_values = true;
            }
            _ => return Err(value_error(&val, caller)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}

/// `parseIccColor(ac, f, check)`: an identifier, then numbers.
pub fn parse_icc_color(
    _ac: &mut ApplContext,
    f: &CssFunction,
    _check: bool,
) -> Result<(), InvalidParam> {
    let mut got_ident = false;
    let mut expression = f.get_parameters().clone();
    while !expression.end() {
        let op = expression.get_operator();
        let val = current_value(&expression)?;
        match val.get_type() {
            types::CSS_NUMBER if got_ident => {}
            types::CSS_IDENT if !got_ident => got_ident = true,
            _ => return Err(value_error(&val, f.get_name())),
        }
        if op != SPACE && op != COMMA {
            return Err(operator_error(op));
        }
        expression.next();
    }
    Ok(())
}
