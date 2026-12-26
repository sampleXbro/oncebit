//! A merge of text lines, for sides that cannot be read as a graph.
use crate::sys::fs::{self, IoFail, IoResult};
use crate::sys::{env, git};

const OURS: &str = "this branch";
const BASE: &str = "common ancestor";
const THEIRS: &str = "incoming branch";

/// Writes the merge of Git into the file of our side. Conflict markers hold what clashes, together
/// with the common ancestor, so `lessons resolve` can still combine the sides. When a merge driver
/// fails, Git takes its file as it is for the result, so our side alone would drop the other branch.
pub fn write_textual_merge(base: &str, ours: &str, theirs: &str) -> IoResult<()> {
    let labels = ["-L", OURS, "-L", BASE, "-L", THEIRS];
    let args: Vec<&str> = ["merge-file", "--diff3"].into_iter().chain(labels).chain([ours, base, theirs]).collect();
    // The number of conflicts, up to 127; any other code is a failure.
    if (0..=127).contains(&git::run(&env::cwd(), &args, None).status) {
        return Ok(());
    }
    let [base, mine, theirs] = [base, ours, theirs].map(|path| fs::read_any(path).unwrap_or_default());
    // Without a limit, a merge that fails again and again on its own result fills the memory.
    if (base.len() + mine.len() + theirs.len()) as u64 > fs::MAX_TEXT_BYTES {
        return Err(IoFail { code: "ERR_STRING_TOO_LONG", message: "Invalid string length".into() });
    }
    fs::write_text(ours, &whole_file_conflict(&base, &mine, &theirs))
}

/// One conflict block with the three whole files.
pub fn whole_file_conflict(base: &str, ours: &str, theirs: &str) -> String {
    let lines = |text: &str| if text.is_empty() || text.ends_with('\n') { text.to_string() } else { format!("{text}\n") };
    format!(
        "<<<<<<< {OURS}\n{}||||||| {BASE}\n{}=======\n{}>>>>>>> {THEIRS}\n",
        lines(ours), lines(base), lines(theirs)
    )
}
