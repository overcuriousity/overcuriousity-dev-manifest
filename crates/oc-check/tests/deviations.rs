use std::fs;
use std::path::PathBuf;

use oc_check::{DeviationError, load_accepted};

fn repo(name: &str, toml: Option<&str>, agents: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("oc-check-dev-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap_or_else(|e| panic!("{e:?}"));
    if let Some(t) = toml {
        fs::write(dir.join("oc-check.toml"), t).unwrap_or_else(|e| panic!("{e:?}"));
    }
    fs::write(dir.join("AGENTS.md"), agents).unwrap_or_else(|e| panic!("{e:?}"));
    dir
}

const TABLE: &str = "## Deviations\n\n| Rule | Deviation | Why | Status |\n|---|---|---|---|\n| VIS-06 | chart colours inline | vendored chart lib | accepted |\n| STK-02 | React frontend | rewrite not planned | planned |\n";

#[test]
fn a_repo_without_oc_check_toml_accepts_nothing() {
    assert!(load_accepted(&repo("none", None, TABLE)).unwrap_or_else(|e| panic!("{e:?}")).is_empty());
}

#[test]
fn an_accepted_id_with_an_accepted_agents_row_is_honoured() {
    let got = load_accepted(&repo("ok", Some("accept = [\"VIS-06\"]"), TABLE)).unwrap_or_else(|e| panic!("{e:?}"));
    assert_eq!(got.into_iter().collect::<Vec<_>>(), vec!["VIS-06".to_owned()]);
}

#[test]
fn an_accepted_id_missing_from_agents_md_is_an_error() {
    let err = load_accepted(&repo("missing", Some("accept = [\"INT-03\"]"), TABLE))
        .err()
        .unwrap_or_else(|| panic!("expected an error"));
    assert!(matches!(err, DeviationError::NotInAgents(ref id) if id == "INT-03"), "{err}");
}

#[test]
fn an_accepted_id_whose_row_is_only_planned_is_an_error() {
    let err = load_accepted(&repo("planned", Some("accept = [\"STK-02\"]"), TABLE))
        .err()
        .unwrap_or_else(|| panic!("expected an error"));
    assert!(matches!(err, DeviationError::NotInAgents(ref id) if id == "STK-02"), "{err}");
}

#[test]
fn an_id_that_is_not_in_the_manifest_is_an_error() {
    let err = load_accepted(&repo("unknown", Some("accept = [\"VIS-99\"]"), TABLE))
        .err()
        .unwrap_or_else(|| panic!("expected an error"));
    assert!(matches!(err, DeviationError::UnknownId(ref id) if id == "VIS-99"), "{err}");
}

#[test]
fn a_malformed_oc_check_toml_is_an_error_naming_the_file() {
    let err = load_accepted(&repo("bad", Some("accept = VIS-06"), TABLE))
        .err()
        .unwrap_or_else(|| panic!("expected an error"));
    assert!(matches!(err, DeviationError::Config(_)) && err.to_string().contains("oc-check.toml"), "{err}");
}

fn run(dir: &std::path::Path) -> (bool, String) {
    let out = std::process::Command::new(env!("CARGO_BIN_EXE_oc-check"))
        .arg(dir)
        .output()
        .unwrap_or_else(|e| panic!("{e:?}"));
    (out.status.success(), String::from_utf8_lossy(&out.stdout).into_owned() + &String::from_utf8_lossy(&out.stderr))
}

#[test]
fn accepted_findings_print_as_notes_and_do_not_fail() {
    let dir = repo("cli-ok", Some("accept = [\"VIS-06\"]"), TABLE);
    fs::write(dir.join("a.css"), ".a { color: #ff0000; }\n").unwrap_or_else(|e| panic!("{e:?}"));
    let (ok, out) = run(&dir);
    assert!(ok, "{out}");
    assert!(out.contains("note: ") && out.contains("VIS-06"), "{out}");
}

#[test]
fn findings_fail_without_an_accept_list() {
    let dir = repo("cli-fail", None, TABLE);
    fs::write(dir.join("a.css"), ".a { color: #ff0000; }\n").unwrap_or_else(|e| panic!("{e:?}"));
    assert!(!run(&dir).0);
}

#[test]
fn a_bad_accept_list_fails_the_run() {
    let dir = repo("cli-bad", Some("accept = [\"INT-03\"]"), TABLE);
    let (ok, out) = run(&dir);
    assert!(!ok && out.contains("INT-03"), "{out}");
}

#[test]
fn security_and_legibility_rules_cannot_be_accepted() {
    for id in ["SEC-03", "VIS-16"] {
        let table = format!("| Rule | Deviation | Why | Status |\n|---|---|---|---|\n| {id} | x | y | accepted |\n");
        let err = load_accepted(&repo(&format!("fix-{id}"), Some(&format!("accept = [\"{id}\"]")), &table))
            .err()
            .unwrap_or_else(|| panic!("expected an error"));
        assert!(matches!(err, DeviationError::MustBeFixed(ref got) if got == id), "{err}");
    }
}
