//! Parser for the globs that can be matched in linear time: plain text, `*`, `?`, `**` as a whole
//! segment, `[...]` classes, `{a,b}` groups, a leading `!` and a leading `./`. Anything else is
//! refused with a reason, and a refused glob never matches.
use super::expand::{LED, MARK, expand_braces, mark_led_stars};
use crate::js::text;

pub const MAX_GLOB_LENGTH: usize = 256;

#[derive(Debug)]
pub struct ParsedGlob {
    /// A leading `!`: every path matches but the ones the rest names.
    pub negated: bool,
    /// The glob matches when one of them does.
    pub alternatives: Vec<Vec<GlobSegment>>,
}

#[derive(Debug)]
pub enum GlobSegment {
    /// `**`. A last one after `…*` needs a segment of its own (`min1`).
    Globstar { min1: bool },
    Part(GlobPart),
}

#[derive(Debug)]
pub struct GlobPart {
    pub tokens: Vec<GlobToken>,
    /// The text, when there is no wildcard.
    pub literal: Option<Vec<u16>>,
    /// Starts with a guarded `*`: never `.`, `..` or an empty last segment.
    pub guarded: bool,
    /// Only plain stars or nothing at all, as in `{,a}`.
    pub matches_empty: bool,
}

/// Works on UTF-16 units, so `?` takes half of an emoji, as in a glob library for JavaScript.
#[derive(Debug)]
pub enum GlobToken {
    Unit(u16),
    Star,
    One,
    Class(GlobClass),
}

impl GlobToken {
    pub fn unit(&self) -> Option<u16> {
        if let Self::Unit(unit) = self { Some(*unit) } else { None }
    }
}

#[derive(Debug)]
pub struct GlobClass {
    negated: bool,
    ranges: Vec<(u16, u16)>,
    /// The class as written, which matches itself when it has no special characters.
    pub literal: Option<Vec<u16>>,
}

impl GlobClass {
    pub fn holds(&self, unit: u16) -> bool {
        self.ranges.iter().any(|&(low, high)| (low..=high).contains(&unit)) != self.negated
    }
}

/// The parsed glob, or why it is refused.
pub fn parse_glob(pattern: &str) -> Result<ParsedGlob, String> {
    if text::len(pattern) > MAX_GLOB_LENGTH {
        return Err(format!("longer than {MAX_GLOB_LENGTH} characters"));
    }
    if pattern.contains('\\') {
        return Err("backslash escapes are not supported (use / as separator)".into());
    }
    if pattern.contains(|c| c == '"' || c < ' ') {
        return Err("quotes and control characters are not supported".into());
    }
    if has_group(pattern) {
        return Err("extglobs and (…)/| groups are not supported (use {a,b})".into());
    }
    if ["[+", "]+", "{+", "}+"].iter().any(|repeat| pattern.contains(repeat)) {
        return Err("+ after a class or brace is a regex quantifier".into());
    }
    let (negated, body) = pattern.strip_prefix('!').map_or((false, pattern), |rest| (true, rest));
    let body = body.strip_prefix("./").unwrap_or(body);
    if body.starts_with('!') || body.starts_with("./") {
        return Err("use a single leading ! and ./".into());
    }
    // These two whole globs need a character after the dot.
    let body = match body {
        "" => return Err("empty pattern".into()),
        "*.*" if !negated => "*.?*",
        "**/*.*" if !negated => "**/*.?*",
        _ => body,
    };
    let texts = expand_braces(&mark_led_stars(body)?)?;
    let alternatives = texts.iter().map(|text| parse_alternative(text)).collect::<Result<_, _>>()?;
    Ok(ParsedGlob { negated, alternatives })
}

/// Whether `(`, `)` or `|` stands outside the `[...]` classes.
fn has_group(pattern: &str) -> bool {
    let mut rest = pattern;
    while let Some(at) = rest.find(['(', ')', '|', '[']) {
        if !rest[at..].starts_with('[') {
            return true;
        }
        rest = &rest[at + 1..];
        // A `/` ends the class before a `]` can.
        if let Some(end) = rest.find([']', '/']).filter(|end| rest[*end..].starts_with(']')) {
            rest = &rest[end + 1..];
        }
    }
    false
}

fn parse_alternative(text: &str) -> Result<Vec<GlobSegment>, String> {
    let raw: Vec<&str> = text.split('/').collect();
    let mut out = Vec::new();
    for (i, segment) in raw.iter().enumerate() {
        if !segment.contains("**") {
            out.push(GlobSegment::Part(parse_part(segment, text)?));
        } else if *segment != "**" {
            return Err("** must be a whole segment, outside {…} (use * in a segment)".into());
        } else if !matches!(out.last(), Some(GlobSegment::Globstar { .. })) {
            let after_star = raw[..i].last().is_some_and(|before| before.ends_with(['*', LED]));
            out.push(GlobSegment::Globstar { min1: after_star && raw[i..].iter().all(|s| *s == "**") });
        }
    }
    Ok(out)
}

fn parse_part(segment: &str, alternative: &str) -> Result<GlobPart, String> {
    let tokens = tokenize(segment, alternative)?;
    let literal = tokens.iter().map(GlobToken::unit).collect();
    let guarded = segment.contains(LED);
    let only_stars = tokens.iter().all(|token| matches!(token, GlobToken::Star));
    Ok(GlobPart { literal, guarded, matches_empty: only_stars && !guarded && !segment.is_empty(), tokens })
}

fn tokenize(segment: &str, alternative: &str) -> Result<Vec<GlobToken>, String> {
    let mut tokens = Vec::new();
    let mut rest = segment;
    while let Some(c) = rest.chars().next() {
        rest = &rest[c.len_utf8()..];
        match c {
            MARK => {}
            '*' | LED => tokens.push(GlobToken::Star),
            '?' => tokens.push(GlobToken::One),
            '[' => match rest.split_once(']') {
                Some((body, after)) => {
                    tokens.push(GlobToken::Class(parse_class(body)?));
                    rest = after;
                }
                None if alternative.contains(']') => return Err("a [...] class cannot span /".into()),
                None => tokens.push(GlobToken::Unit(u16::from(b'['))),
            },
            _ => tokens.extend(c.encode_utf16(&mut [0; 2]).iter().map(|unit| GlobToken::Unit(*unit))),
        }
    }
    Ok(tokens)
}

const DASH: u16 = b'-' as u16;

fn parse_class(body: &str) -> Result<GlobClass, String> {
    let problem = match body {
        "" => Some("empty [] class"),
        "^" => Some("empty [^] class"),
        _ if body.starts_with('!') => Some("[!...] is not a negation here; use [^...]"),
        _ if body.contains('[') => Some("POSIX [:classes:] and nested [ are not supported"),
        _ => None,
    };
    if let Some(problem) = problem {
        return Err(problem.into());
    }
    let units: Vec<u16> = body.strip_prefix('^').unwrap_or(body).encode_utf16().collect();
    let mut rest = units.as_slice();
    let mut ranges = Vec::new();
    while let [low, after @ ..] = rest {
        let (high, after) = if let [DASH, high, after @ ..] = after { (high, after) } else { (low, after) };
        if high < low {
            return Err(format!("class range out of order: {}", String::from_utf16_lossy(&rest[..3])));
        }
        ranges.push((*low, *high));
        rest = after;
    }
    let plain = !body.contains(['-', '*', '+', '?', '.', '^', '$', '{', '}', '(', '|', ')']);
    let literal = plain.then(|| format!("[{body}]").encode_utf16().collect());
    Ok(GlobClass { negated: body.starts_with('^'), ranges, literal })
}
