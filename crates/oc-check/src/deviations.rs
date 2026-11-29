use serde::Deserialize;
use std::collections::BTreeSet;
use std::fmt;
use std::path::Path;

/// Generated from `manifest/`; a test keeps it equal, so the crate builds when vendored.
const MANIFEST_IDS: &str = include_str!("manifest_ids.txt");

/// IDs a project must fix rather than accept: security and legibility.
const MUST_FIX: [&str; 5] = ["VIS-01", "VIS-02", "VIS-05", "VIS-16", "VIS-17"];

/// Every rule ID this build of oc-check knows.
pub fn manifest_ids() -> BTreeSet<String> {
    MANIFEST_IDS.lines().map(str::to_owned).collect()
}

#[derive(Debug)]
pub enum DeviationError {
    Config(String),
    NotInAgents(String),
    UnknownId(String),
    MustBeFixed(String),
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
            Self::MustBeFixed(id) => {
                write!(f, "{id} is a security or legibility rule; fix it and record it as planned until then.")
            }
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
        if id.starts_with("SEC-") || MUST_FIX.contains(&id.as_str()) {
            return Err(DeviationError::MustBeFixed(id.clone()));
        }
        if !accepted_rows.contains(id) {
            return Err(DeviationError::NotInAgents(id.clone()));
        }
    }
    Ok(cfg.accept.into_iter().collect())
}
