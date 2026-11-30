//! Port of `org.w3c.css.properties.css3.CssListStyle`.

use super::{css_list_style_position, css_list_style_type};
use crate::properties::common::current_value;
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "list-style";

const NONE: &str = "none";

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 3 {
        return Err(unrecognize());
    }
    let mut got_image = false;
    let mut got_position = false;
    let mut got_type = false;
    let mut nbnone = 0;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_IMAGE | types::CSS_URL => {
                if got_image {
                    return Err(value_error(&val, NAME));
                }
                got_image = true;
            }
            types::CSS_FUNCTION => {
                if got_type {
                    return Err(value_error(&NONE, NAME));
                }
                css_list_style_type::parse_symbols_function(ac, &val, NAME)?;
                got_type = true;
            }
            types::CSS_STRING => {
                if got_type {
                    return Err(value_error(&NONE, NAME));
                }
                got_type = true;
            }
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) {
                    if expression.get_count() > 1 {
                        return Err(unrecognize());
                    }
                    got_image = true;
                    got_position = true;
                    got_type = true;
                } else if CssIdent::get_ident(NONE) == *id {
                    nbnone += 1;
                } else if !got_position && css_list_style_position::get_allowed_ident(id).is_some()
                {
                    got_position = true;
                } else if !got_type {
                    // Any other identifier is a <counter-style-name>.
                    got_type = true;
                } else {
                    return Err(value_error(&val, NAME));
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    let bad_none = match nbnone {
        0 => false,
        1 => got_image && got_type,
        2 => got_image || got_type,
        _ => true,
    };
    if bad_none {
        return Err(value_error(&NONE, NAME));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::CssString;

    fn expr(idents: &[&str]) -> CssExpression {
        let mut e = CssExpression::new();
        for s in idents {
            e.add_value(CssIdent::get_ident(s));
        }
        e.starts();
        e
    }

    #[test]
    fn none_combinations() {
        let mut ac = ApplContext::default();
        for v in [
            &["none"][..],
            &["none", "none"],
            &["inside", "none"],
            &["square", "none"],
            &["foo", "outside"],
        ] {
            assert!(parse(&mut ac, &mut expr(v), true).is_ok(), "{v:?}");
        }
        let e = parse(&mut ac, &mut expr(&["none", "none", "none"]), true).unwrap_err();
        assert_eq!(e.message, value_error(&NONE, NAME).message);
        let e = parse(&mut ac, &mut expr(&["square", "none", "none"]), true).unwrap_err();
        assert_eq!(e.error_type, "value");
        let e = parse(&mut ac, &mut expr(&["square", "disc"]), true).unwrap_err();
        assert_eq!(e.message, value_error(&"disc", NAME).message);
    }

    #[test]
    fn string_after_type_reports_none() {
        let mut ac = ApplContext::default();
        let mut e = expr(&["disc"]);
        e.add_value(CssString::new());
        e.starts();
        let err = parse(&mut ac, &mut e, true).unwrap_err();
        assert_eq!(err.message, value_error(&NONE, NAME).message);
    }
}
