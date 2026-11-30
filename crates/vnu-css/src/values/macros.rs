//! Macros behind the `CssValue` dispatch and the boilerplate of the value
//! classes (`fixed_type!`, `variable_flag!`).

macro_rules! from_value {
    ($($variant:ident($ty:ty)),* $(,)?) => {$(
        impl From<$ty> for CssValue {
            fn from(v: $ty) -> Self {
                CssValue::$variant(v)
            }
        }
    )*};
}
pub(crate) use from_value;

macro_rules! from_boxed_value {
    ($($variant:ident($ty:ty)),* $(,)?) => {$(
        impl From<$ty> for CssValue {
            fn from(v: $ty) -> Self {
                CssValue::$variant(Box::new(v))
            }
        }
    )*};
}
pub(crate) use from_boxed_value;

/// Runs `$body` with `$v` bound to the inner value of any variant.
macro_rules! each_variant {
    ($self:expr, $v:ident => $body:expr) => {
        match $self {
            CssValue::Ident($v) => $body,
            CssValue::String($v) => $body,
            CssValue::Url($v) => $body,
            CssValue::Color($v) => $body,
            CssValue::Percentage($v) => $body,
            CssValue::Number($v) => $body,
            CssValue::Length($v) => $body,
            CssValue::Angle($v) => $body,
            CssValue::Time($v) => $body,
            CssValue::Frequency($v) => $body,
            CssValue::Resolution($v) => $body,
            CssValue::Function($v) => $body,
            CssValue::UnicodeRange($v) => $body,
            CssValue::Ratio($v) => $body,
            CssValue::Switch($v) => $body,
            CssValue::HashIdent($v) => $body,
            CssValue::Image($v) => $body,
            CssValue::Volume($v) => $body,
            CssValue::Semitone($v) => $body,
            CssValue::Calc($v) => $body,
            CssValue::Attr($v) => $body,
            CssValue::Flex($v) => $body,
            CssValue::Bracket($v) => $body,
            CssValue::Comparator($v) => $body,
            CssValue::MathFunction($v) => $body,
            CssValue::Variable($v) => $body,
            CssValue::VariableDefinition($v) => $body,
            CssValue::Env($v) => $body,
            CssValue::DashedIdent($v) => $body,
            CssValue::Anchor($v) => $body,
            CssValue::ANPlusB($v) => $body,
            CssValue::ValueList($v) => $body,
            CssValue::LayerList($v) => $body,
        }
    };
}
pub(crate) use each_variant;

/// Runs `$body` with `$v` bound to the inner value of a checkable variant,
/// or evaluates `$other` for the rest.
macro_rules! checkable_variant {
    ($self:expr, $v:ident => $body:expr, _ => $other:expr) => {
        match $self {
            CssValue::Anchor($v) => $body,
            CssValue::Angle($v) => $body,
            CssValue::Attr($v) => $body,
            CssValue::Calc($v) => $body,
            CssValue::Frequency($v) => $body,
            CssValue::Env($v) => $body,
            CssValue::Flex($v) => $body,
            CssValue::Length($v) => $body,
            CssValue::Number($v) => $body,
            CssValue::MathFunction($v) => $body,
            CssValue::Percentage($v) => $body,
            CssValue::Time($v) => $body,
            CssValue::Semitone($v) => $body,
            CssValue::Volume($v) => $body,
            CssValue::Variable($v) => $body,
            _ => $other,
        }
    };
}
pub(crate) use checkable_variant;

/// Like `checkable_variant!`, for the unboxed checkable variants only.
macro_rules! plain_checkable_variant {
    ($self:expr, $v:ident => $body:expr, _ => $other:expr) => {
        match $self {
            CssValue::Angle($v) => $body,
            CssValue::Frequency($v) => $body,
            CssValue::Flex($v) => $body,
            CssValue::Length($v) => $body,
            CssValue::Number($v) => $body,
            CssValue::Percentage($v) => $body,
            CssValue::Time($v) => $body,
            CssValue::Semitone($v) => $body,
            CssValue::Volume($v) => $body,
            _ => $other,
        }
    };
}
pub(crate) use plain_checkable_variant;

/// A numeric getter (`getLength`, ...): the classes that override it, and
/// `ClassCastException("unknown")` for the rest.
macro_rules! numeric_getter {
    ($name:ident, $ty:ty, $own:ident) => {
        pub fn $name(&self) -> Result<$ty, ValueError> {
            match self {
                CssValue::$own(v) => Ok(v.clone()),
                CssValue::Number(v) => v.$name().map_err(Into::into),
                CssValue::Attr(v) => v.$name(),
                CssValue::Calc(v) => v.$name(),
                CssValue::Env(v) => v.$name(),
                CssValue::MathFunction(v) => v.$name(),
                CssValue::Variable(v) => v.$name(),
                _ => Err(ValueError::class_cast()),
            }
        }
    };
}
pub(crate) use numeric_getter;

/// Implements `get_type` / `get_raw_type` for a class whose type is fixed.
macro_rules! fixed_type {
    ($ty:ty, $id:expr) => {
        impl $ty {
            pub const TYPE: i32 = $id;
            pub fn get_type(&self) -> i32 {
                $id
            }
            pub fn get_raw_type(&self) -> i32 {
                $id
            }
        }
    };
}
pub(crate) use fixed_type;

/// Implements the `CssCheckableValue` bookkeeping (`contains_variable`) for a
/// struct with a `contains_variable: bool` field.
macro_rules! variable_flag {
    () => {
        fn has_css_variable(&self) -> bool {
            self.contains_variable
        }
        fn mark_css_variable(&mut self) {
            self.contains_variable = true;
        }
    };
}
pub(crate) use variable_flag;
