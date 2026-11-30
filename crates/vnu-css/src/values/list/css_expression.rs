//! `org.w3c.css.values.CssExpression`: the values of a declaration, each
//! followed by the operator that separates it from the next, with a cursor.

use std::fmt;

use crate::values::operator::SPACE;
use crate::values::{CssValue, types};

#[derive(Clone, Debug)]
struct ValueOperator {
    value: CssValue,
    operator: char,
}

#[derive(Clone, Debug, Default)]
pub struct CssExpression {
    items: Vec<ValueOperator>,
    /// Java keeps a separate count, which `remove()` decrements even when
    /// nothing is removed; it can be lower than `items.len()`.
    count: usize,
    index: usize,
    mark: Option<usize>,
    vendor_extension: bool,
    css_hack: bool,
    css_variable: bool,
}

impl CssExpression {
    pub fn new() -> CssExpression {
        CssExpression::default()
    }

    pub fn has_vendor_extensions(&self) -> bool {
        self.vendor_extension
    }

    pub fn mark_vendor_extension(&mut self) {
        self.vendor_extension = true;
    }

    pub fn has_css_hack(&self) -> bool {
        self.css_hack
    }

    pub fn mark_css_hack(&mut self) {
        self.css_hack = true;
    }

    pub fn has_css_variable(&self) -> bool {
        self.css_variable
    }

    pub fn mark_css_variable(&mut self) {
        self.css_variable = true;
    }

    /// `mark()`: remembers the cursor for `reset()`.
    pub fn mark(&mut self) {
        self.mark = Some(self.index);
    }

    /// `reset()`: back to the mark, or to the start.
    pub fn reset(&mut self) {
        self.index = self.mark.unwrap_or(0);
    }

    /// `addValue(value)`.
    pub fn add_value(&mut self, value: impl Into<CssValue>) {
        let value = value.into();
        if value.get_raw_type() == types::CSS_VARIABLE {
            self.mark_css_variable();
        }
        self.items.push(ValueOperator {
            value,
            operator: SPACE,
        });
        self.count += 1;
    }

    /// `setOperator(op)`: the operator after the last value added. Java
    /// throws on an empty expression; this does nothing.
    pub fn set_operator(&mut self, operator: char) {
        if let Some(item) = self
            .count
            .checked_sub(1)
            .and_then(|i| self.items.get_mut(i))
        {
            item.operator = operator;
        }
    }

    /// `setCurrentOperator(op)`: the operator after the current value.
    pub fn set_current_operator(&mut self, operator: char) {
        if let Some(item) = self.items.get_mut(self.index) {
            item.operator = operator;
        }
    }

    /// `getValue()`: the current value, `None` at the end.
    pub fn get_value(&self) -> Option<&CssValue> {
        if self.index == self.count {
            return None;
        }
        self.items.get(self.index).map(|vo| &vo.value)
    }

    /// `getValue()` for callers that change the value in place.
    pub fn get_value_mut(&mut self) -> Option<&mut CssValue> {
        if self.index == self.count {
            return None;
        }
        self.items.get_mut(self.index).map(|vo| &mut vo.value)
    }

    /// `getNextValue()`.
    pub fn get_next_value(&self) -> Option<&CssValue> {
        if self.index + 1 >= self.count {
            return None;
        }
        self.items.get(self.index + 1).map(|vo| &vo.value)
    }

    /// `getLastValue()`.
    pub fn get_last_value(&self) -> Option<&CssValue> {
        let last = self.count.checked_sub(1)?;
        self.items.get(last).map(|vo| &vo.value)
    }

    /// `getOperator()`: the operator after the current value, `SPACE` at
    /// the end.
    pub fn get_operator(&self) -> char {
        if self.index == self.count {
            return SPACE;
        }
        self.items.get(self.index).map_or(SPACE, |vo| vo.operator)
    }

    pub fn get_count(&self) -> usize {
        self.count
    }

    /// `getRemainingCount()`.
    pub fn get_remaining_count(&self) -> usize {
        self.count.saturating_sub(self.index)
    }

    /// `insert(value)`: before the current value.
    pub fn insert(&mut self, value: impl Into<CssValue>) {
        let at = self.index.min(self.items.len());
        self.items.insert(
            at,
            ValueOperator {
                value: value.into(),
                operator: SPACE,
            },
        );
        self.count += 1;
    }

    /// `remove()`: removes the current value. At the end Java removes
    /// nothing but still decrements the count; so does this.
    pub fn remove(&mut self) {
        if self.index != self.count && self.index < self.items.len() {
            self.items.remove(self.index);
        }
        self.count = self.count.saturating_sub(1);
    }

    pub fn end(&self) -> bool {
        self.index == self.count
    }

    /// `starts()`: cursor to the first value.
    pub fn starts(&mut self) {
        self.index = 0;
    }

    /// `ends()`: cursor past the last value.
    pub fn ends(&mut self) {
        self.index = self.count;
    }

    pub fn next(&mut self) {
        if self.index < self.count {
            self.index += 1;
        }
    }

    /// `precedent()`: cursor one value back.
    pub fn precedent(&mut self) {
        if self.index > 0 {
            self.index -= 1;
        }
    }

    /// `toStringFromStart()`: every value, whatever the cursor.
    pub fn to_string_from_start(&self) -> String {
        let mut sb = String::new();
        for vo in &self.items {
            sb.push_str(&vo.value.to_string());
            sb.push(vo.operator);
        }
        sb.pop();
        sb
    }
}

/// `toString()`: the values from the cursor on.
impl fmt::Display for CssExpression {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let mut sb = String::new();
        let end = self.count.min(self.items.len());
        for vo in self.items.get(self.index..end).unwrap_or_default() {
            sb.push_str(&vo.value.to_string());
            sb.push(vo.operator);
        }
        // Java checks the UTF-16 length of the builder.
        if sb.encode_utf16().count() > 1 {
            sb.pop();
            f.write_str(&sb)
        } else {
            f.write_str("**invalid state**")
        }
    }
}

/// Java does not override `equals`: two expressions are equal only when
/// they are the same object.
impl PartialEq for CssExpression {
    fn eq(&self, other: &Self) -> bool {
        std::ptr::eq(self, other)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::values::{CssIdent, operator};

    #[test]
    fn cursor_and_strings() {
        let mut e = CssExpression::new();
        e.add_value(CssIdent::get_ident("a"));
        e.set_operator(operator::COMMA);
        e.add_value(CssIdent::get_ident("b"));
        assert_eq!(e.get_count(), 2);
        assert_eq!(e.to_string(), "a,b");
        assert_eq!(e.get_operator(), ',');
        e.next();
        assert_eq!(e.to_string(), "b");
        assert_eq!(e.get_remaining_count(), 1);
        e.next();
        assert!(e.end());
        assert!(e.get_value().is_none());
        assert_eq!(e.to_string(), "**invalid state**");
        assert_eq!(e.to_string_from_start(), "a,b");
        e.remove();
        assert_eq!(e.get_count(), 1);
        e.starts();
        assert_eq!(e.get_value().unwrap().to_string(), "a");
    }
}
