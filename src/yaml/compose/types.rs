//! The types of scalars: null, true and false, numbers, and text for everything else.
use super::tags::STANDARD;
use crate::js::Json;

/// The value of a scalar with the full name of its tag. Text that does not fit the type stays text.
pub fn typed(text: String, tag: &str, is_plain: bool) -> Json {
    let value = match tag.strip_prefix(STANDARD) {
        None if tag.is_empty() && is_plain => {
            null(&text).or_else(|| boolean(&text)).or_else(|| integer(&text)).or_else(|| float(&text))
        }
        Some("null") => null(&text),
        Some("bool") => boolean(&text),
        Some("int") => integer(&text),
        Some("float") => float(&text),
        _ => None,
    };
    value.unwrap_or(Json::Str(text))
}

fn null(text: &str) -> Option<Json> {
    matches!(text, "" | "~" | "null" | "Null" | "NULL").then_some(Json::Null)
}

fn boolean(text: &str) -> Option<Json> {
    match text {
        "true" | "True" | "TRUE" => Some(Json::Bool(true)),
        "false" | "False" | "FALSE" => Some(Json::Bool(false)),
        _ => None,
    }
}

fn is_digits(text: &str) -> bool {
    text.bytes().all(|byte| byte.is_ascii_digit())
}

fn unsigned(text: &str) -> &str {
    text.strip_prefix(['-', '+']).unwrap_or(text)
}

fn integer(text: &str) -> Option<Json> {
    if let Some(digits) = text.strip_prefix("0o") {
        return from_bits(digits, 3);
    }
    if let Some(digits) = text.strip_prefix("0x") {
        return from_bits(digits, 4);
    }
    let digits = unsigned(text);
    if digits.is_empty() || !is_digits(digits) { None } else { text.parse().ok().map(Json::Num) }
}

/// Digits of 3 or 4 bits each. A long number is rounded to the nearest one that can be stored.
fn from_bits(digits: &str, bits: u32) -> Option<Json> {
    let mut mantissa = 0u64;
    let mut exponent = 0i32;
    for digit in digits.chars() {
        let digit = u64::from(digit.to_digit(1 << bits)?);
        if mantissa.leading_zeros() >= bits {
            mantissa = mantissa << bits | digit;
        } else {
            // Any further digit only tells whether the number is more than a tie.
            mantissa |= u64::from(digit != 0);
            exponent = exponent.saturating_add(bits as i32);
        }
    }
    (!digits.is_empty()).then(|| Json::Num(mantissa as f64 * 2f64.powi(exponent)))
}

fn float(text: &str) -> Option<Json> {
    let digits = unsigned(text);
    match digits {
        ".inf" | ".Inf" | ".INF" if text.starts_with('-') => return Some(Json::Num(f64::NEG_INFINITY)),
        ".inf" | ".Inf" | ".INF" => return Some(Json::Num(f64::INFINITY)),
        ".nan" | ".NaN" | ".NAN" if digits == text => return Some(Json::Num(f64::NAN)),
        _ => {}
    }
    let (mantissa, exponent) = digits.split_once(['e', 'E']).map_or((digits, None), |(m, e)| (m, Some(unsigned(e))));
    let (whole, fraction) = mantissa.split_once('.').unwrap_or((mantissa, ""));
    let is_number = is_digits(whole) && is_digits(fraction) && !(whole.is_empty() && fraction.is_empty());
    let is_float = exponent.map_or(mantissa.contains('.'), |digits| !digits.is_empty() && is_digits(digits));
    if is_number && is_float { text.parse().ok().map(Json::Num) } else { None }
}
