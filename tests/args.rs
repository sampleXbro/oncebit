//! Command lines are read and refused as AgentsMesh does.
mod common;
use common::{Report, golden, text};
use oncebit::cli::{args, flags::Flag, usage};
use oncebit::js::Json;

fn json(flag: &Flag) -> Json {
    match flag {
        Flag::On(on) => Json::Bool(*on),
        Flag::Text(value) => Json::from(value.as_str()),
        Flag::Many(values) => Json::strings(values),
    }
}

#[test]
fn command_lines_are_read_as_agentsmesh_reads_them() {
    let mut report = Report::default();
    for case in golden("args").as_arr().unwrap() {
        let argv: Vec<String> = case.get("argv").and_then(Json::as_arr).unwrap().iter().map(|word| text(word).to_string()).collect();
        let parsed = args::parse(&argv);
        report.check(&argv, parsed.command.as_str(), text(case.get("command").unwrap()));
        let flags: Vec<(String, Json)> = parsed.flags.iter().map(|(name, flag)| (name.to_string(), json(flag))).collect();
        let want: Vec<(String, Json)> =
            case.get("flags").and_then(Json::as_obj).unwrap().iter().map(|(name, flag)| (name.to_string(), flag.clone())).collect();
        report.check(&argv, flags, want);
        report.check(&argv, Json::strings(&parsed.args), case.get("args").unwrap().clone());

        let checked = parsed.command == "lessons" && !parsed.args.is_empty() && parsed.flags.get("help") != Some(&Flag::On(true));
        let sub = checked.then(|| usage::find(&parsed.args[0])).flatten();
        let problem = sub.and_then(|sub| usage::check(sub, &parsed.flags, &parsed.args[1..]));
        report.check(&argv, problem.map_or(Json::Null, Json::from), case.get("problem").unwrap().clone());
    }
}
