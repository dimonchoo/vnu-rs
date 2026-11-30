//! Port of `org.w3c.css.properties.css3.CssFontVariant`.

use super::{
    css_font_variant_alternates, css_font_variant_caps, css_font_variant_east_asian,
    css_font_variant_ligatures, css_font_variant_numeric, css_font_variant_position,
};
use crate::properties::common::{
    current_value, empty_list_get, operator_error, unrecognize, value_error,
};
use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::SPACE;
use crate::values::{CssExpression, CssIdent, types};

pub const NAME: &str = "font-variant";

type SubParse = fn(&mut ApplContext, &mut CssExpression, bool) -> Result<(), InvalidParam>;

pub fn parse(
    ac: &mut ApplContext,
    expression: &mut CssExpression,
    check: bool,
) -> Result<(), InvalidParam> {
    if check && expression.get_count() > 18 {
        return Err(unrecognize());
    }
    let mut got_value = false;
    // Sub-expressions in Java's final parse order: alt, cap, asi, lig, pos, num.
    let mut exps: [Option<CssExpression>; 6] = Default::default();
    const ALT: usize = 0;
    const CAP: usize = 1;
    const ASI: usize = 2;
    const LIG: usize = 3;
    const POS: usize = 4;
    const NUM: usize = 5;
    while !expression.end() {
        let val = current_value(expression)?;
        let op = expression.get_operator();
        let slot = match val.get_type() {
            types::CSS_FUNCTION => Some(ALT),
            types::CSS_IDENT => {
                let id = val.get_ident()?;
                if CssIdent::is_css_wide(id) || CssIdent::get_ident("normal") == *id {
                    if expression.get_count() != 1 {
                        return Err(value_error(&val, NAME));
                    }
                    got_value = true;
                    None
                } else if CssIdent::get_ident("none") == *id {
                    got_value = true;
                    None
                } else if css_font_variant_caps::get_allowed_value(id).is_some() {
                    Some(CAP)
                } else if css_font_variant_numeric::get_allowed_value(id).is_some() {
                    Some(NUM)
                } else if css_font_variant_ligatures::get_allowed_value(id).is_some() {
                    Some(LIG)
                } else if css_font_variant_east_asian::get_allowed_value(id).is_some() {
                    Some(ASI)
                } else if css_font_variant_position::get_allowed_value(id).is_some() {
                    Some(POS)
                } else if css_font_variant_alternates::get_allowed_ident(id).is_some() {
                    Some(ALT)
                } else {
                    return Err(value_error(&val, NAME));
                }
            }
            _ => return Err(value_error(&val, NAME)),
        };
        if let Some(i) = slot {
            exps[i]
                .get_or_insert_with(CssExpression::new)
                .add_value(val);
        }
        if op != SPACE {
            return Err(operator_error(op));
        }
        expression.next();
    }
    if !got_value {
        let parsers: [SubParse; 6] = [
            css_font_variant_alternates::parse,
            css_font_variant_caps::parse,
            css_font_variant_east_asian::parse,
            css_font_variant_ligatures::parse,
            css_font_variant_position::parse,
            css_font_variant_numeric::parse,
        ];
        let mut found = false;
        for (exp, sub) in exps.iter_mut().zip(parsers) {
            if let Some(e) = exp {
                sub(ac, e, check)?;
                found = true;
            }
        }
        if !found {
            // `vlist.get(0)` on an empty list.
            return Err(empty_list_get());
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn expr(idents: &[&str]) -> CssExpression {
        let mut e = CssExpression::new();
        for s in idents {
            e.add_value(CssIdent::get_ident(s));
        }
        e
    }

    #[test]
    fn mixed_sub_values_are_ok() {
        let mut e = expr(&["small-caps", "slashed-zero", "common-ligatures"]);
        assert!(parse(&mut ApplContext::default(), &mut e, true).is_ok());
    }

    #[test]
    fn two_caps_fail_in_sub_property() {
        let mut e = expr(&["small-caps", "unicase"]);
        let err = parse(&mut ApplContext::default(), &mut e, true).unwrap_err();
        assert_eq!(err.error_type, "unrecognize");
    }

    #[test]
    fn normal_must_be_alone() {
        let mut e = expr(&["normal", "small-caps"]);
        let err = parse(&mut ApplContext::default(), &mut e, true).unwrap_err();
        assert_eq!(err.error_type, "value");
    }
}
