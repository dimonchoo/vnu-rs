//! Port of `org.w3c.css.properties.css3.page.CssSize`.

use crate::properties::common::{current_value, operator_error, unrecognize, value_error};
use crate::properties::common::{find_ident, value_is_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, types};

pub const NAME: &str = "size";

/// `allowed_modifier`.
pub const ALLOWED_MODIFIER: &[&str] = &["portrait", "landscape"];

/// `allowed_page_size`.
pub const ALLOWED_PAGE_SIZE: &[&str] = &["a5", "a4", "a3", "b5", "b4", "letter", "legal", "ledger"];

/// `getAllowedIdent(ident)`: a modifier.
pub fn get_allowed_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_MODIFIER)
}

/// `getAllowedSizeIdent(ident)`.
pub fn get_allowed_size_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_PAGE_SIZE)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut vals: Vec<CssValue> = Vec::new();
    // Java's flag names are swapped: `gotSize` guards the modifier table.
    let mut got_size = false;
    let mut got_modifier = false;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_checkable_value()?.check_equals_zero(ac, NAME)?;
                }
                vals.push(val.clone());
                val.get_checkable_value()?.check_positiveness(ac, NAME)?;
            }
            types::CSS_IDENT => {
                let ident = val.get_ident()?;
                if *ident == CssIdent::get_ident("auto") {
                    if expression.get_count() > 1 {
                        return Err(unrecognize());
                    }
                    vals.push(val.clone());
                } else {
                    let mut v = None;
                    if !got_size {
                        v = get_allowed_ident(ident);
                        got_size = v.is_some();
                    }
                    if v.is_none() && !got_modifier {
                        v = get_allowed_size_ident(ident);
                        got_modifier = v.is_some();
                    }
                    if v.is_none() {
                        return Err(value_error(&val, NAME));
                    }
                    vals.push(val.clone());
                }
            }
            _ => return Err(value_error(&val, NAME)),
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    if vals.len() > 1 {
        let (v1, v2) = (&vals[0], &vals[1]);
        if v1.get_type() != v2.get_type() {
            return Err(value_error(v2, NAME));
        }
        if v1.get_type() == types::CSS_IDENT
            && (value_is_ident(v1, "auto") || value_is_ident(v2, "auto"))
        {
            return Err(value_error(&"auto", NAME));
        }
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
        assert!(run(&["auto"]).is_ok());
        assert!(run(&["a4", "landscape"]).is_ok());
        assert!(run(&["portrait", "a4"]).is_ok());
        assert_eq!(run(&["auto", "a4"]).unwrap_err(), unrecognize());
        assert_eq!(run(&["a4", "a5"]).unwrap_err(), value_error(&"a5", NAME));
        assert_eq!(run(&["a4", "b", "c"]).unwrap_err(), unrecognize());
    }
}
