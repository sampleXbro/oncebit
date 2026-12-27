//! Reads the workflow files of this repository: maps, lists, blocks of text and the short forms `{ a: b }` and `[a, b]`.
//! It knows no other part of YAML and stops at a line that it cannot place.
use oncebit::js::{Json, Map};

struct Reader {
    lines: Vec<(usize, String)>,
    at: usize,
}

pub fn read(text: &str) -> Json {
    let lines = text.lines().map(|line| (line.len() - line.trim_start().len(), line.trim().to_string())).collect();
    let mut reader = Reader { lines, at: 0 };
    let value = reader.block(0);
    assert_eq!(reader.next(), None, "line {} has another place", reader.at + 1);
    value
}

impl Reader {
    /// The depth of the next line that holds a value.
    fn next(&mut self) -> Option<usize> {
        while self.lines.get(self.at).is_some_and(|(_, line)| line.is_empty() || line.starts_with('#')) { self.at += 1; }
        self.lines.get(self.at).map(|(depth, _)| *depth)
    }

    fn block(&mut self, depth: usize) -> Json {
        if self.next() != Some(depth) { return Json::Null; }
        if self.lines[self.at].1.starts_with("- ") { self.list(depth) } else { self.map(depth) }
    }

    fn list(&mut self, depth: usize) -> Json {
        let mut items = Vec::new();
        while self.next() == Some(depth) {
            let line = &mut self.lines[self.at];
            let item = line.1.strip_prefix("- ").unwrap_or_else(|| panic!("no item: {}", line.1)).to_string();
            if item.starts_with(['{', '[', '"', '\'']) || key(&item).is_none() {
                self.at += 1;
                items.push(value(&item));
            } else {
                *line = (depth + 2, item);
                items.push(self.map(depth + 2));
            }
        }
        Json::Arr(items)
    }

    fn map(&mut self, depth: usize) -> Json {
        let mut map = Map::new();
        while self.next() == Some(depth) {
            let line = self.lines[self.at].1.clone();
            let (name, rest) = key(&line).unwrap_or_else(|| panic!("no key: {line}"));
            self.at += 1;
            let found = match rest {
                "" => match self.next() {
                    Some(deeper) if deeper > depth => self.block(deeper),
                    _ => Json::Null,
                },
                "|" | ">-" => self.text(depth, if rest == "|" { "\n" } else { " " }),
                _ => value(rest),
            };
            assert!(map.get(name).is_none(), "{name} stands twice");
            map.insert(name.to_string(), found);
        }
        Json::Obj(map)
    }

    fn text(&mut self, depth: usize, between: &str) -> Json {
        let start = self.at;
        while self.lines.get(self.at).is_some_and(|(found, line)| *found > depth || line.is_empty()) { self.at += 1; }
        let lines: Vec<&str> = self.lines[start..self.at].iter().map(|(_, line)| line.as_str()).collect();
        Json::Str(lines.join(between))
    }
}

fn key(line: &str) -> Option<(&str, &str)> {
    let (name, rest) = line.split_once(": ").or_else(|| line.strip_suffix(':').map(|name| (name, "")))?;
    (!name.contains(' ')).then(|| (name, plain(rest)))
}

/// The text without the comment at its end.
fn plain(text: &str) -> &str {
    if text.starts_with(['"', '\'']) { text } else { text.split(" #").next().unwrap().trim() }
}

fn value(text: &str) -> Json {
    let text = plain(text);
    let inside = |open: char, close: char| text.strip_prefix(open).and_then(|rest| rest.strip_suffix(close)).map(str::trim);
    let parts = |list: &str| list.split(',').map(|part| part.trim().to_string()).filter(|part| !part.is_empty()).collect::<Vec<_>>();
    if let Some(list) = inside('[', ']') { return Json::Arr(parts(list).iter().map(|part| value(part)).collect()); }
    if let Some(fields) = inside('{', '}') {
        let mut map = Map::new();
        for field in parts(fields) {
            let (name, rest) = key(&field).unwrap_or_else(|| panic!("no key: {field}"));
            map.insert(name.to_string(), value(rest));
        }
        return Json::Obj(map);
    }
    match text {
        "true" => Json::Bool(true),
        "false" => Json::Bool(false),
        _ => Json::Str(inside('\'', '\'').or_else(|| inside('"', '"')).unwrap_or(text).to_string()),
    }
}
