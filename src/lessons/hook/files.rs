//! Which files a tool call touches, and which lessons project they belong to.
use super::project::Project;
use crate::js::text::{cmp, slice};
use crate::lessons::graph::paths::find_lessons_root;
use crate::lessons::matching::normalize::{normalize_recall_file, real_prefix};
use crate::sys::path::{dirname, from_system, relative, resolve, to_slash};
use std::cmp::Reverse;
use std::collections::HashMap;

/// How much of an error is searched for a path; a tool names the file at the start.
const MAX_ERROR_CHARS: usize = 2000;

/// The nearest lessons project above a file. Each folder is looked up once.
#[derive(Default)]
struct Finder(HashMap<String, Option<String>>);

impl Finder {
    fn project_of(&mut self, path: &str) -> Option<&str> {
        let folder = dirname(path);
        self.0.entry(folder).or_insert_with_key(|folder| find_lessons_root(folder)).as_deref()
    }

    fn is_own(&mut self, path: &str, root: &str) -> bool {
        // A link such as `/tmp` gives one folder two names.
        self.project_of(path).is_some_and(|project| project == root || real_prefix(project) == real_prefix(root))
    }
}

/// The project of the first file by path that is in one: a package in a larger repository can have lessons of
/// its own.
pub fn project_of_files<'p>(paths: impl Iterator<Item = &'p str>, start: &str) -> Option<String> {
    let mut paths: Vec<String> = paths.map(|path| full_path(path, start)).collect();
    paths.sort_by(|a, b| cmp(a, b));
    let mut finder = Finder::default();
    paths.iter().find_map(|path| finder.project_of(path).map(str::to_string))
}

fn full_path(path: &str, start: &str) -> String {
    resolve(start, &to_slash(&from_system(path)))
}

/// The path of a file relative to the project.
pub fn project_path(file: &str, project: &Project) -> String {
    normalize_recall_file(&full_path(file, &project.start), &project.root, None)
}

/// A file of a patch.
pub struct PatchFile {
    /// Relative to the project.
    pub path: String,
    /// Its nearest project is this one: not outside it, nor in a project inside it.
    own: bool,
    /// The path as the patch writes it.
    written: Vec<String>,
}

/// Every file once. The project's own files come first, because only the first ones get a recall; then by path,
/// because the order inside a patch says nothing.
pub fn patch_files(paths: &[String], project: &Project) -> Vec<PatchFile> {
    let mut finder = Finder::default();
    let mut files: Vec<PatchFile> = Vec::new();
    let mut places: HashMap<String, usize> = HashMap::new();
    for raw in paths {
        let path = project_path(raw, project);
        let at = *places.entry(path.clone()).or_insert_with(|| {
            files.push(PatchFile { path, own: false, written: Vec::new() });
            files.len() - 1
        });
        let file = &mut files[at];
        file.own = file.own || finder.is_own(&full_path(raw, &project.start), &project.root);
        file.written.push(to_slash(raw));
    }
    files.sort_by(|a, b| b.own.cmp(&a.own).then_with(|| cmp(&a.path, &b.path)));
    files
}

/// A tool can name a file as written, from the start folder, in full, or by its real path.
fn spellings(written: &str, start: &str) -> [String; 4] {
    let full = full_path(written, start);
    [written.to_string(), relative(start, &full), real_prefix(&full), full]
}

/// The file that the error names first; the lines it quotes after that can name other ones. At one place the
/// longest path counts (`a` and `a b.ts`), then the one written as in the patch, not as seen from the project.
pub fn file_in_error<'f>(error: &str, files: &'f [PatchFile], start: &str) -> Option<&'f str> {
    let text = to_slash(&slice(error, 0, MAX_ERROR_CHARS));
    let written = files.iter().flat_map(|file| file.written.iter().map(move |raw| (file, raw)));
    let written = written.flat_map(|(file, raw)| spellings(raw, start).map(|spelling| (file, spelling)));
    let spelled = written.chain(files.iter().map(|file| (file, file.path.clone())));
    let named = spelled.filter_map(|(file, spelling)| Some(((find_path(&text, &spelling)?, Reverse(spelling.len())), file)));
    named.min_by_key(|(place, _)| *place).map(|(_, file)| file.path.as_str())
}

/// Where the text names `path` as a whole: `src/a.ts` is not in `src/a.tsx` or `data.ts`.
fn find_path(text: &str, path: &str) -> Option<usize> {
    let is_word = |c: char| c.is_ascii_alphanumeric() || c == '_';
    let is_whole = |at: usize| {
        let mut after = text[at + path.len()..].chars();
        let goes_on = match after.next() {
            Some('.') => after.next().is_some_and(is_word),
            next => next.is_some_and(|c| is_word(c) || c == '/' || c == '-'),
        };
        !goes_on && !text[..at].ends_with(|c| is_word(c) || c == '.' || c == '-')
    };
    let mut from = 0;
    while !path.is_empty() {
        let at = from + text[from..].find(path)?;
        if is_whole(at) {
            return Some(at);
        }
        from = at + text[at..].chars().next().map_or(1, char::len_utf8);
    }
    None
}
