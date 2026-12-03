//! `image()`: an image list with an optional color fallback.

use super::*;

impl CssImage {
    /// `setImageList`: `image()`.
    pub fn set_image_list(
        &mut self,
        exp: &mut CssExpression,
        ac: &mut ApplContext,
    ) -> Result<(), InvalidParam> {
        self.name = "image".to_string();
        if exp.has_css_variable() {
            self.mark_css_variable();
        }
        let mut gotcolor = false;
        let mut v = Vec::new();
        while !exp.end() {
            let val = need_val(exp.get_value().cloned())?;
            let op = exp.get_operator();
            if gotcolor && !self.has_css_variable() {
                return Err(value_error(&val, "image()"));
            }
            match val.get_type() {
                types::CSS_URL | types::CSS_STRING => v.push(val),
                types::CSS_HASH_IDENT => {
                    v.push(Self::ident_or_hash_color(ac, &val, types::CSS_HASH_IDENT)?);
                    gotcolor = true;
                }
                types::CSS_COLOR => {
                    v.push(val);
                    gotcolor = true;
                }
                types::CSS_IDENT => {
                    if is_ident(&val, "currentColor") {
                        v.push(val);
                    } else {
                        v.push(Self::ident_or_hash_color(ac, &val, types::CSS_IDENT)?);
                    }
                    gotcolor = true;
                }
                _ => {
                    if !self.has_css_variable() {
                        return Err(value_error(&val, "image()"));
                    }
                }
            }
            exp.next();
            if !exp.end() && op != COMMA && !self.has_css_variable() {
                exp.starts();
                return Err(operator_error(op));
            }
        }
        self.value = Some(if v.len() == 1 {
            v.remove(0)
        } else {
            CssLayerList::with_values(v).into()
        });
        Ok(())
    }
}
