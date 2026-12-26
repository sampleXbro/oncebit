//! JavaScript number formatting, rounding and logarithm.

/// `String(x)`: the shortest digits that read back as the same number.
pub fn num(x: f64) -> String {
    if x.is_nan() {
        return "NaN".into();
    }
    if x.is_infinite() {
        return if x > 0.0 { "Infinity".into() } else { "-Infinity".into() };
    }
    if x == 0.0 {
        return "0".into();
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let sci = format!("{:e}", x.abs());
    let (mantissa, exponent) = sci.split_once('e').unwrap_or((&sci, "0"));
    let digits: String = mantissa.chars().filter(|c| *c != '.').collect();
    let point = exponent.parse::<i32>().unwrap_or(0) + 1;
    let count = digits.len() as i32;
    let body = if point > 21 || point <= -6 {
        let power = point - 1;
        let mark = if power < 0 { '-' } else { '+' };
        let (head, tail) = digits.split_at(1);
        let dot = if tail.is_empty() { "" } else { "." };
        format!("{head}{dot}{tail}e{mark}{}", power.abs())
    } else if point <= 0 {
        format!("0.{}{digits}", "0".repeat(-point as usize))
    } else if point >= count {
        format!("{digits}{}", "0".repeat((point - count) as usize))
    } else {
        let (head, tail) = digits.split_at(point as usize);
        format!("{head}.{tail}")
    };
    format!("{sign}{body}")
}

/// `whole.toString(36)`
pub fn base36(mut whole: u64) -> String {
    let mut digits = Vec::new();
    loop {
        digits.extend(char::from_digit((whole % 36) as u32, 36));
        whole /= 36;
        if whole == 0 {
            return digits.iter().rev().collect();
        }
    }
}

/// `x.toFixed(places)` for ordinary magnitudes. An exact tie rounds away from zero;
/// Rust's own formatting rounds it to an even digit.
pub fn to_fixed(x: f64, places: usize) -> String {
    let rounded = format!("{x:.places$}");
    let exact = format!("{:.1100}", x.abs());
    let cut = exact.find('.').unwrap_or(exact.len()) + 1 + places;
    let (kept, rest) = exact.split_at(cut.min(exact.len()));
    let tie = rest.starts_with('5') && rest[1..].bytes().all(|b| b == b'0');
    let text = if tie { bump(kept.trim_end_matches('.')) } else { rounded.trim_start_matches('-').to_string() };
    // A number that is rounded to zero keeps its sign, too.
    if x < 0.0 { format!("-{text}") } else { text }
}

/// Add one to the last digit of a decimal string.
fn bump(text: &str) -> String {
    let mut digits: Vec<u8> = text.bytes().collect();
    for d in digits.iter_mut().rev().filter(|d| **d != b'.') {
        if *d == b'9' {
            *d = b'0';
        } else {
            *d += 1;
            return String::from_utf8_lossy(&digits).into_owned();
        }
    }
    format!("1{}", String::from_utf8_lossy(&digits))
}

/// `Math.round(x)`: halves go up.
pub fn round(x: f64) -> f64 {
    let floor = x.floor();
    if x - floor >= 0.5 { floor + 1.0 } else { floor }
}

/// `Math.log(x)`. Node.js brings its own algorithm (fdlibm), so `f64::ln` often ends in another
/// digit. Each `mul_add` stands where the ARM build of Node.js fuses a product and a sum;
/// `k * LN2_HIGH` is exact and needs none.
pub fn log(x: f64) -> f64 {
    const LN2_HIGH: f64 = 6.93147180369123816490e-01;
    const LN2_LOW: f64 = 1.90821492927058770002e-10;
    if x <= 0.0 || !x.is_finite() {
        return x.ln();
    }
    // x = (1 + f) · 2^k, with 1 + f between √½ and √2.
    let (x, bias) = if x.is_normal() { (x, 1023) } else { (x * 2f64.powi(54), 1077) };
    let fraction = x.to_bits() & 0xf_ffff_ffff_ffff;
    let high = (fraction >> 32) as u32;
    let up = (high + 0x95f64) >> 20;
    let f = f64::from_bits(u64::from(0x3ff - up) << 52 | fraction) - 1.0;
    let k = f64::from((x.to_bits() >> 52) as i32 - bias + up as i32);
    if (high + 2) & 0xf_ffff < 3 {
        let r = f * f * (-1.0f64 / 3.0).mul_add(f, 0.5);
        return k * LN2_HIGH + (f - (-k).mul_add(LN2_LOW, r));
    }
    let s = f / (2.0 + f);
    let z = s * s;
    let w = z * z;
    let even = w * w.mul_add(w.mul_add(1.531383769920937332e-01, 2.222219843214978396e-01), 3.999999999940941908e-01);
    let odd = w.mul_add(w.mul_add(1.479819860511658591e-01, 1.818357216161805012e-01), 2.857142874366239149e-01);
    let r = z * w.mul_add(odd, 6.666666666666735130e-01) + even;
    let half = 0.5 * f * f;
    let low = k * LN2_LOW;
    match ((0x6147a..=0x6b851).contains(&high), k == 0.0) {
        (true, true) => f - (-s).mul_add(half + r, half),
        (true, false) => k * LN2_HIGH + (f - (half - s.mul_add(half + r, low))),
        (false, true) => (-s).mul_add(f - r, f),
        (false, false) => k * LN2_HIGH + (f - s.mul_add(f - r, -low)),
    }
}
