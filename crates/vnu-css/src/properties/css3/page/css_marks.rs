//! Port of `org.w3c.css.properties.css3.page.CssMarks`.

use crate::properties::common::{
    current_value, find_ident, operator_error, unrecognize, value_error, value_is_ident,
};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "marks";

/// `allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["crop", "cross"];

/// `getAllowedIdent(ident)`.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

pub fn parse(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    // `inherit` or `none`, which must stay alone.
    let mut single = false;
    let mut vals: Vec<&'static str> = Vec::new();
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT {
            return Err(value_error(&val, NAME));
        }
        if value_is_ident(&val, "inherit") {
            if expression.get_count() > 1 {
                return Err(unrecognize());
            }
            single = true;
        } else if value_is_ident(&val, "none") {
            single = true;
        } else if let Some(v) = get_allowed_ident(val.get_ident()?) {
            vals.push(v);
        } else {
            return Err(value_error(&val, NAME));
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    // Java reports the table's own ident, so in lower case.
    if let Some(first) = vals.first()
        && (single || (vals.len() == 2 && vals[0] == vals[1]))
    {
        return Err(value_error(first, NAME));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(words: &[&str]) -> Result<(), InvalidParam> {
        let mut e = CssExpression::new();
        for w in words {
            e.add_value(CssIdent::get_ident(w));
        }
        parse(&mut ApplContext::default(), &mut e, true)
    }

    #[test]
    fn idents() {
        assert!(run(&["CROP", "cross"]).is_ok());
        assert!(run(&["none"]).is_ok());
        assert_eq!(
            run(&["crop", "crop"]).unwrap_err(),
            value_error(&"crop", NAME)
        );
        assert_eq!(
            run(&["none", "crop"]).unwrap_err(),
            value_error(&"crop", NAME)
        );
        assert_eq!(run(&["inherit", "crop"]).unwrap_err(), unrecognize());
        assert_eq!(run(&["foo"]).unwrap_err(), value_error(&"foo", NAME));
    }
}
