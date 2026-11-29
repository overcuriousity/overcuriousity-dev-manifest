use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;
use serde::Deserialize;

const PAGES: [&str; 14] = [
    include_str!("../../../manifest/00-principles.md"),
    include_str!("../../../manifest/10-visual.md"),
    include_str!("../../../manifest/20-components.md"),
    include_str!("../../../manifest/30-layout.md"),
    include_str!("../../../manifest/40-interaction.md"),
    include_str!("../../../manifest/50-stack.md"),
    include_str!("../../../manifest/51-python.md"),
    include_str!("../../../manifest/52-shell.md"),
    include_str!("../../../manifest/53-js.md"),
    include_str!("../../../manifest/60-security.md"),
    include_str!("../../../manifest/70-ops.md"),
    include_str!("../../../manifest/80-code.md"),
    include_str!("../../../manifest/90-anti-patterns.md"),
    include_str!("../../../manifest/95-deviations.md"),
];

static RULE_ID: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"(?m)^- (?:MUST|SHOULD|NEVER|MAY) ([A-Z]+-\d{2})\b").unwrap_or_else(|e| panic!("{e}"))
});

/// Every rule ID this build of oc-check knows.
pub fn manifest_ids() -> BTreeSet<String> {
    PAGES.iter().flat_map(|p| RULE_ID.captures_iter(p).map(|c| c[1].to_owned())).collect()
}

#[derive(Debug)]
pub enum DeviationError {
    Config(String),
    NotInAgents(String),
    UnknownId(String),
}

impl fmt::Display for DeviationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Config(msg) => write!(f, "oc-check.toml: {msg}"),
            Self::NotInAgents(id) => {
                write!(
                    f,
                    "{id} is accepted in oc-check.toml; add an `accepted` row for it to the Deviations table in AGENTS.md."
                )
            }
            Self::UnknownId(id) => write!(f, "{id} in oc-check.toml is not a manifest rule; check the ID."),
        }
    }
}

impl std::error::Error for DeviationError {}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    #[serde(default)]
    accept: Vec<String>,
}

/// IDs the repo at `root` accepts, each backed by an `accepted` row in its AGENTS.md.
pub fn load_accepted(root: &Path) -> Result<BTreeSet<String>, DeviationError> {
    let Ok(text) = std::fs::read_to_string(root.join("oc-check.toml")) else {
        return Ok(BTreeSet::new());
    };
    let cfg: Config = toml::from_str(&text).map_err(|e| DeviationError::Config(e.message().to_owned()))?;
    let known = manifest_ids();
    let agents = std::fs::read_to_string(root.join("AGENTS.md")).unwrap_or_default();
    let accepted_rows: BTreeSet<String> = agents
        .lines()
        .filter(|l| l.trim_start().starts_with('|'))
        .filter_map(|l| {
            let cells: Vec<&str> = l.trim().trim_matches('|').split('|').map(str::trim).collect();
            let (first, last) = (cells.first()?, cells.last()?);
            last.eq_ignore_ascii_case("accepted").then(|| first.trim_matches('`').to_owned())
        })
        .collect();
    for id in &cfg.accept {
        if !known.contains(id) {
            return Err(DeviationError::UnknownId(id.clone()));
        }
        if !accepted_rows.contains(id) {
            return Err(DeviationError::NotInAgents(id.clone()));
        }
    }
    Ok(cfg.accept.into_iter().collect())
}
