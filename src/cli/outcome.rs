//! What a command returns: an exit code, data for `--json`, and lines for people.
use crate::js::{Json, to_json};
use crate::lessons::error::LessonsError;
use crate::sys::console;

#[derive(Clone, Debug, PartialEq)]
pub enum Line {
    Info(String),
    Success(String),
    Warn(String),
    Error(String),
    /// Written to stdout as it is: no mark, no line end. Like every line it is left out with `--json`.
    Raw(String),
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Outcome {
    pub exit: i32,
    /// Left out of the JSON envelope when missing.
    pub data: Option<Json>,
    pub error: Option<String>,
    pub code: Option<&'static str>,
    /// Printed in order. A failure without lines prints its error.
    pub lines: Vec<Line>,
}

impl Outcome {
    pub fn ok(data: Json, lines: Vec<Line>) -> Self {
        Self { data: Some(data), lines, ..Self::default() }
    }

    pub fn failed(exit: i32, error: impl Into<String>, data: Json) -> Self {
        Self { exit, error: Some(error.into()), data: Some(data), ..Self::default() }
    }

    /// Add the stable code of the failure behind this result.
    pub fn coded(mut self, error: &LessonsError) -> Self {
        self.code = error.code();
        self
    }

    /// A failure no command handled.
    pub fn crash(error: &LessonsError) -> Self {
        Self { exit: 1, error: Some(error.message.clone()), ..Self::default() }
    }

    fn envelope(&self, command: &str) -> Json {
        let ok = self.exit == 0;
        let error = self.error.clone().filter(|e| !e.is_empty()).unwrap_or_else(|| format!("Command '{command}' failed"));
        Json::object([
            ("success", Some(Json::Bool(ok))),
            ("command", Some(Json::from(command))),
            ("error", (!ok).then(|| Json::Str(error))),
            ("code", self.code.filter(|_| !ok).map(Json::from)),
            ("data", self.data.clone()),
        ])
    }

    /// Print the result and return the exit code.
    pub fn finish(self, command: &str, json: bool) -> i32 {
        if json {
            console::write_out(&format!("{}\n", to_json(&self.envelope(command))));
            return self.exit;
        }
        if let (true, Some(error)) = (self.lines.is_empty(), self.error.as_deref().filter(|e| !e.is_empty())) {
            console::error(error);
        }
        for line in &self.lines {
            match line {
                Line::Info(text) => console::info(text),
                Line::Success(text) => console::success(text),
                Line::Warn(text) => console::warn(text),
                Line::Error(text) => console::error(text),
                Line::Raw(text) => {
                    console::write_out(text);
                }
            }
        }
        self.exit
    }
}
