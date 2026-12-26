//! Text passes before a glob is parsed: guarded stars get a mark and `{a,b}` groups become
//! alternatives. The marks are control characters, which a glob may not contain.

/// The border of a group, so `{*,a}*` gives two stars and not a `**`.
pub const MARK: char = '\0';
/// A `*` that never matches a `.` or `..` segment.
pub const LED: char = '\u{1}';

const MAX_EXPANSIONS: usize = 64;

/// The characters outside `[...]` classes with their positions. A `[` that nothing closes is
/// passed over alone.
fn outside_classes(text: &str) -> impl Iterator<Item = (usize, char)> + '_ {
    let mut next = 0;
    std::iter::from_fn(move || loop {
        let at = next;
        let c = text[at..].chars().next()?;
        next += c.len_utf8();
        if c != '[' {
            return Some((at, c));
        }
        next += text[next..].find(']').map_or(0, |end| end + 1);
    })
}

/// Replaces each guarded `*` with [`LED`]: one that starts a segment, or follows the `.` that
/// starts it. A star right after `{`, `,` or `}` is a plain one.
pub fn mark_led_stars(body: &str) -> Result<String, String> {
    let mut out = body.to_string();
    let mut depth = 0_usize;
    for (at, c) in outside_classes(body) {
        match c {
            '{' => depth += 1,
            '}' => depth = depth.saturating_sub(1),
            '*' => {
                let before = &body[..at];
                if depth > 0 && before.ends_with('.') {
                    return Err(".* inside {…} is not supported".into());
                }
                let before = before.strip_suffix('.').unwrap_or(before);
                let leads = before.is_empty() || before.ends_with('/');
                if leads && !body[at + 1..].starts_with('*') {
                    out.replace_range(at..=at, LED.encode_utf8(&mut [0; 1]));
                }
            }
            _ => {}
        }
    }
    Ok(out)
}

/// Expands `{a,b}` groups, also nested ones, into at most 64 alternatives.
pub fn expand_braces(text: &str) -> Result<Vec<String>, String> {
    let mut signs = outside_classes(text);
    let open = match signs.find(|(_, c)| matches!(c, '{' | '}')) {
        Some((at, '{')) => at,
        Some(_) => return Err("unbalanced }".into()),
        None => return Ok(vec![text.to_string()]),
    };
    let mut options = Vec::new();
    let (mut depth, mut start) = (0, open + 1);
    let close = loop {
        match signs.next() {
            Some((_, '{')) => depth += 1,
            Some((at, '}')) if depth == 0 => break at,
            Some((_, '}')) => depth -= 1,
            Some((at, ',')) if depth == 0 => {
                options.push(&text[start..at]);
                start = at + 1;
            }
            Some(_) => {}
            None => return Err("unclosed {".into()),
        }
    };
    if options.is_empty() {
        return Err("brace groups need a comma, e.g. {a,b} (ranges are not supported)".into());
    }
    options.push(&text[start..close]);
    let tails = expand_braces(&text[close + 1..])?;
    let mut out = Vec::new();
    for option in options {
        for middle in expand_braces(option)? {
            for tail in &tails {
                out.push(format!("{}{MARK}{middle}{MARK}{tail}", &text[..open]));
                if out.len() > MAX_EXPANSIONS {
                    return Err(format!("more than {MAX_EXPANSIONS} brace expansions"));
                }
            }
        }
    }
    Ok(out)
}
