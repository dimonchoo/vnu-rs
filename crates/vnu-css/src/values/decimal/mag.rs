//! Little-endian decimal digit vectors: the magnitude arithmetic behind
//! `BigDecimal`.

use std::cmp::Ordering;

pub(super) fn trim(mag: &mut Vec<u8>) {
    while mag.last() == Some(&0) {
        mag.pop();
    }
}

pub(super) fn mag_cmp(a: &[u8], b: &[u8]) -> Ordering {
    if a.len() != b.len() {
        return a.len().cmp(&b.len());
    }
    for i in (0..a.len()).rev() {
        match a[i].cmp(&b[i]) {
            Ordering::Equal => continue,
            o => return o,
        }
    }
    Ordering::Equal
}

pub(super) fn mag_add(a: &[u8], b: &[u8]) -> Vec<u8> {
    let n = a.len().max(b.len());
    let mut out = Vec::with_capacity(n + 1);
    let mut carry = 0u8;
    for i in 0..n {
        let s = a.get(i).copied().unwrap_or(0) + b.get(i).copied().unwrap_or(0) + carry;
        out.push(s % 10);
        carry = s / 10;
    }
    if carry > 0 {
        out.push(carry);
    }
    trim(&mut out);
    out
}

/// `a - b`, requires `a >= b`.
pub(super) fn mag_sub(a: &[u8], b: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(a.len());
    let mut borrow = 0i8;
    for (i, &ai) in a.iter().enumerate() {
        let mut d = ai as i8 - borrow - b.get(i).copied().unwrap_or(0) as i8;
        if d < 0 {
            d += 10;
            borrow = 1;
        } else {
            borrow = 0;
        }
        out.push(d as u8);
    }
    trim(&mut out);
    out
}

pub(super) fn mag_mul(a: &[u8], b: &[u8]) -> Vec<u8> {
    if a.is_empty() || b.is_empty() {
        return Vec::new();
    }
    let mut acc = vec![0u32; a.len() + b.len()];
    for (i, &x) in a.iter().enumerate() {
        for (j, &y) in b.iter().enumerate() {
            acc[i + j] += x as u32 * y as u32;
        }
    }
    let mut out = Vec::with_capacity(acc.len() + 1);
    let mut carry = 0u32;
    for v in acc {
        let s = v + carry;
        out.push((s % 10) as u8);
        carry = s / 10;
    }
    while carry > 0 {
        out.push((carry % 10) as u8);
        carry /= 10;
    }
    trim(&mut out);
    out
}

pub(super) fn mag_shift(a: &[u8], k: usize) -> Vec<u8> {
    if a.is_empty() {
        return Vec::new();
    }
    let mut out = vec![0u8; k];
    out.extend_from_slice(a);
    out
}

/// Long division `a / b` returning `(quotient, remainder)`.
///
/// Panics on a zero divisor (Java throws `ArithmeticException`); callers
/// check for zero first.
pub(super) fn mag_divrem(a: &[u8], b: &[u8]) -> (Vec<u8>, Vec<u8>) {
    assert!(!b.is_empty(), "BigDecimal division by zero");
    let mut q = vec![0u8; a.len()];
    let mut r: Vec<u8> = Vec::new();
    for i in (0..a.len()).rev() {
        r.insert(0, a[i]);
        trim(&mut r);
        let mut count = 0u8;
        while mag_cmp(&r, b) != Ordering::Less {
            r = mag_sub(&r, b);
            count += 1;
        }
        q[i] = count;
    }
    trim(&mut q);
    (q, r)
}

pub(super) fn mag_from_u128(mut v: u128) -> Vec<u8> {
    let mut out = Vec::new();
    while v > 0 {
        out.push((v % 10) as u8);
        v /= 10;
    }
    out
}

pub(super) fn mag_to_string(mag: &[u8]) -> String {
    if mag.is_empty() {
        return "0".to_string();
    }
    mag.iter().rev().map(|d| (b'0' + d) as char).collect()
}
