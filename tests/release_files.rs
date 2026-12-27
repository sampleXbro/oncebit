//! The names in the workflows, installers, templates and documents of a release must agree, because no single run sees all of them.
mod common;
use oncebit::js::Json;
use oncebit::yaml::parse;
use std::collections::BTreeSet;

const WORKFLOWS: [&str; 4] = ["build", "ci", "release", "website"];
const SYSTEMS: [&str; 3] = ["-apple-darwin", "-unknown-linux-musl", "-pc-windows-msvc"];

fn read(path: &str) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|e| panic!("{path}: {e}"))
}

fn workflow(name: &str) -> Json {
    parse(&read(&format!(".github/workflows/{name}.yml"))).unwrap()
}

fn fields(value: &Json) -> Vec<(String, &Json)> {
    let Json::Obj(map) = value else { panic!("not an object: {value:?}") };
    map.iter().map(|(key, value)| (key.to_string(), value)).collect()
}

fn steps(job: &Json) -> &[Json] {
    job.get("steps").and_then(Json::as_arr).unwrap_or(&[])
}

/// Every name such as `x86_64-apple-darwin` in a text.
fn targets(text: &str) -> BTreeSet<String> {
    let words = text.split(|c: char| !(c.is_ascii_alphanumeric() || c == '_' || c == '-'));
    let mut found = BTreeSet::new();
    for word in words {
        for system in SYSTEMS {
            if let Some((cpu, _)) = word.split_once(system) {
                let cpu = cpu.rsplit('-').next().unwrap();
                if !cpu.is_empty() { found.insert(format!("{cpu}{system}")); }
            }
        }
    }
    found
}

fn setting(name: &str) -> String {
    let start = format!("{name} = \"");
    let cargo = read("Cargo.toml");
    cargo.lines().find_map(|line| line.strip_prefix(&start)).unwrap().trim_end_matches('"').to_string()
}

#[test]
fn every_place_names_the_same_systems() {
    let build = workflow("build");
    let matrix = build.get("jobs").and_then(|jobs| jobs.get("system")).and_then(|job| job.get("strategy"));
    let rows = matrix.and_then(|m| m.get("matrix")).and_then(|m| m.get("include")).and_then(Json::as_arr).unwrap();
    let all: BTreeSet<String> = rows.iter().map(|row| row.get("target").and_then(Json::as_str).unwrap().to_string()).collect();
    assert_eq!((rows.len(), all.len()), (6, 6));
    let some = |wanted: fn(&str) -> bool| all.iter().filter(|name| wanted(name)).cloned().collect::<BTreeSet<_>>();
    let unix = some(|name| !name.contains("windows"));
    let windows = some(|name| name.contains("windows"));
    for (path, wanted) in [
        (".github/workflows/build.yml", &all),
        ("docs/releasing.md", &all),
        ("install.sh", &unix),
        ("install.ps1", &windows),
        ("packaging/homebrew/oncebit.rb.tmpl", &unix),
        ("packaging/scoop/oncebit.json.tmpl", &windows),
        ("scripts/npm.mjs", &all),
    ] {
        assert_eq!(&targets(&read(path)), wanted, "{path}");
    }
}

#[test]
fn every_place_names_the_same_repository() {
    let repository = setting("repository");
    let owner = repository.trim_start_matches("https://github.com/").trim_end_matches("/oncebit").to_string();
    for path in ["README.md", "CHANGELOG.md", "CONTRIBUTING.md", "SECURITY.md", "docs/releasing.md", "install.sh", "install.ps1"] {
        let text = read(path);
        for (start, found) in text.match_indices("/oncebit") {
            let before = text[..start].rsplit(|c: char| c.is_whitespace() || "`'\"(<=".contains(c)).next().unwrap();
            // A longer path is a file of the release, for example oncebit.json.
            if let Some(name) = before.strip_prefix("https://github.com/").filter(|name| !name.contains('/')) {
                assert_eq!(name, owner, "{path}: {before}{found}");
            }
        }
    }
    // The templates get the address from Cargo.toml, so they name none.
    for path in ["packaging/homebrew/oncebit.rb.tmpl", "packaging/scoop/oncebit.json.tmpl"] {
        assert!(!read(path).contains(&owner), "{path}");
    }
    let release = workflow("release");
    let tap = release.get("env").and_then(|env| env.get("TAP")).and_then(Json::as_str).unwrap();
    let command = format!("brew install {}/oncebit", tap.replace("homebrew-", ""));
    assert!(tap.starts_with(&format!("{owner}/homebrew-")));
    for path in ["README.md", "docs/releasing.md"] {
        assert!(read(path).contains(&command), "{path} has no `{command}`");
    }
}

#[test]
fn the_version_of_the_crate_has_a_place_in_the_changelog() {
    let entry = format!("\n## [{}] - ", setting("version"));
    assert_eq!(read("CHANGELOG.md").matches(&entry).count(), 1);
    assert_eq!(setting("version"), env!("CARGO_PKG_VERSION"));
}

#[test]
fn each_action_is_pinned_and_each_job_has_few_rights() {
    let mut actions = 0;
    for name in WORKFLOWS {
        let file = workflow(name);
        assert!(fields(file.get("permissions").unwrap()).is_empty(), "{name}: rights belong to a job");
        for (id, job) in fields(file.get("jobs").unwrap()) {
            let place = format!("{name}.{id}");
            assert!(job.get("permissions").is_some(), "{place} has no permissions");
            if let Some(called) = job.get("uses").and_then(Json::as_str) {
                assert_eq!(called, "./.github/workflows/build.yml", "{place}");
                continue;
            }
            assert!(job.get("timeout-minutes").is_some(), "{place} has no timeout");
            for step in steps(job) {
                // A value in the text of a script would be run as code. It belongs into env.
                let script = step.get("run").and_then(Json::as_str).unwrap_or("");
                assert!(!script.contains("${{"), "{place}: {script}");
                let Some(uses) = step.get("uses").and_then(Json::as_str) else { continue };
                let (action, sha) = uses.split_once('@').unwrap();
                assert!(sha.len() == 40 && sha.bytes().all(|b| b.is_ascii_hexdigit()), "{place}: {uses}");
                actions += 1;
                if action == "actions/checkout" {
                    let keeps = step.get("with").and_then(|with| with.get("persist-credentials"));
                    let pushes = step.get("with").and_then(|with| with.get("token")).is_some();
                    assert_eq!(keeps, Some(&Json::Bool(pushes)), "{place}: a token stays only where the job pushes");
                }
            }
        }
    }
    let texts: String = WORKFLOWS.iter().map(|name| read(&format!(".github/workflows/{name}.yml"))).collect();
    let commented = texts.lines().filter(|line| line.contains("uses: actions/") && line.contains(" # v")).count();
    assert_eq!(commented, actions, "each pinned action names its version");
}

#[test]
fn the_required_check_waits_for_every_other_job() {
    let ci = workflow("ci");
    let jobs = fields(ci.get("jobs").unwrap());
    let needs = ci.get("jobs").and_then(|jobs| jobs.get("required")).and_then(|job| job.get("needs")).and_then(Json::as_arr).unwrap();
    let needs: BTreeSet<&str> = needs.iter().filter_map(Json::as_str).collect();
    let others: BTreeSet<&str> = jobs.iter().map(|(id, _)| id.as_str()).filter(|id| *id != "required").collect();
    assert_eq!(needs, others);
}

#[test]
fn a_cut_installer_does_nothing() {
    let sh = read("install.sh");
    assert_eq!(sh.lines().last(), Some("main"));
    let ps1 = read("install.ps1");
    assert!(ps1.lines().last().unwrap().starts_with("Install-Oncebit "));
    // Windows PowerShell reads a file without a mark in the old code page of the system.
    assert!(ps1.is_ascii());
}

#[test]
fn the_website_is_tested_before_a_merge_and_before_it_goes_live() {
    let tests = "node --test \"website/tests/*.test.mjs\"";
    for path in [".github/workflows/ci.yml", ".github/workflows/website.yml", "scripts/check.sh"] {
        assert!(read(path).contains(tests), "{path}");
    }
    let site = workflow("website");
    let live = site.get("jobs").and_then(|jobs| jobs.get("deploy")).unwrap();
    assert_eq!(live.get("needs").and_then(Json::as_str), Some("build"));
    let rights: Vec<String> = fields(live.get("permissions").unwrap()).into_iter().map(|(name, _)| name).collect();
    assert_eq!(rights, ["pages", "id-token"]);
}
