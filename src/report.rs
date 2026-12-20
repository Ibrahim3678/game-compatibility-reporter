use crate::privacy::{Masks, Privacy};
use chrono::{DateTime, SecondsFormat, Utc};
use serde::Serialize;
use std::{
    fmt::Write as _,
    fs::OpenOptions,
    io::{self, Write},
    os::unix::fs::OpenOptionsExt,
    path::Path,
    time::SystemTime,
};

pub const GAME: [&str; 5] = [
    "Game title",
    "Store / launcher",
    "App ID",
    "Compatibility layer / runtime",
    "Issue description",
];
pub fn now() -> String {
    DateTime::<Utc>::from(SystemTime::now()).to_rfc3339_opts(SecondsFormat::Secs, true)
}

#[derive(Clone, Copy, Serialize, Debug, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Succeeded,
    Failed,
    Skipped,
}
impl Status {
    pub fn label(self) -> &'static str {
        match self {
            Self::Succeeded => "Succeeded",
            Self::Failed => "Failed",
            Self::Skipped => "Skipped",
        }
    }
}

#[derive(Clone, Serialize, Debug)]
pub struct Field {
    pub name: &'static str,
    pub status: Status,
    pub value: String,
    pub method: &'static str,
    pub edited: bool,
}
impl Field {
    pub fn new(
        name: &'static str,
        status: Status,
        value: impl Into<String>,
        method: &'static str,
    ) -> Self {
        Self {
            name,
            status,
            value: value.into(),
            method,
            edited: false,
        }
    }
    pub fn manual(name: &'static str, value: &str, method: &'static str) -> Self {
        if value.trim().is_empty() {
            Self::new(name, Status::Skipped, "Not provided", method)
        } else {
            Self::new(name, Status::Succeeded, value, method)
        }
    }
}

#[derive(Clone, Serialize)]
pub struct Report {
    pub application: &'static str,
    pub version: &'static str,
    pub collected_at_utc: String,
    pub demo: bool,
    pub game: Vec<Field>,
    pub system: Vec<Field>,
    pub launch_output: Field,
}
impl Default for Report {
    fn default() -> Self {
        Self {
            application: "Game Compatibility Reporter",
            version: env!("CARGO_PKG_VERSION"),
            collected_at_utc: now(),
            demo: false,
            game: GAME
                .iter()
                .map(|n| Field::manual(n, "", "Manual entry"))
                .collect(),
            system: crate::collect::empty(),
            launch_output: Field::manual("Launch output", "", "No source selected"),
        }
    }
}

#[derive(PartialEq, Clone, Copy)]
pub enum Format {
    Markdown,
    Json,
}
impl Report {
    pub fn fields_mut(&mut self) -> impl Iterator<Item = &mut Field> {
        self.game
            .iter_mut()
            .chain(&mut self.system)
            .chain(std::iter::once(&mut self.launch_output))
    }
    pub fn fields(&self) -> impl Iterator<Item = &Field> {
        self.game
            .iter()
            .chain(&self.system)
            .chain(std::iter::once(&self.launch_output))
    }
    pub fn sanitized(&self, privacy: &Privacy, masks: Masks) -> Self {
        let mut report = self.clone();
        for f in report.fields_mut() {
            f.value = privacy.clean(&f.value, masks);
        }
        report
    }
    pub fn render(&self, format: Format, privacy: &Privacy, masks: Masks) -> String {
        let report = self.sanitized(privacy, masks);
        if format == Format::Json {
            return serde_json::to_string_pretty(&report).expect("string fields serialize") + "\n";
        }
        let mut s = format!(
            "# {} v{}\n\nCollected (UTC) · {}\n\n",
            report.application, report.version, report.collected_at_utc
        );
        if self.demo {
            s.push_str("**Demo report · fictional data**\n\n");
        }
        for (section, fields) in [
            ("Game and issue", &report.game[..]),
            ("System diagnostics", &report.system[..]),
            ("Launch output", std::slice::from_ref(&report.launch_output)),
        ] {
            writeln!(s, "## {section}\n").unwrap();
            for f in fields {
                writeln!(
                    s,
                    "### {} · {}{}\n\nMethod · {}\n",
                    f.name,
                    f.status.label(),
                    if f.edited { " · Edited" } else { "" },
                    f.method
                )
                .unwrap();
                // Indented code prevents Markdown / HTML injection, including nested fences.
                for line in f.value.split('\n') {
                    writeln!(s, "    {line}").unwrap();
                }
                s.push('\n');
            }
        }
        s
    }
}

pub fn save_new(path: &Path, text: &str) -> io::Result<()> {
    let mut file = OpenOptions::new()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(path)?;
    file.write_all(text.as_bytes())?;
    file.sync_all()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::privacy::DEFAULT;
    #[test]
    fn stable_escaped_and_complete() {
        let mut r = Report::default();
        r.game[0] = Field::manual(GAME[0], "Game \"A\"\n# Test\n<img>", "Manual entry");
        let render = |f| r.render(f, &Privacy::default(), DEFAULT);
        let j = render(Format::Json);
        assert_eq!(j, render(Format::Json));
        let data: serde_json::Value = serde_json::from_str(&j).unwrap();
        assert_eq!(data["game"][0]["value"], r.game[0].value);
        assert_eq!(data["system"][0]["status"], "skipped");
        assert!(render(Format::Markdown).contains("\n    <img>"));
    }
}
