//! The form of ids and dates. A load checks thousands of them, so these are plain looks at the bytes and no patterns.

/// Many messages and findings name an id, so a very long one could fill the memory. Capture makes ids of about 60.
pub const MAX_ID_LENGTH: usize = 300;

/// `^[a-z0-9-]+$`
pub fn is_id(text: &str) -> bool {
    !text.is_empty() && text.bytes().all(|byte| matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-'))
}

/// `^\d{4}-\d{2}-\d{2}(T\d{2}:\d{2}:\d{2}(\.\d{1,3})?Z?)?$`: a date, or one with a time.
pub fn is_date(text: &str) -> bool {
    let Some((date, rest)) = text.as_bytes().split_at_checked(10) else { return false };
    if !fits(date, b"0000-00-00") || rest.is_empty() {
        return fits(date, b"0000-00-00");
    }
    let Some((time, rest)) = rest.split_at_checked(9) else { return false };
    let rest = rest.strip_suffix(b"Z").unwrap_or(rest);
    fits(time, b"T00:00:00") && [&b""[..], b".0", b".00", b".000"].iter().any(|form| fits(rest, form))
}

/// Whether a text has the letters of a form, where `0` stands for any digit.
fn fits(text: &[u8], form: &[u8]) -> bool {
    let same = |(byte, wanted): (&u8, &u8)| if *wanted == b'0' { byte.is_ascii_digit() } else { byte == wanted };
    text.len() == form.len() && text.iter().zip(form).all(same)
}
