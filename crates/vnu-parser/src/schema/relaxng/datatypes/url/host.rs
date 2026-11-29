//! galimatias' `Host.parseHost` with `Domain`, `IPv4Address` and `IPv6Address`:
//! validity and the exception messages only.
//!
//! IDNA: galimatias uses ICU's UTS #46 `nameToASCII` (non-STD3, no hyphen errors
//! reported). Here the `idna` crate does the mapping; ICU's empty-label and length
//! errors are checked separately, and every other IDNA failure is reported as ICU's
//! `DISALLOWED` (or `PUNYCODE` for "xn--" labels).

use super::galimatias::{ParseError, err};

/// `Host.parseHost`.
pub(super) fn parse_host(input: &str) -> Result<(), ParseError> {
    if input.is_empty() {
        return err("empty host");
    }
    if let Some(inner) = input.strip_prefix('[') {
        let Some(inner) = inner.strip_suffix(']') else {
            return err("Unmatched '['");
        };
        return parse_ipv6(inner);
    }
    let domain = parse_domain(input)?;
    if ipv4_ends_in_a_number(&domain) {
        return parse_ipv4(&domain);
    }
    Ok(())
}

/// `URLUtils.percentDecode`: invalid escapes stay, the bytes are read as UTF-8.
fn percent_decode(input: &str) -> String {
    let bytes = input.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'%'
            && i + 2 < bytes.len()
            && bytes[i + 1].is_ascii_hexdigit()
            && bytes[i + 2].is_ascii_hexdigit()
        {
            let hex = std::str::from_utf8(&bytes[i + 1..i + 3]).unwrap_or("00");
            out.push(u8::from_str_radix(hex, 16).unwrap_or(0));
            i += 3;
        } else {
            out.push(bytes[i]);
            i += 1;
        }
    }
    String::from_utf8_lossy(&out).into_owned()
}

/// `Domain.parseDomain`, returning the ASCII domain.
fn parse_domain(input: &str) -> Result<String, ParseError> {
    let domain = percent_decode(input);
    let ascii = domain_to_ascii(&domain)?;
    for c in ascii.chars() {
        if matches!(
            c,
            '\0' | '\t'
                | '\n'
                | '\r'
                | ' '
                | '#'
                | '%'
                | '/'
                | ':'
                | '<'
                | '>'
                | '?'
                | '@'
                | '['
                | '\\'
                | ']'
                | '^'
                | '|'
        ) {
            let detail = match c {
                ' ' => "space is not allowed".to_string(),
                '\t' => "tab is not allowed".to_string(),
                '\n' => "line break is not allowed".to_string(),
                '\r' => "carriage return is not allowed".to_string(),
                _ => format!("“{c}” is not allowed"),
            };
            return err(format!("Illegal character in domain: {detail}"));
        }
    }
    Ok(ascii)
}

/// `URLUtils.domainToASCII` (see the module documentation).
fn domain_to_ascii(domain: &str) -> Result<String, ParseError> {
    let ascii = idna::domain_to_ascii(domain);
    // ICU's error set is ordered: EMPTY_LABEL, LABEL_TOO_LONG,
    // DOMAIN_NAME_TOO_LONG, then the hyphen errors, which galimatias answers by
    // returning without an error, then the rest.
    let shown = ascii.as_deref().unwrap_or(domain);
    let labels: Vec<&str> = shown.split('.').collect();
    let last = labels.len() - 1;
    if labels
        .iter()
        .enumerate()
        .any(|(i, l)| l.is_empty() && i != last)
        || shown.is_empty()
    {
        return err("A non-final domain name label (or the whole domain name) is empty.");
    }
    if labels.iter().any(|l| l.len() > 63) {
        return err("A domain name label is longer than 63 bytes.");
    }
    let stored = shown.strip_suffix('.').unwrap_or(shown);
    if stored.len() > 253 {
        return err("A domain name is longer than 255 bytes in its storage form.");
    }
    let hyphen = labels.iter().any(|l| {
        l.starts_with('-')
            || l.ends_with('-')
            || (l.len() >= 4 && &l.as_bytes()[2..4] == b"--" && !l.starts_with("xn"))
    });
    if hyphen {
        return Ok(ascii.unwrap_or_else(|_| domain.to_string()));
    }
    match ascii {
        Ok(a) => Ok(a),
        Err(_)
            if labels
                .iter()
                .any(|l| l.to_ascii_lowercase().starts_with("xn--")) =>
        {
            err("A label starts with \"xn--\" but does not contain valid Punycode.")
        }
        Err(_) => err("A label or domain name contains disallowed characters."),
    }
}

/// `IPv4Address.parseIPv4Number`; `None` is `IPV4_NUMBER_FAILURE`.
fn parse_ipv4_number(input: &str, validation_error: &mut bool) -> Option<u64> {
    if input.is_empty() {
        return None;
    }
    let (number, radix) =
        if input.len() >= 2 && (input.starts_with("0x") || input.starts_with("0X")) {
            *validation_error = true;
            (&input[2..], 16)
        } else if input.len() >= 2 && input.starts_with('0') {
            *validation_error = true;
            (&input[1..], 8)
        } else {
            (input, 10)
        };
    let mut value: u64 = 0;
    for c in number.chars() {
        value = value * radix + u64::from(c.to_digit(radix as u32)?);
        if value > 0xFFFF_FFFF {
            return None;
        }
    }
    Some(value)
}

fn ipv4_ends_in_a_number(input: &str) -> bool {
    let mut parts: Vec<&str> = input.split('.').collect();
    if parts.last() == Some(&"") {
        if parts.len() == 1 {
            return false;
        }
        parts.pop();
    }
    let last = parts[parts.len() - 1];
    if !last.is_empty() && last.bytes().all(|b| b.is_ascii_digit()) {
        return true;
    }
    parse_ipv4_number(last, &mut false).is_some()
}

fn parse_ipv4(input: &str) -> Result<(), ParseError> {
    if input.is_empty() {
        return err("empty input");
    }
    let parts: Vec<&str> = input.split('.').collect();
    if parts.last() == Some(&"") {
        return err("IPv4 address has a trailing dot");
    }
    if parts.len() > 4 {
        return err("IPv4 address has too many parts");
    }
    let mut validation_error = false;
    let mut numbers = Vec::with_capacity(parts.len());
    for part in &parts {
        match parse_ipv4_number(part, &mut validation_error) {
            Some(n) => numbers.push(n),
            None => return err("Invalid number in IPv4 address"),
        }
    }
    if validation_error {
        return err("IPv4 address contains a non-decimal or leading-zero part");
    }
    let Some((last, init)) = numbers.split_last() else {
        return err("empty input");
    };
    if init.iter().any(|&n| n > 255) || *last >= 1u64 << (8 * (5 - numbers.len())) {
        return err("IPv4 address part out of range");
    }
    Ok(())
}

/// `IPv6Address.parseIPv6Address`.
fn parse_ipv6(s: &str) -> Result<(), ParseError> {
    let input: Vec<char> = s.chars().collect();
    if input.is_empty() {
        return err("empty string");
    }
    let at = |i: usize| input.get(i).copied().unwrap_or('\0');
    let mut piece = 0usize;
    let mut compress: Option<usize> = None;
    let mut idx = 0usize;
    let mut eof = false;
    if at(0) == ':' {
        if at(1) != ':' {
            return err("IPv6 address starting with ':' is not followed by a second ':'.");
        }
        idx = 2;
        piece = 1;
        compress = Some(1);
    }
    let mut jump_to_ipv4 = false;
    let mut c;
    while !eof {
        eof = idx >= input.len();
        c = at(idx);
        if piece == 8 {
            return err("Address too long");
        }
        if c == ':' {
            if compress.is_some() {
                return err("Zero-compression can be used only once.");
            }
            idx += 1;
            eof = idx >= input.len();
            piece += 1;
            compress = Some(piece);
            continue;
        }
        let mut length = 0;
        while length < 4 && c.is_ascii_hexdigit() {
            idx += 1;
            eof = idx >= input.len();
            c = at(idx);
            length += 1;
        }
        if c == '.' {
            if length == 0 {
                return err("':' cannot be followed by '.'");
            }
            idx -= length;
            eof = idx >= input.len();
            jump_to_ipv4 = true;
            break;
        } else if c == ':' {
            idx += 1;
            eof = idx >= input.len();
            if eof {
                return err("Cannot end with ':'");
            }
        } else if !eof {
            return err("Illegal character");
        }
        piece += 1;
    }
    let jump_to_finale = !jump_to_ipv4 && eof;
    if !jump_to_finale {
        if piece > 6 {
            return err("Not enough room for a IPv4-mapped address");
        }
        let mut dots_seen = 0;
        c = at(idx);
        while !eof {
            if !c.is_ascii_digit() {
                return err("Non-digit character in IPv4-mapped address");
            }
            let mut value: Option<u32> = None;
            while c.is_ascii_digit() {
                let number = c as u32 - '0' as u32;
                value = match value {
                    None => Some(number),
                    Some(0) => return err("IPv4 mapped address contains a leading zero"),
                    Some(v) => Some(v * 10 + number),
                };
                idx += 1;
                c = at(idx);
                if value > Some(255) {
                    return err("Invalid value for IPv4-mapped address");
                }
            }
            if dots_seen < 3 && c != '.' {
                return err("Illegal character in IPv4-mapped address");
            }
            if dots_seen == 1 || dots_seen == 3 {
                piece += 1;
            }
            idx += 1;
            eof = idx >= input.len();
            c = at(idx);
            if dots_seen == 3 && !eof {
                return err("Too long IPv4-mapped address");
            }
            dots_seen += 1;
        }
    }
    if compress.is_none() && piece != 8 {
        return err("Address too short");
    }
    Ok(())
}
