//! Directives and the full names of tags.
use crate::js::text::trim;
use crate::yaml::fault::Fault;
use crate::yaml::token::Token;

/// What the names of the standard types start with.
pub const STANDARD: &str = "tag:yaml.org,2002:";

pub struct Tags<'t> {
    /// The handles with their prefixes; the last one counts.
    handles: Vec<(&'t str, &'t str)>,
}

impl<'t> Tags<'t> {
    pub fn new() -> Self {
        Self { handles: vec![("!!", STANDARD)] }
    }

    pub fn add(&mut self, directive: Token<'t>) -> Result<(), Fault> {
        let parts: Vec<&str> = trim(directive.source).split([' ', '\t']).filter(|part| !part.is_empty()).collect();
        match parts.as_slice() {
            ["%TAG", handle, prefix] => self.handles.push((handle, prefix)),
            ["%TAG", ..] => return Err(directive.fault("%TAG directive should contain exactly two parts")),
            ["%YAML", version] => check_version(version)
                .map_err(|message| Fault::span(directive.offset + "%YAML ".len(), directive.end(), message))?,
            ["%YAML", ..] => return Err(directive.fault("%YAML directive should contain exactly one part")),
            _ => {}
        }
        Ok(())
    }

    /// The full name of a tag. It is empty without a tag, and `!` for a value without a type.
    pub fn name(&self, tag: Option<Token>, unsupported: &[&str]) -> Result<String, Fault> {
        let Some(tag) = tag else { return Ok(String::new()) };
        let name = self.resolve(tag)?;
        if name.strip_prefix(STANDARD).is_some_and(|short| unsupported.contains(&short)) {
            return Err(tag.fault(format!("The tag {} is not supported", tag.source)));
        }
        Ok(name)
    }

    fn resolve(&self, tag: Token) -> Result<String, Fault> {
        let source = tag.source;
        if source == "!" {
            return Ok(source.into());
        }
        if let Some(verbatim) = source.strip_prefix("!<") {
            let mut name = verbatim.chars();
            let end = name.next_back();
            return match (name.as_str(), end) {
                ("!" | "!!", _) => {
                    Err(tag.fault(format!("Verbatim tags aren't resolved, so {source} is invalid.")))
                }
                (name, Some('>')) => Ok(name.into()),
                _ => Err(tag.fault("Verbatim tags must end with a >")),
            };
        }
        let (handle, suffix) = source.split_at(source.rfind('!').map_or(0, |i| i + 1));
        if suffix.is_empty() {
            return Err(tag.fault(format!("The {source} tag has no suffix")));
        }
        match self.handles.iter().rfind(|(known, _)| *known == handle) {
            Some((_, prefix)) => {
                let suffix = decode(suffix).ok_or_else(|| tag.fault("URIError: URI malformed"))?;
                Ok(format!("{prefix}{suffix}"))
            }
            None if handle == "!" => Ok(source.into()),
            None => Err(tag.fault(format!("Could not resolve tag: {source}"))),
        }
    }
}

/// Version 1.1 has other types. Any other version is read as 1.2.
fn check_version(version: &str) -> Result<(), String> {
    let is_number = |part: &str| !part.is_empty() && part.bytes().all(|byte| byte.is_ascii_digit());
    match version.split_once('.') {
        _ if version == "1.1" => Err("YAML version 1.1 is not supported".into()),
        Some((major, minor)) if is_number(major) && is_number(minor) => Ok(()),
        _ => Err(format!("Unsupported YAML version {version}")),
    }
}

/// Resolves `%` codes. `None` when they are not UTF-8.
fn decode(text: &str) -> Option<String> {
    let mut bytes = Vec::with_capacity(text.len());
    let mut rest = text;
    while let Some((plain, code)) = rest.split_once('%') {
        bytes.extend(plain.bytes());
        bytes.push(u8::from_str_radix(code.get(..2)?, 16).ok()?);
        rest = code.get(2..)?;
    }
    bytes.extend(rest.bytes());
    String::from_utf8(bytes).ok()
}
