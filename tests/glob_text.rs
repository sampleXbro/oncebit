//! The look at the plain text of a glob, which spares most globs the parser, against the parsed glob.
mod common;

use common::random::Random;
use oncebit::lessons::glob::{cannot_match, get_glob_matcher};
use oncebit::lessons::types::WorkBudget;

/// Parts of globs and of paths. The odd ones: a Kelvin sign that becomes a `K`, and an accent of its own.
const PARTS: [&str; 34] = [
    "a", "a", "b", "src", "src", "/", "/", "/", "/", ".", "./", ".ts", ".ts", "x.ts", "*", "*", "**", "**/", "/**", "?", "[ab]", "[^a]", "[", "]", "{a,b}",
    "{,a}", "{b/**,a}", "{", "}", "!", "\\", "\u{212a}", "K", "e\u{301}",
];
const PATH_PARTS: [&str; 14] = ["a", "a", "b", "src", "src", "/", "/", "/", ".", ".ts", "x.ts", "\u{212a}", "K", "e\u{301}"];

const LIMIT: i64 = 1_000_000;

/// The answer of the parsed glob and what it cost.
fn parsed(pattern: &str, path: &str) -> (bool, i64) {
    let mut budget = WorkBudget { remaining: LIMIT };
    let hit = get_glob_matcher(pattern).is_some_and(|glob| glob.test(path, Some(&mut budget)));
    (hit, LIMIT - budget.remaining)
}

#[test]
fn a_glob_is_ruled_out_only_when_the_parsed_one_says_no_at_no_cost() {
    let mut random = Random::new(7);
    let (mut ruled_out, mut hits) = (0, 0);
    for _ in 0..300_000 {
        let pattern = random.text(&PARTS, 7);
        // Half of the paths come from the glob, so that many match.
        let path = if random.chance(50) {
            let star = random.pick(&["", "a", "src", "a/b", "b.ts"]);
            pattern.replace("**", star).replace(['*', '?'], "b").replace("[ab]", "a").replace("{a,b}", "b").replace("{,a}", "")
        } else {
            random.text(&PATH_PARTS, 6)
        };
        let answer = parsed(&pattern, &path);
        hits += usize::from(answer.0);
        if cannot_match(&pattern, &path) {
            ruled_out += 1;
            assert_eq!(answer, (false, 0), "{pattern:?} on {path:?}");
        }
    }
    assert!(ruled_out > 30_000 && hits > 30_000, "ruled out {ruled_out}, hits {hits}");
}

#[test]
fn the_usual_globs_of_other_files_are_ruled_out() {
    let path = "src/lessons/glob/mod.rs";
    for pattern in ["src/lessons/glob/mod.ts", "tests/**", "tests/*.rs", "**/*.ts", "README.md", "src/lessons/{a,b}.ts", "sr"] {
        assert!(cannot_match(pattern, path), "{pattern}");
    }
    for pattern in ["src/lessons/glob/mod.rs", "src/**", "**/*.rs", "src/*/glob/mod.rs", "!src/core/**", "./src/lessons/**", "src/lessons/glob/mod.rs/**", "src/core/**", "src/x/mod.rs"] {
        assert!(!cannot_match(pattern, path), "{pattern}");
    }
}
