//! What differs between Windows, Linux and macOS. The rules for Windows are plain functions, so every system checks them.
mod common;

use common::TempDir;
use oncebit::js::{Json, parse_json, stringify::ascii_json, to_json};
use oncebit::lessons::graph::store::unlock_command;
use oncebit::sys::path::{from_windows, resolve, same_path};
use oncebit::sys::{console::{harmless, wants_colors}, env, fs, launcher::{is_only_a_script, is_on_path}, lock::state::Holder};

#[test]
fn a_drive_has_one_form() {
    for (given, want) in [
        (r"C:\a\b.ts", "C:/a/b.ts"),
        (r"\\?\C:\a", "C:/a"),
        (r"\\?\UNC\server\share\a", "//server/share/a"),
        (r"\\server\share\a", "//server/share/a"),
        (r"\\?\Volume{0a}\a", "//?/Volume{0a}/a"),
        // Cursor names folders like this.
        ("/C:/Users/a/proj", "C:/Users/a/proj"),
        ("/c:/Users/a/proj", "c:/Users/a/proj"),
        ("/home/a", "/home/a"),
        ("/c/Users", "/c/Users"),
        (r"src\é.ts", "src/é.ts"),
        ("", ""),
    ] {
        assert_eq!(from_windows(given), want, "{given}");
    }
}

#[test]
fn the_temp_folder_is_the_one_of_node() {
    let of = |windows: bool, set: &[(&str, &str)]| {
        env::temp_dir_of(windows, |name| set.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string()))
    };
    for (set, want) in [
        (&[("TEMP", r"C:\Users\a\Temp\"), ("TMP", r"D:\x"), ("TMPDIR", "/tmp")][..], "C:/Users/a/Temp"),
        (&[("TEMP", ""), ("TMP", r"D:\x")], "D:/x"),
        (&[("TEMP", r"R:\")], "R:/"),
        (&[("SystemRoot", r"D:\Win"), ("windir", r"E:\Win")], "D:/Win/temp"),
        (&[("windir", r"E:\Win")], "E:/Win/temp"),
        (&[], "C:/Windows/temp"),
    ] {
        assert_eq!(of(true, set), want, "{set:?}");
    }
    for (set, want) in [
        (&[("TMPDIR", "/var/x/"), ("TMP", "/y")][..], "/var/x"),
        (&[("TMP", "/")], "/"),
        (&[("TEMP", r"/a\")], r"/a\"),
        (&[("SystemRoot", r"D:\Win")], "/tmp"),
    ] {
        assert_eq!(of(false, set), want, "{set:?}");
    }
}

#[test]
fn only_windows_ignores_capital_letters_in_paths() {
    assert!(same_path("c:/Users/École", "C:/users/école", true));
    assert!(!same_path("c:/Users/bob", "C:/users/bob", false));
    assert!(!same_path("C:/Users/bob", "C:/Users/bo", true));
    let homes = ["C:/Users/bob".to_string()];
    assert_eq!(env::is_home(&homes, "c:/users/bob"), cfg!(windows));
    assert!(env::is_home(&homes, "C:/Users/bob") && !env::is_home(&[], "C:/Users/bob"));
}

/// The old console of Windows 10 shows the codes instead of the colours, and nothing tells it from the new one except the
/// programs that set these variables.
#[test]
fn colours_go_only_to_a_terminal_that_shows_them() {
    let wants = |windows: bool, terminal: bool, set: &[(&str, &str)]| {
        wants_colors(terminal, windows, |name| set.iter().find(|(key, _)| *key == name).map(|(_, value)| value.to_string()))
    };
    assert!(wants(false, true, &[]) && !wants(false, false, &[]));
    assert!(!wants(true, true, &[]) && !wants(true, true, &[("ConEmuANSI", "OFF")]));
    for shows in [("WT_SESSION", "x"), ("TERM", "xterm"), ("TERM_PROGRAM", "vscode"), ("ANSICON", "1"), ("ConEmuANSI", "ON")] {
        assert!(wants(true, true, &[shows]) && !wants(true, false, &[shows]), "{shows:?}");
        assert!(!wants(true, true, &[shows, ("NO_COLOR", "1")]), "{shows:?}");
    }
    for windows in [true, false] {
        assert!(wants(windows, false, &[("FORCE_COLOR", "1"), ("NO_COLOR", "1")]));
        assert!(!wants(windows, true, &[("FORCE_COLOR", "0"), ("TERM", "xterm")]));
    }
}

#[test]
fn a_read_only_graph_comes_with_the_command_of_the_system() {
    assert_eq!(unlock_command(".agentsmesh/lessons/lessons.json", true), r"attrib -r .agentsmesh\lessons\lessons.json");
    assert_eq!(unlock_command(".oncebit/lessons.json", false), "chmod u+w .oncebit/lessons.json");
}

/// Texts of a cloned project could clear the screen or hide a line. A program that reads the output gets every byte.
#[test]
fn a_terminal_gets_no_codes_from_a_project() {
    let text = "a\u{1b}[2J\u{9b}1Kb\r\n\tc\u{7}é\u{7f}";
    assert_eq!(harmless(text, true), "a[2J1Kb\n\tcé");
    assert_eq!(harmless(text, false), text);
}

/// Windows PowerShell 5.1 reads the output of a program in the code page of the console.
#[test]
fn an_answer_can_be_written_in_ascii_alone() {
    let texts = ["plain \"quoted\" \\ \n", "Müller — naïve", "Не меняй файл", "规则", "🚀 é𝒳", "\u{7f}\u{80}\u{ffff}\u{10ffff}"];
    for text in texts {
        let answer = Json::object([(text, Some(Json::from(text)))]);
        let ascii = ascii_json(&to_json(&answer));
        assert!(ascii.is_ascii(), "{ascii}");
        assert_eq!(parse_json(&ascii), Ok(answer), "{ascii}");
    }
    assert_eq!(ascii_json("{\"a\":\"🚀—é\"}"), r#"{"a":"\ud83d\ude80\u2014\u00e9"}"#);
}

#[test]
fn a_program_on_path_is_a_file_with_an_ending_that_the_system_starts() {
    let dir = TempDir::new();
    for file in ["posix/oncebit", "exe/oncebit.exe", "cmd/oncebit.cmd", "folder/oncebit/readme"] {
        dir.write(file, "");
    }
    let found = |folder: &str, endings: &[&str]| is_on_path("oncebit", &[dir.join(folder)], endings);
    assert_eq!(["posix", "exe", "cmd", "folder", "none"].map(|folder| found(folder, &[""])), [true, false, false, false, false]);
    assert_eq!(["posix", "exe", "cmd", "folder"].map(|folder| found(folder, &["", ".exe"])), [true, true, false, false]);
    assert!(found("cmd", &["", ".exe", ".cmd"]));
    assert!(!is_on_path("", &[dir.join("posix")], &[""]));
}

/// npm makes `oncebit.cmd`. Claude Code starts a program without a shell only when it is a real one.
#[test]
fn a_script_of_npm_needs_a_shell_on_windows() {
    let dir = TempDir::new();
    for file in ["npm/oncebit", "npm/oncebit.cmd", "npm/oncebit.ps1", "scoop/oncebit.exe"] {
        dir.write(file, "");
    }
    let is_script = |folders: &[&str]| is_only_a_script("oncebit", &folders.iter().map(|name| dir.join(name)).collect::<Vec<_>>());
    assert!(is_script(&["npm"]));
    // Not installed yet: most ways to install it bring a real program.
    assert!(!is_script(&["scoop"]) && !is_script(&["npm", "scoop"]) && !is_script(&[]));
}

/// Both must have one form: the project is compared with its files.
#[test]
fn a_real_path_is_written_like_every_other_path() {
    let dir = TempDir::new();
    dir.write("a/b", "");
    assert_eq!(fs::real_path(&dir.join("a/../a/b")), Ok(dir.join("a/b")));
    assert!(!dir.path().contains('?'), "{}", dir.path());
    assert_eq!(resolve(&dir.path(), "x"), dir.join("x"));
}

#[test]
fn a_lock_from_the_other_side_of_wsl_is_judged_by_its_age_alone() {
    let holder = |start: Option<&str>| Holder { proc_start: start.map(str::to_string), ..Holder::this_process("t") };
    let (of_linux, of_windows) = (holder(Some("boot:1")), holder(None));
    for (holder, windows, wsl, want) in [
        (&of_linux, true, false, true),
        (&of_windows, true, false, false),
        (&of_linux, false, true, false),
        (&of_windows, false, true, true),
        // Linux without Windows, and macOS.
        (&of_linux, false, false, false),
        (&of_windows, false, false, false),
    ] {
        assert_eq!(holder.is_from_other_side(windows, wsl), want, "{holder:?} {windows} {wsl}");
    }
}
