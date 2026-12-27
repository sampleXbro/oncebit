//! What does not fit the schema, with the words of AgentsMesh.

/// The other issues are only counted: a broken file can have one for every second byte.
const MAX_ISSUES: usize = 100;

#[derive(Clone, Debug, PartialEq)]
pub struct SchemaIssue {
    /// Keys and list positions down to the bad value.
    pub path: Vec<String>,
    pub message: String,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct SchemaIssues {
    pub first: Vec<SchemaIssue>,
    /// How many are left out.
    pub more: usize,
}

impl SchemaIssues {
    pub(super) fn add(&mut self, path: impl FnOnce() -> Vec<String>, message: String) {
        if self.first.len() < MAX_ISSUES {
            self.first.push(SchemaIssue { path: path(), message });
        } else {
            self.more += 1;
        }
    }

    pub(super) fn is_empty(&self) -> bool {
        self.first.is_empty()
    }
}

/// `path: message; …`
impl std::fmt::Display for SchemaIssues {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        let lines: Vec<String> = self.first.iter().map(|i| format!("{}: {}", i.path.join("."), i.message)).collect();
        f.write_str(&lines.join("; "))?;
        if self.more > 0 { write!(f, "; and {} more", self.more) } else { Ok(()) }
    }
}
