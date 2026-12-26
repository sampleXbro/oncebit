//! Turns a parsed pattern into steps for the matcher.
use super::node::{Class, Node, Parsed};

pub(super) enum Step {
    Char(char),
    Any,
    Class(Class),
    Start,
    End,
    Boundary { negated: bool },
    Save(usize),
    /// Try the first target, then the second.
    Split(usize, usize),
    Jump(usize),
    Done,
}

pub(super) struct Program {
    pub steps: Vec<Step>,
    pub slots: usize,
    pub multiline: bool,
    pub fold: Option<fn(char) -> char>,
}

pub(super) fn compile(parsed: &Parsed, flags: &str) -> Result<Program, String> {
    let fold: Option<fn(char) -> char> = match (flags.contains('i'), flags.contains('u')) {
        (true, true) => Some(fold_unicode),
        (true, false) => Some(|c| c.to_ascii_lowercase()),
        _ => None,
    };
    let mut steps = vec![Step::Save(0)];
    emit(&parsed.node, &mut steps, fold)?;
    steps.push(Step::Save(1));
    steps.push(Step::Done);
    Ok(Program { steps, slots: 2 * (parsed.groups + 1), multiline: flags.contains('m'), fold })
}

/// Simple case folding; the two non-ASCII letters that fold to ASCII ones are listed.
fn fold_unicode(c: char) -> char {
    match c {
        '\u{17f}' => 's',
        '\u{212a}' => 'k',
        c => {
            let mut lower = c.to_lowercase();
            match (lower.next(), lower.next()) {
                (Some(one), None) => one,
                _ => c,
            }
        }
    }
}

fn emit(node: &Node, steps: &mut Vec<Step>, fold: Option<fn(char) -> char>) -> Result<(), String> {
    match node {
        Node::Empty => {}
        Node::Char(c) => steps.push(Step::Char(fold.map_or(*c, |f| f(*c)))),
        Node::Any => steps.push(Step::Any),
        Node::Class(class) => steps.push(Step::Class(class.clone())),
        Node::Start => steps.push(Step::Start),
        Node::End => steps.push(Step::End),
        Node::Boundary { negated } => steps.push(Step::Boundary { negated: *negated }),
        Node::Group(None, body) => emit(body, steps, fold)?,
        Node::Group(Some(slot), body) => {
            steps.push(Step::Save(2 * slot));
            emit(body, steps, fold)?;
            steps.push(Step::Save(2 * slot + 1));
        }
        Node::Concat(items) => items.iter().try_for_each(|item| emit(item, steps, fold))?,
        Node::Either(options) => either(options, steps, fold)?,
        Node::Repeat { body, min, max, greedy } => {
            if can_be_empty(body) {
                return Err("a repeated part can match nothing".into());
            }
            (0..*min).try_for_each(|_| emit(body, steps, fold))?;
            match max {
                None => repeat_forever(body, *greedy, steps, fold)?,
                Some(max) => optional(max.saturating_sub(*min), body, *greedy, steps, fold)?,
            }
        }
        Node::Look { .. } => return Err("look-around is not supported".into()),
        Node::Unsupported(what) => return Err(format!("{what} is not supported")),
    }
    Ok(())
}

fn either(options: &[Node], steps: &mut Vec<Step>, fold: Option<fn(char) -> char>) -> Result<(), String> {
    let mut exits = Vec::new();
    for (i, option) in options.iter().enumerate() {
        if i + 1 == options.len() {
            emit(option, steps, fold)?;
            break;
        }
        let split = steps.len();
        steps.push(Step::Split(split + 1, 0));
        emit(option, steps, fold)?;
        exits.push(steps.len());
        steps.push(Step::Jump(0));
        steps[split] = Step::Split(split + 1, steps.len());
    }
    let end = steps.len();
    exits.into_iter().for_each(|exit| steps[exit] = Step::Jump(end));
    Ok(())
}

fn repeat_forever(body: &Node, greedy: bool, steps: &mut Vec<Step>, fold: Option<fn(char) -> char>) -> Result<(), String> {
    let split = steps.len();
    steps.push(Step::Done);
    emit(body, steps, fold)?;
    steps.push(Step::Jump(split));
    steps[split] = choice(split + 1, steps.len(), greedy);
    Ok(())
}

/// Up to `count` copies. Behind a copy that is left out no other one is tried: if each could be left out alone, a
/// mismatch would try every combination of them.
fn optional(count: u32, body: &Node, greedy: bool, steps: &mut Vec<Step>, fold: Option<fn(char) -> char>) -> Result<(), String> {
    let mut splits = Vec::new();
    for _ in 0..count {
        splits.push(steps.len());
        steps.push(Step::Done);
        emit(body, steps, fold)?;
    }
    let end = steps.len();
    splits.into_iter().for_each(|split| steps[split] = choice(split + 1, end, greedy));
    Ok(())
}

fn choice(body: usize, after: usize, greedy: bool) -> Step {
    if greedy { Step::Split(body, after) } else { Step::Split(after, body) }
}

fn can_be_empty(node: &Node) -> bool {
    match node {
        Node::Char(_) | Node::Any | Node::Class(_) | Node::Unsupported(_) => false,
        Node::Empty | Node::Look { .. } | Node::Start | Node::End | Node::Boundary { .. } => true,
        Node::Group(_, body) => can_be_empty(body),
        Node::Concat(items) => items.iter().all(can_be_empty),
        Node::Either(options) => options.iter().any(can_be_empty),
        Node::Repeat { body, min, .. } => *min == 0 || can_be_empty(body),
    }
}
