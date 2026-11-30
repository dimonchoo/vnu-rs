//! `BigDecimal` and `double` string conversions (`toString`,
//! `toPlainString`, `Double.toString`).

use super::BigDecimal;
use super::mag::mag_to_string;

impl BigDecimal {
    pub fn double_value(&self) -> f64 {
        self.to_sci_parse_string().parse::<f64>().unwrap_or(0.0)
    }

    pub fn float_value(&self) -> f32 {
        self.to_sci_parse_string().parse::<f32>().unwrap_or(0.0)
    }

    fn to_sci_parse_string(&self) -> String {
        format!(
            "{}{}e{}",
            if self.neg { "-" } else { "" },
            mag_to_string(&self.mag),
            -(self.scale as i64)
        )
    }

    /// `toPlainString()`.
    pub fn to_plain_string(&self) -> String {
        let sign = if self.neg { "-" } else { "" };
        let digits = mag_to_string(&self.mag);
        if self.scale == 0 {
            return format!("{sign}{digits}");
        }
        if self.scale < 0 {
            if self.mag.is_empty() {
                return "0".to_string();
            }
            return format!("{sign}{digits}{}", "0".repeat((-self.scale) as usize));
        }
        let s = self.scale as usize;
        if digits.len() > s {
            let (i, f) = digits.split_at(digits.len() - s);
            format!("{sign}{i}.{f}")
        } else {
            format!("{sign}0.{}{digits}", "0".repeat(s - digits.len()))
        }
    }

    /// `toString()` (scientific notation when needed).
    pub fn to_sci_string(&self) -> String {
        let sign = if self.neg { "-" } else { "" };
        let coeff = mag_to_string(&self.mag);
        if self.scale == 0 {
            return format!("{sign}{coeff}");
        }
        let adjusted = -(self.scale as i64) + (coeff.len() as i64 - 1);
        if self.scale >= 0 && adjusted >= -6 {
            return self.to_plain_string();
        }
        let mut out = String::from(sign);
        out.push_str(&coeff[..1]);
        if coeff.len() > 1 {
            out.push('.');
            out.push_str(&coeff[1..]);
        }
        if adjusted != 0 {
            out.push('E');
            if adjusted > 0 {
                out.push('+');
            }
            out.push_str(&adjusted.to_string());
        }
        out
    }
}

/// `Double.toString(double)` (shortest repr, Java layout).
pub fn java_double_to_string(d: f64) -> String {
    if d.is_nan() {
        return "NaN".to_string();
    }
    if d.is_infinite() {
        return if d > 0.0 { "Infinity" } else { "-Infinity" }.to_string();
    }
    if d == 0.0 {
        return if d.is_sign_negative() { "-0.0" } else { "0.0" }.to_string();
    }
    let sign = if d < 0.0 { "-" } else { "" };
    let a = d.abs();
    let e_fmt = format!("{a:e}");
    let (mant, exp) = e_fmt.split_once('e').unwrap_or((&e_fmt, "0"));
    let exp: i32 = exp.parse().unwrap_or(0);
    let digits: String = mant.chars().filter(|c| *c != '.').collect();
    if (1e-3..1e7).contains(&a) {
        if exp >= 0 {
            let int_len = exp as usize + 1;
            let (int_part, frac_part) = if digits.len() > int_len {
                (digits[..int_len].to_string(), digits[int_len..].to_string())
            } else {
                (
                    format!("{digits}{}", "0".repeat(int_len - digits.len())),
                    "0".to_string(),
                )
            };
            format!("{sign}{int_part}.{frac_part}")
        } else {
            format!("{sign}0.{}{digits}", "0".repeat((-exp - 1) as usize))
        }
    } else {
        let rest = if digits.len() > 1 { &digits[1..] } else { "0" };
        format!("{sign}{}.{rest}E{exp}", &digits[..1])
    }
}
