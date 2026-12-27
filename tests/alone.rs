//! Oncebit works alone, and nothing in it knows the program where the lessons began. Only the license keeps that name.
use std::process::Command;

#[test]
fn only_the_license_names_the_first_program() {
    // In a container the checkout can belong to another user, and Git would refuse it.
    let listed = Command::new("git").args(["-c", "safe.directory=*", "ls-files", "-z"]).output().unwrap();
    assert!(listed.status.success(), "this test needs a Git checkout");
    let name = ["agents", "mesh"].concat();
    let holds = |bytes: &[u8]| String::from_utf8_lossy(bytes).to_lowercase().contains(&name);
    let files: Vec<&str> = std::str::from_utf8(&listed.stdout).unwrap().split_terminator('\0').collect();
    assert!(files.len() > 300, "{files:?}");
    let found: Vec<&&str> = files.iter().filter(|path| holds(path.as_bytes()) || std::fs::read(path).is_ok_and(|bytes| holds(&bytes))).collect();
    assert_eq!(found, [&"LICENSE"]);
}
