//! Port of `org.w3c.css.properties.css3.CssVoiceFamily`.

use crate::properties::common::{current_value, find_ident};
use crate::util::{ApplContext, InvalidParam};
use crate::values::{
    CssExpression, CssIdent, CssValue, CssValueList,
    operator::{COMMA, SPACE},
    types,
};

pub const NAME: &str = "voice-family";

const GENERIC_VOICES: &[&str] = &["male", "female", "neutral"];
const AGE: &[&str] = &["child", "young", "old"];

pub fn get_generic_voice_name(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, GENERIC_VOICES)
}

pub fn get_age(ident: &CssIdent) -> Option<&'static str> {
    find_ident(ident, AGE)
}

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    // Each family: its single value, or `None` for a value list.
    let mut values: Vec<Option<CssValue>> = Vec::new();
    while !expression.end() {
        let mut op = expression.get_operator();
        let mut val = current_value(expression)?;
        match val.get_type() {
            types::CSS_STRING | types::CSS_IDENT => {
                let mut css_values = vec![val];
                while op == SPACE && expression.get_remaining_count() > 1 {
                    expression.next();
                    op = expression.get_operator();
                    val = current_value(expression)?;
                    match val.get_type() {
                        types::CSS_IDENT | types::CSS_STRING | types::CSS_NUMBER => {
                            css_values.push(val)
                        }
                        _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
                    }
                }
                values.push(check_expression(ac, css_values, check)?);
            }
            _ => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
        }
        expression.next();
        if !expression.end() && op != COMMA {
            return Err(InvalidParam::new("operator", &[&op.to_string()]));
        }
    }
    // `checkValues`: `inherit == val` is an identity test on the interned
    // idents, so only the exact lowercase spellings match.
    if values.len() > 1 {
        for val in values.iter().flatten() {
            if matches!(val, CssValue::Ident(i) if matches!(i.to_string().as_str(), "inherit" | "preserve"))
            {
                return Err(InvalidParam::new("unrecognize", &[]));
            }
        }
    }
    Ok(())
}

/// `checkExpression`: one family. Returns its value when it is a single one.
fn check_expression(
    ac: &mut ApplContext,
    values: Vec<CssValue>,
    _check: bool,
) -> Result<Option<CssValue>, InvalidParam> {
    let mut got_age = false;
    let mut got_num = false;
    let mut name_val: Option<&CssValue> = None;
    let mut identl: Option<usize> = None;
    for val in &values {
        if !got_age
            && name_val.is_none()
            && val.get_type() == types::CSS_IDENT
            && get_age(val.get_ident()?).is_some()
        {
            got_age = true;
            continue;
        }
        if got_num {
            return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
        }
        match val.get_type() {
            types::CSS_STRING => {
                if name_val.is_some() {
                    return Err(InvalidParam::new("value", &[&val.to_string(), NAME]));
                }
                name_val = Some(val);
            }
            types::CSS_IDENT => {
                if name_val.is_none() {
                    name_val = Some(val);
                    identl = Some(0);
                }
                match identl.as_mut() {
                    Some(n) => *n += 1,
                    None => return Err(InvalidParam::new("value", &[&val.to_string(), NAME])),
                }
            }
            types::CSS_NUMBER => {
                val.get_checkable_value()?
                    .check_strict_positiveness(ac, NAME)?;
                got_num = true;
            }
            _ => {}
        }
    }
    if values.len() == 1 {
        let Some(name_val) = name_val else {
            return Err(InvalidParam::new("value", &[&values[0].to_string(), NAME]));
        };
        return Ok(Some(name_val.clone()));
    }
    if got_num || got_age {
        if identl != Some(1) {
            let list = CssValueList::with_values(values);
            return Err(InvalidParam::new("value", &[&list.to_string(), NAME]));
        }
        if let Some(name_val) = name_val
            && name_val.get_type() == types::CSS_IDENT
            && get_generic_voice_name(name_val.get_ident()?).is_none()
        {
            return Err(InvalidParam::new("value", &[&name_val.to_string(), NAME]));
        }
    }
    Ok(None)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ident(s: &str) -> CssValue {
        CssIdent::get_ident(s).into()
    }

    fn run(vals: &[(&str, char)]) -> Result<(), InvalidParam> {
        let mut e = CssExpression::new();
        for (v, op) in vals {
            e.add_value(ident(v));
            e.set_operator(*op);
        }
        parse(&mut ApplContext::default(), &mut e, true)
    }

    #[test]
    fn checks_families() {
        assert!(run(&[("old", SPACE), ("male", COMMA), ("female", SPACE)]).is_ok());
        let err = run(&[("old", SPACE), ("foo", SPACE)]).unwrap_err();
        assert!(err.message.contains("foo"), "{}", err.message);
        let err = run(&[("old", SPACE), ("a", SPACE), ("b", SPACE)]).unwrap_err();
        assert!(err.message.contains("old a b"), "{}", err.message);
        assert_eq!(run(&[("child", SPACE)]).unwrap_err().error_type, "value");
        assert_eq!(
            run(&[("inherit", COMMA), ("male", SPACE)])
                .unwrap_err()
                .error_type,
            "unrecognize"
        );
    }
}
