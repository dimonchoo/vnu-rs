//! Port of `org.w3c.css.properties.css3.CssPositionArea`.

use crate::properties::common::{current_value, find_ident};
use crate::properties::common::{operator_error, unrecognize, value_error};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, CssValue, CssValueList, types};

pub const NAME: &str = "position-area";

/// `keywordPairs`: each entry is the two axis keyword lists of one grid.
const KEYWORD_PAIRS: &[[&[&str]; 2]] = &[
    [
        &[
            "left",
            "center",
            "right",
            "span-left",
            "span-right",
            "x-start",
            "x-end",
            "span-x-start",
            "span-x-end",
            "self-x-start",
            "self-x-end",
            "span-self-x-start",
            "span-self-x-end",
            "span-all",
        ],
        &[
            "top",
            "center",
            "bottom",
            "span-top",
            "span-bottom",
            "y-start",
            "y-end",
            "span-y-start",
            "span-y-end",
            "self-y-start",
            "self-y-end",
            "span-self-y-start",
            "span-self-y-end",
            "span-all",
        ],
    ],
    [
        &[
            "block-start",
            "center",
            "block-end",
            "span-block-start",
            "span-block-end",
            "span-all",
        ],
        &[
            "inline-start",
            "center",
            "inline-end",
            "span-inline-start",
            "span-inline-end",
            "span-all",
        ],
    ],
    [
        &[
            "self-block-start",
            "center",
            "self-block-end",
            "span-self-block-start",
            "span-self-block-end",
            "span-all",
        ],
        &[
            "self-inline-start",
            "center",
            "self-inline-end",
            "span-self-inline-start",
            "span-self-inline-end",
            "span-all",
        ],
    ],
    [
        &[
            "start",
            "center",
            "end",
            "span-start",
            "span-end",
            "span-all",
        ],
        &[
            "start",
            "center",
            "end",
            "span-start",
            "span-end",
            "span-all",
        ],
    ],
    [
        &[
            "self-start",
            "center",
            "self-end",
            "span-self-start",
            "span-self-end",
            "span-all",
        ],
        &[
            "self-start",
            "center",
            "self-end",
            "span-self-start",
            "span-self-end",
            "span-all",
        ],
    ],
];

/// `isAreaKeyword(ident)`.
pub fn is_area_keyword(ident: &CssIdent) -> bool {
    KEYWORD_PAIRS
        .iter()
        .any(|pair| find_ident(ident, pair[0]).is_some() || find_ident(ident, pair[1]).is_some())
}

/// `isAreaPair(first, second)`.
fn is_area_pair(first: &CssIdent, second: &CssIdent) -> bool {
    KEYWORD_PAIRS.iter().any(|pair| {
        (find_ident(first, pair[0]).is_some() && find_ident(second, pair[1]).is_some())
            || (find_ident(first, pair[1]).is_some() && find_ident(second, pair[0]).is_some())
    })
}

/// `parsePositionArea(ac, expression, propertyName)`.
pub fn parse_position_area(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    if expression.get_count() > 2 {
        return Err(unrecognize());
    }
    let mut values: Vec<CssValue> = Vec::new();
    let mut first: Option<CssIdent> = None;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        if val.get_type() != types::CSS_IDENT || !is_area_keyword(val.get_ident()?) {
            return Err(value_error(&val, caller));
        }
        let id = val.get_ident()?.clone();
        if let Some(f) = &first {
            if !is_area_pair(f, &id) {
                return Err(value_error(&val, caller));
            }
        } else {
            first = Some(id);
        }
        values.push(val);
        expression.next();
        if !expression.end() && op != SPACE {
            return Err(operator_error(op));
        }
    }
    if values.len() == 1 {
        return Ok(values.remove(0));
    }
    Ok(CssValueList::with_values(values).into())
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    _check: bool,
) -> Result<(), InvalidParam> {
    let val = current_value(expression)?;
    if val.get_type() == types::CSS_IDENT {
        let id = val.get_ident()?;
        if CssIdent::is_css_wide(id) || CssIdent::get_ident("none") == *id {
            if expression.get_count() > 1 {
                return Err(value_error(&val, NAME));
            }
            expression.next();
            return Ok(());
        }
    }
    parse_position_area(ac, expression, NAME)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(idents: &[&str]) -> Result<(), InvalidParam> {
        let mut e = CssExpression::new();
        for s in idents {
            e.add_value(CssIdent::get_ident(s));
        }
        parse(&mut ApplContext::default(), &mut e, true)
    }

    #[test]
    fn pairs() {
        assert!(run(&["top", "left"]).is_ok());
        assert!(run(&["span-all"]).is_ok());
        assert!(run(&["block-start", "inline-end"]).is_ok());
        assert!(run(&["none"]).is_ok());
        assert_eq!(run(&["left", "right"]).unwrap_err().error_type, "value");
        assert_eq!(run(&["foo"]).unwrap_err().error_type, "value");
        assert_eq!(
            run(&["top", "left", "center"]).unwrap_err().error_type,
            "unrecognize"
        );
    }
}
