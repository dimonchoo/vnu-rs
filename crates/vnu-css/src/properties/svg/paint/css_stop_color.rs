//! Port of `org.w3c.css.properties.svg.CssStopColor`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::properties::css3::color::css_color;
use crate::properties::svg::paint::css_fill::parse_icc_color;
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, types};

pub const NAME: &str = "stop-color";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    parse_color(ac, expression, check, NAME)
}

/// `parseColor(ac, expression, check, property)`: a color, then an optional
/// `icc-color()`.
pub fn parse_color(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
    caller: &str,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut got_color = false;
    let mut got_icc_color = false;
    while !expression.end() {
        let op = expression.get_operator();
        let val = current_value(expression)?;
        match val.get_type() {
            types::CSS_IDENT => {
                // Java's CSS-wide and `currentColor` checks have no `break`:
                // every identifier ends up in the color parser.
                if expression.get_count() > 1 || got_color {
                    return Err(value_error(&val, caller));
                }
                let mut nex = CssExpression::new();
                nex.add_value(val.clone());
                // TODO(css-version): CSS1 is "unrecognize" and CSS2/2.1
                // use the css21 color; CSS3 or later is assumed.
                css_color::parse(ac, &mut nex, check)?;
                got_color = true;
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
            }
            types::CSS_COLOR => {
                if got_color {
                    return Err(value_error(&val, caller));
                }
                got_color = true;
            }
            types::CSS_FUNCTION => {
                let f = val.get_function()?;
                if got_color || got_icc_color || f.get_name() != "icc-color" {
                    return Err(value_error(&val, caller));
                }
                parse_icc_color(ac, &f, check)?;
                got_icc_color = true;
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
