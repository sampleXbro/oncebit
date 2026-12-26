//! How narrow a file glob is. A rule about one file must come before a rule about a whole folder,
//! and a glob for every file is no trigger at all.
use super::get_glob_matcher;

/// Below this a glob fires on most of the repository. Worth a warning, never a refusal.
pub const BROAD_GLOB_NARROWNESS: f64 = 0.34;

/// Paths that a glob for every file must all match: with and without an extension, hidden, deep,
/// with a space, with other letters, and in the usual build and package folders.
pub const GLOB_PROBE_PATHS: [&str; 12] = [
    "LICENSE",
    "package.json",
    ".gitignore",
    "src/index.ts",
    "src/lib/deep/nested/util.test.ts",
    ".github/workflows/ci.yml",
    "docs/guide/intro.md",
    "docs/my notes.txt",
    "assets/logo.png",
    "dist/app.min.js.map",
    "node_modules/pkg/index.js",
    "src/naïve/файл.ts",
];

/// A leading `!`: the trigger fires on every path that the glob does not name.
pub fn is_negated_glob(pattern: &str) -> bool {
    pattern.starts_with('!')
}

/// From 0, every file, to 1, one exact path: the share of segments without a wildcard. A `**`
/// counts twice, because it spans any depth.
pub fn glob_narrowness(pattern: &str) -> f64 {
    if is_negated_glob(pattern) {
        return 0.0;
    }
    let (mut literal, mut total) = (0_u32, 0_u32);
    for segment in pattern.split(['/', '\\']).filter(|segment| !matches!(*segment, "" | ".")) {
        total += if segment == "**" { 2 } else { 1 };
        literal += u32::from(!segment.contains(['*', '?', '[', ']']));
    }
    if total == 0 { 0.0 } else { f64::from(literal) / f64::from(total) }
}

pub fn is_broad_file_glob(pattern: &str) -> bool {
    glob_narrowness(pattern) < BROAD_GLOB_NARROWNESS
}

/// Whether the glob matches every file, so its lesson would come with every edit.
pub fn is_catch_all_glob(pattern: &str) -> bool {
    if is_negated_glob(pattern) {
        return false;
    }
    get_glob_matcher(pattern).is_some_and(|matcher| GLOB_PROBE_PATHS.iter().all(|path| matcher.test(path, None)))
}
