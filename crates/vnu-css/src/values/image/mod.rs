//! `org.w3c.css.values.CssImage`: `image()` and the gradient functions.

use std::fmt;

use crate::util::{ApplContext, InvalidParam};
use crate::values::operator::{COMMA, SPACE};
use crate::values::{
    CssCheckableValue, CssColor, CssExpression, CssIdent, CssLayerList, CssValue, CssValueList,
    find_ident, fixed_type, is_ident, need, need_val, null_pointer, operator_error, types,
    value_error,
};

mod color_stops;
mod conic;
mod image_list;
mod linear;
pub mod position;
mod radial;

const EXTENT_KEYWORDS: &[&str] = &[
    "closest-corner",
    "closest-side",
    "farthest-corner",
    "farthest-side",
];
const IMAGE_TAGS: &[&str] = &["ltr", "rtl"];

#[derive(Clone, Debug, Default)]
pub struct CssImage {
    name: String,
    value: Option<CssValue>,
    contains_variable: bool,
}

fixed_type!(CssImage, types::CSS_IMAGE);

fn ident(name: &str) -> CssValue {
    CssIdent::get_ident(name).into()
}

impl CssImage {
    pub fn new() -> CssImage {
        CssImage::default()
    }

    pub fn has_css_variable(&self) -> bool {
        self.contains_variable
    }

    pub fn mark_css_variable(&mut self) {
        self.contains_variable = true;
    }

    /// `isVerticalIdent`.
    pub fn is_vertical_ident(id: &CssIdent) -> bool {
        find_ident(id, &["top", "bottom"]).is_some()
    }

    /// `getLinearGradientIdent`.
    pub fn get_linear_gradient_ident(id: &CssIdent) -> Option<&'static str> {
        find_ident(id, &["left", "right", "top", "bottom"])
    }

    /// `getExtentIdent`.
    pub fn get_extent_ident(id: &CssIdent) -> Option<&'static str> {
        find_ident(id, EXTENT_KEYWORDS)
    }

    /// `getImageTag`.
    pub fn get_image_tag(id: &CssIdent) -> Option<&'static str> {
        find_ident(id, IMAGE_TAGS)
    }

    /// `getShape`.
    pub fn get_shape(id: &CssIdent) -> Option<&'static str> {
        find_ident(id, &["circle", "ellipse"])
    }

    pub fn get_name(&self) -> &str {
        &self.name
    }

    /// A hash color or a named color as Java builds it for `image()` and
    /// color stops: the parsed color, or the value itself when its raw type
    /// differs (a `var()`, ...).
    fn ident_or_hash_color(
        ac: &ApplContext,
        val: &CssValue,
        raw: i32,
    ) -> Result<CssValue, InvalidParam> {
        let mut c = CssColor::new();
        if val.get_type() == types::CSS_HASH_IDENT {
            c.set_short_rgb_color(&val.get_hash_ident()?.to_string(), ac)?;
        } else {
            c.set_ident_color(&val.get_ident()?.to_string(), ac)?;
        }
        Ok(if val.get_raw_type() == raw {
            c.into()
        } else {
            val.clone()
        })
    }
}

impl fmt::Display for CssImage {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.value {
            Some(v) => write!(f, "{}({v})", self.name),
            None => write!(f, "{}(null)", self.name),
        }
    }
}

/// Java `equals`: same name and same value.
impl PartialEq for CssImage {
    fn eq(&self, other: &Self) -> bool {
        self.name == other.name && self.value == other.value
    }
}
