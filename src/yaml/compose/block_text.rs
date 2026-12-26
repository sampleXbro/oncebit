//! The text of literal and folded block scalars.
use super::{Composer, COMMENT_WITHOUT_SPACE};
use crate::yaml::fault::Fault;
use crate::yaml::parser::tree::Part;
use crate::yaml::token::{Kind, Token};

const DEEP_EMPTY_LINES: &str =
    "Block scalars with more-indented leading empty lines must use an explicit indentation indicator";

struct Header {
    is_folded: bool,
    /// The indentation that the header names, or 0.
    indent: usize,
    /// `-` drops the last line break, `+` keeps all empty lines at the end.
    chomp: Option<char>,
}

fn read_header(tokens: &[Token]) -> Result<Header, Fault> {
    let mut header = Header { is_folded: false, indent: 0, chomp: None };
    let mut has_space = false;
    for token in tokens {
        match token.kind {
            Kind::BlockHeader => {
                header.is_folded = token.source.starts_with('>');
                for (i, mark) in token.source.char_indices().skip(1) {
                    match mark {
                        '-' | '+' if header.chomp.is_none() => header.chomp = Some(mark),
                        '1'..='9' if header.indent == 0 => header.indent = mark as usize - '0' as usize,
                        _ => {
                            let message = format!("Block scalar header includes extra characters: {}", token.source);
                            return Err(Fault::at(token.offset + i, message));
                        }
                    }
                }
            }
            Kind::Space | Kind::Newline => has_space = true,
            Kind::Comment if has_space => {}
            Kind::Comment => return Err(token.fault(COMMENT_WITHOUT_SPACE)),
            _ => return Err(token.fault(format!("Not a YAML token: {}", token.source))),
        }
    }
    Ok(header)
}

impl Composer<'_> {
    /// The text of a block scalar and the place where it ends.
    pub fn block_text(&self, part: &Part) -> Result<(String, usize), Fault> {
        let tokens = part.items.first().map_or(&[][..], |item| &item.start);
        let header = read_header(tokens)?;
        let mut offset = tokens.last().map_or(part.token.offset, Token::end);
        let source = part.token.source;
        let end = offset + source.len();
        let is_blank = |line: &(usize, &str)| matches!(line.1, "" | "\r");
        let lines: Vec<(usize, &str)> = source.split('\n').map(|line| {
            let content = line.trim_start_matches(' ');
            (line.len() - content.len(), content)
        }).collect();
        let Some(first) = lines.iter().position(|line| !is_blank(line)) else {
            let breaks = if header.chomp == Some('+') && !source.is_empty() { (lines.len() - 1).max(1) } else { 0 };
            return Ok(("\n".repeat(breaks), end));
        };

        let (leading, rest) = lines.split_at(first);
        let mut trim = part.token.indent + header.indent;
        for (indent, content) in leading {
            if header.indent == 0 {
                trim = trim.max(*indent);
            }
            offset += indent + content.len() + 1;
        }
        let first_indent = rest.first().map_or(0, |line| line.0);
        if first_indent < trim {
            return Err(Fault::at(offset + first_indent, DEEP_EMPTY_LINES));
        }
        if header.indent == 0 {
            trim = first_indent;
        }
        if trim == 0 && !self.at_root {
            return Err(Fault::at(offset, "Block scalar values in collections must be indented"));
        }
        let last = rest.iter().rposition(|line| !is_blank(line) || line.0 > trim).map_or(0, |i| i + 1);
        let (content, trailing) = rest.split_at(last);
        for (indent, line) in content {
            if *indent < trim && !is_blank(&(0, line)) {
                let source = if header.indent > 0 { "explicit indentation indicator" } else { "first line" };
                let message = format!("Block scalar lines must not be less indented than their {source}");
                return Err(Fault::at(offset + indent, message));
            }
            offset += indent + line.len() + 1;
        }
        let mut text: String = leading.iter().map(|line| spaces(line.0, trim) + "\n").collect();
        text += &if header.is_folded { fold(content, trim) } else { join(content, trim) };
        if header.chomp == Some('+') {
            text.extend(trailing.iter().map(|line| format!("\n{}", spaces(line.0, trim))));
        }
        if header.chomp.is_none() || header.chomp == Some('+') && !text.ends_with('\n') {
            text.push('\n');
        }
        Ok((text, end))
    }
}

/// What is left of an indentation.
fn spaces(indent: usize, trim: usize) -> String {
    " ".repeat(indent.saturating_sub(trim))
}

fn join(lines: &[(usize, &str)], trim: usize) -> String {
    let lines = lines.iter().map(|(indent, line)| spaces(*indent, trim) + line.strip_suffix('\r').unwrap_or(line));
    lines.collect::<Vec<_>>().join("\n")
}

/// Lines become one, except around empty lines and lines that are indented more.
fn fold(lines: &[(usize, &str)], trim: usize) -> String {
    let mut text = String::new();
    let mut separator = "";
    let mut was_deeper = false;
    for (indent, line) in lines {
        let line = line.strip_suffix('\r').unwrap_or(line);
        let is_deeper = *indent > trim || line.starts_with('\t');
        if line.is_empty() && !is_deeper {
            if separator == "\n" {
                text.push('\n');
            }
            separator = "\n";
            continue;
        }
        if is_deeper {
            separator = match separator {
                " " => "\n",
                "\n" if !was_deeper => "\n\n",
                other => other,
            };
        }
        text += separator;
        text += &spaces(*indent, trim);
        text += line;
        separator = if is_deeper { "\n" } else { " " };
        was_deeper = is_deeper;
    }
    text
}
