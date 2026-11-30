//! `<position>` checks from `org.w3c.css.properties.css3.CssBackgroundPosition`,
//! kept with the values so `CssImage` does not depend on the properties.

use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{
    CssExpression, CssIdent, CssValue, CssValueList, current_value, find_ident, null_pointer, types,
};

/// `CssBackgroundPosition.allowed_values`.
pub const ALLOWED_VALUES: &[&str] = &["top", "bottom", "left", "right", "center"];

/// `getMatchingIdent(ident)`.
pub fn get_matching_ident(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, ALLOWED_VALUES)
}

/// `isHorizontal(ident)`.
pub fn is_horizontal(ident: &CssIdent) -> bool {
    CssIdent::get_ident("left") == *ident || CssIdent::get_ident("right") == *ident
}

/// `isVertical(ident)`.
pub fn is_vertical(ident: &CssIdent) -> bool {
    CssIdent::get_ident("top") == *ident || CssIdent::get_ident("bottom") == *ident
}

/// `checkSyntax(ac, expression, caller)`: the `<position>` grammar shared by
/// `background-position`, `object-position`, ...
pub fn check_syntax(
    _ac: &mut ApplContext,
    expression: &mut CssExpression,
    caller: &str,
) -> Result<CssValue, InvalidParam> {
    let mut v: Vec<CssValue> = Vec::new();
    let nb_values = expression.get_count();
    let (mut nb_length, mut nb_percentage, mut nb_keyword) = (0, 0, 0);

    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        match val.get_type() {
            types::CSS_NUMBER | types::CSS_LENGTH => {
                if val.get_type() == types::CSS_NUMBER {
                    val.get_length()?;
                }
                nb_length += 1;
            }
            types::CSS_PERCENTAGE => nb_percentage += 1,
            types::CSS_IDENT => nb_keyword += 1,
            _ => return Err(InvalidParam::new("unrecognize", &[&val.to_string()])),
        }
        v.push(val);
        if op != SPACE {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
        expression.next();
    }
    let ret: CssValue = CssValueList::with_values(v.clone()).into();
    if nb_keyword > 2 || nb_length > 2 || nb_percentage > 2 {
        return Err(InvalidParam::new("value", &[&ret.to_string(), caller]));
    }
    match nb_keyword {
        0 => {}
        1 => match nb_values {
            1 => {
                if get_matching_ident(v[0].get_ident()?).is_none() {
                    return Err(InvalidParam::new("value", &[&v[0].to_string(), caller]));
                }
            }
            2 => {
                let val0 = &v[0];
                if val0.get_type() == types::CSS_IDENT {
                    let Some(ident) = get_matching_ident(val0.get_ident()?) else {
                        return Err(InvalidParam::new("value", &[&val0.to_string(), caller]));
                    };
                    if is_vertical(&CssIdent::get_ident(ident)) {
                        return Err(InvalidParam::new(
                            "incompatible",
                            &[ident, &v[1].to_string()],
                        ));
                    }
                } else {
                    let value1 = &v[1];
                    if value1.get_type() != types::CSS_IDENT {
                        return Err(InvalidParam::new("value", &[&value1.to_string(), caller]));
                    }
                    if get_matching_ident(value1.get_ident()?).is_none() {
                        return Err(InvalidParam::new("value", &[&value1.to_string(), caller]));
                    }
                    if is_horizontal(value1.get_ident()?) {
                        return Err(InvalidParam::new(
                            "incompatible",
                            &[&val0.to_string(), &value1.to_string()],
                        ));
                    }
                }
            }
            _ => return Err(InvalidParam::new("value", &[&ret.to_string(), caller])),
        },
        _ => {
            let mut got_ident = false;
            let mut id1: Option<CssIdent> = None;
            let mut id2: Option<CssIdent> = None;
            let mut off1 = false;
            let mut off2 = false;
            for a_value in &v {
                match a_value.get_type() {
                    types::CSS_IDENT => {
                        let id = a_value.get_ident()?;
                        if get_matching_ident(id).is_none() {
                            return Err(InvalidParam::new(
                                "value",
                                &[&a_value.to_string(), caller],
                            ));
                        }
                        got_ident = true;
                        match &id1 {
                            None => id1 = Some(id.clone()),
                            Some(first) => {
                                if (is_vertical(first) && is_vertical(id))
                                    || (is_horizontal(first) && is_horizontal(id))
                                {
                                    return Err(InvalidParam::new(
                                        "incompatible",
                                        &[&first.to_string(), &id.to_string()],
                                    ));
                                }
                                id2 = Some(id.clone());
                            }
                        }
                    }
                    types::CSS_NUMBER | types::CSS_PERCENTAGE | types::CSS_LENGTH => {
                        if !got_ident {
                            return Err(InvalidParam::new(
                                "unrecognize",
                                &[&a_value.to_string(), caller],
                            ));
                        }
                        if id2.is_none() {
                            off1 = true;
                        } else {
                            off2 = true;
                        }
                        got_ident = false;
                    }
                    _ => {}
                }
            }
            // Two keywords were counted, so both are set.
            let (id1, id2) = match (id1, id2) {
                (Some(a), Some(b)) => (a, b),
                _ => return Err(null_pointer()),
            };
            let bad = if is_vertical(&id1) || is_horizontal(&id2) {
                (off1 && !is_vertical(&id1)) || (off2 && !is_horizontal(&id2))
            } else {
                (off2 && !is_vertical(&id2)) || (off1 && !is_horizontal(&id1))
            };
            if bad {
                return Err(InvalidParam::new(
                    "incompatible",
                    &[&id1.to_string(), &id2.to_string()],
                ));
            }
        }
    }
    Ok(ret)
}
