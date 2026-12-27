//! When a session without a signal from its host begins and ends. Showing a rule again costs a
//! few hundred tokens; hiding one from a new chat loses the point of recall.
use crate::js::{number::base36, text::trim};
use crate::lessons::logs::recall_log::{first_set, session_id};
use crate::sys::{env::{now_ms, today_iso, var}, fs};

/// A rule counts as seen for at most this long when nobody reports a context reset.
pub const AUTO_SESSION_TTL_MS: i64 = 60 * 60 * 1000;
/// After a pause this long the previous chat is over.
pub const AUTO_SESSION_IDLE_MS: i64 = 30 * 60 * 1000;

/// Clocks of two processes may differ by this much.
const FUTURE_TOLERANCE_MS: i64 = 60_000;

/// Our hook sets it for the shell: a new value for each new context, see `mark_shell_context`.
const SHELL_CONTEXT_ENV: &str = "ONCEBIT_CONTEXT";
/// The one that the hook of AgentsMesh sets.
const OLD_CONTEXT_ENV: &str = "AGENTSMESH_LESSONS_CONTEXT";

/// What tells the shell commands of two contexts apart: the session ids that Claude Code and Codex export to them, and
/// our own mark.
fn host_session_ids() -> [Option<String>; 3] {
    [var("CLAUDE_CODE_SESSION_ID"), var("CODEX_THREAD_ID"), first_set([SHELL_CONTEXT_ENV, OLD_CONTEXT_ENV])]
}

/// The session of `--session auto`: the exported id, else the one of the agent that runs us, else one per day.
pub fn auto_session_id() -> String {
    session_id().or_else(|| host_session_key(host_session_ids())).unwrap_or_else(day_bucket_id)
}

/// All parts count: an agent that was started inside another one also has the outer id, and a new context of one
/// session has a new mark. The prefix keeps this list apart from the hook's own, because a sub-agent's shell has the id
/// of its parent.
fn host_session_key(ids: impl IntoIterator<Item = Option<String>>) -> Option<String> {
    let named: Vec<String> = ids.into_iter().flatten().map(|id| trim(&id).to_string()).filter(|id| !id.is_empty()).collect();
    (!named.is_empty()).then(|| format!("auto-{}", named.join("+")))
}

/// Every id that the agent's own recalls may have used. They run in another process than the hook that asks, and
/// one of the two may lack the variable.
pub fn auto_session_candidates(host_session: Option<&str>) -> impl Iterator<Item = String> {
    [Some(auto_session_id()), host_session_key([host_session.map(str::to_string)]), Some(day_bucket_id())].into_iter().flatten()
}

/// Starts a new `--session auto` list for the shell commands of a new context. Claude Code reads the file before each
/// command. To clear the old list is not enough: in its sandbox the commands have a temp folder of their own, which the
/// hook does not know. Without the mark the old list still expires by itself.
pub fn mark_shell_context(source: Option<&str>, session: Option<&str>) {
    let Some(file) = var("CLAUDE_ENV_FILE").filter(|file| !file.is_empty()) else { return };
    // A user can export the variable too: only the hook of this Claude Code session may write.
    if session.is_none() || var("CLAUDE_CODE_SESSION_ID").as_deref() != session {
        return;
    }
    let mark = |name: &str| format!("export {name}=");
    // A resumed context keeps its mark. If it is gone, an older list would come back.
    let is_marked = |text: String| [SHELL_CONTEXT_ENV, OLD_CONTEXT_ENV].iter().any(|name| text.contains(&mark(name)));
    if source == Some("resume") && fs::read_text(&file).is_ok_and(is_marked) {
        return;
    }
    let _ = fs::append_text(&file, &format!("\n{}{}\n", mark(SHELL_CONTEXT_ENV), base36(now_ms() as u64)));
}

pub fn day_bucket_id() -> String {
    format!("auto-{}", today_iso())
}

/// How old a stamp is; `None` for one in the future, which must not hide a rule forever.
pub fn stamp_age_ms(stamp: f64) -> Option<f64> {
    let now = now_ms() as f64;
    (stamp - now <= FUTURE_TOLERANCE_MS as f64).then(|| (now - stamp).max(0.0))
}

/// Whether the last activity is longer ago than the pause that ends a chat. `None` stamps come
/// from an old store without times.
pub fn is_idle_session<'a>(stamps: Option<impl IntoIterator<Item = &'a f64>>, last_at: Option<f64>) -> bool {
    let mut stamps = stamps.into_iter().flatten().peekable();
    if stamps.peek().is_none() {
        return false;
    }
    let newest = stamps.fold(last_at.unwrap_or(0.0), |newest, stamp| if *stamp > newest { *stamp } else { newest });
    stamp_age_ms(newest).is_none_or(|age| age > AUTO_SESSION_IDLE_MS as f64)
}
