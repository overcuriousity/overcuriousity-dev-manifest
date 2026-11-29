use std::fs;
use std::path::Path;

fn root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR")).parent().and_then(Path::parent).unwrap_or(Path::new("."))
}

fn read(rel: &str) -> String {
    fs::read_to_string(root().join(rel)).unwrap_or_else(|e| panic!("{rel}: {e}"))
}

fn backticked_paths(text: &str) -> Vec<String> {
    text.split('`')
        .skip(1)
        .step_by(2)
        .filter(|s| {
            (s.starts_with("manifest/")
                || s.starts_with("crates/")
                || s.starts_with("templates/")
                || s.starts_with("docs/"))
                && !s.contains(' ')
                && !s.contains('*')
                && !s.contains('<')
        })
        .map(str::to_owned)
        .collect()
}

#[test]
fn every_path_named_in_agents_and_readme_exists() {
    for doc in ["AGENTS.md", "README.md"] {
        for p in backticked_paths(&read(doc)) {
            assert!(root().join(p.trim_end_matches('/')).exists(), "{doc} names {p}, which does not exist");
        }
    }
}

#[test]
fn token_values_quoted_in_10_visual_match_the_token_file() {
    let css = read("crates/oc-kit/assets/css/00-tokens.css");
    let (light, dark) = oc_kit_tokens(&css);
    let visual = read("manifest/10-visual.md");
    let mut checked = 0;
    for line in visual.lines().filter(|l| l.starts_with("| `--color-")) {
        let cells: Vec<&str> = line.split('|').map(str::trim).collect();
        let name = cells[1].trim_matches('`');
        let (l, d) = (cells[2].trim_matches('`'), cells[3].trim_matches('`'));
        if l.starts_with('#') {
            assert_eq!(light.get(name).map(String::as_str), Some(l), "{name} light");
            assert_eq!(dark.get(name).map(String::as_str), Some(d), "{name} dark");
            checked += 1;
        }
    }
    assert!(checked >= 15, "only {checked} token rows found");
}

fn oc_kit_tokens(
    css: &str,
) -> (std::collections::BTreeMap<String, String>, std::collections::BTreeMap<String, String>) {
    let block = |sel: &str| {
        let start = css.find(sel).map(|i| i + sel.len()).unwrap_or(0);
        let open = css[start..].find('{').map(|i| start + i + 1).unwrap_or(0);
        let close = css[open..].find('}').map(|i| open + i).unwrap_or(open);
        css[open..close]
            .split(';')
            .filter_map(|d| d.split_once(':'))
            .map(|(k, v)| (k.trim().to_owned(), v.trim().to_owned()))
            .filter(|(k, v)| k.starts_with("--") && v.starts_with('#'))
            .collect::<std::collections::BTreeMap<_, _>>()
    };
    let light = block(":root");
    let mut dark = light.clone();
    dark.extend(block(":root[data-theme=\"dark\"]"));
    (light, dark)
}

#[test]
fn the_csp_in_60_security_is_the_one_oc_kit_sends() {
    let src = read("crates/oc-kit/src/security/headers.rs");
    let csp = src.split("pub const CSP: &str = \"").nth(1).and_then(|s| s.split('"').next()).unwrap_or_default();
    assert!(!csp.is_empty());
    assert!(read("manifest/60-security.md").contains(csp), "60-security.md does not quote the CSP oc-kit sends");
}

#[test]
fn rule_lines_start_with_must_should_never_or_may() {
    for entry in fs::read_dir(root().join("manifest")).unwrap_or_else(|e| panic!("{e}")) {
        let path = entry.map(|e| e.path()).unwrap_or_default();
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or_default().to_owned();
        if name.starts_with("99-") || name == "sources.md" {
            continue;
        }
        let text = fs::read_to_string(&path).unwrap_or_default();
        for line in text.lines().filter(|l| l.starts_with("- ")) {
            assert!(
                ["- MUST", "- SHOULD", "- NEVER", "- MAY"].iter().any(|p| line.starts_with(p)),
                "{name}: top-level list item is not a rule: {line}"
            );
        }
    }
}

const PREFIXES: [(&str, &str); 14] = [
    ("00", "PRI"),
    ("10", "VIS"),
    ("20", "CMP"),
    ("30", "LAY"),
    ("40", "INT"),
    ("50", "STK"),
    ("51", "PY"),
    ("52", "SH"),
    ("53", "JS"),
    ("60", "SEC"),
    ("70", "OPS"),
    ("80", "COD"),
    ("90", "ANT"),
    ("95", "DEV"),
];

fn rule_pages() -> Vec<(String, String)> {
    let mut pages: Vec<(String, String)> = fs::read_dir(root().join("manifest"))
        .unwrap_or_else(|e| panic!("{e}"))
        .filter_map(Result::ok)
        .map(|e| e.path())
        .filter_map(|p| {
            let name = p.file_name()?.to_str()?.to_owned();
            (!name.starts_with("99-") && name != "sources.md")
                .then(|| (name, fs::read_to_string(&p).unwrap_or_default()))
        })
        .collect();
    pages.sort();
    pages
}

fn rule_ids(text: &str) -> Vec<String> {
    let id = regex::Regex::new(r"^- (MUST|SHOULD|NEVER|MAY) ([A-Z]+-\d{2})\b").unwrap_or_else(|e| panic!("{e}"));
    text.lines().filter_map(|l| id.captures(l).map(|c| c[2].to_owned())).collect()
}

#[test]
fn every_rule_line_carries_an_id_with_its_pages_prefix() {
    for (name, text) in rule_pages() {
        let prefix = PREFIXES
            .iter()
            .find(|(n, _)| name.starts_with(n))
            .map(|(_, p)| *p)
            .unwrap_or_else(|| panic!("{name}: no rule prefix for this page"));
        let shape = regex::Regex::new(&format!(r"^- (MUST|SHOULD|NEVER|MAY) {prefix}-\d{{2}}( \[(web|tui|cli)\])?: "))
            .unwrap_or_else(|e| panic!("{e}"));
        for line in text.lines().filter(|l| l.starts_with("- ")) {
            assert!(shape.is_match(line), "{name}: rule without a {prefix}-NN id: {line}");
        }
    }
}

#[test]
fn rule_ids_are_unique_across_the_manifest() {
    let mut seen = std::collections::BTreeSet::new();
    for (name, text) in rule_pages() {
        for id in rule_ids(&text) {
            assert!(seen.insert(id.clone()), "{name}: {id} is used twice");
        }
    }
}

#[test]
fn every_page_declares_what_it_applies_to() {
    for (name, text) in rule_pages() {
        let line = text
            .lines()
            .find(|l| l.starts_with("Applies to: "))
            .unwrap_or_else(|| panic!("{name}: no Applies to line"));
        let kinds = line.trim_start_matches("Applies to: ").trim_end_matches('.');
        for k in kinds.split(", ") {
            assert!(["web", "tui", "cli"].contains(&k), "{name}: unknown kind {k:?}");
        }
    }
}

#[test]
fn every_oc_check_rule_id_exists_in_the_manifest() {
    let all: Vec<String> = rule_pages().iter().flat_map(|(_, t)| rule_ids(t)).collect();
    for (rule, id) in oc_check::RULE_IDS {
        assert!(all.iter().any(|a| a == id), "oc-check rule {rule} names {id}, which is not a manifest rule");
    }
}

#[test]
fn oc_check_embeds_every_manifest_page() {
    let files: std::collections::BTreeSet<String> = rule_pages().iter().flat_map(|(_, t)| rule_ids(t)).collect();
    assert_eq!(oc_check::manifest_ids(), files, "add the new page to PAGES in crates/oc-check/src/deviations.rs");
}

fn rule_line(id: &str) -> String {
    rule_pages()
        .into_iter()
        .flat_map(|(_, t)| t.lines().map(str::to_owned).collect::<Vec<_>>())
        .find(|l| l.contains(&format!(" {id}:")) || l.contains(&format!(" {id} [")))
        .unwrap_or_else(|| panic!("{id} not found"))
}

#[test]
fn rust_toolchain_rules_apply_to_every_rust_app() {
    let stack = read("manifest/50-stack.md");
    for line in
        stack.lines().filter(|l| ["Cargo.lock", "unsafe_code", "cargo-deny", "thiserror"].iter().any(|k| l.contains(k)))
    {
        assert!(!line.contains("[web]"), "50-stack.md narrows a toolchain rule to web apps: {line}");
    }
}

#[test]
fn browser_only_interaction_rules_are_marked_web() {
    for n in 5..=12 {
        let line = rule_line(&format!("INT-{n:02}"));
        assert!(line.contains("[web]"), "{line}");
    }
}

#[test]
fn service_lifecycle_rules_are_marked_web_and_bundles_are_for_every_app() {
    for line in read("manifest/70-ops.md").lines().filter(|l| l.starts_with("- ")) {
        if ["systemd", "check-config", "nginx", "/healthz"].iter().any(|k| line.contains(k)) {
            assert!(line.contains("[web]"), "70-ops.md: service rule binds every app: {line}");
        }
    }
    let bundle = rule_line("OPS-06");
    assert!(!bundle.contains("[web]") && bundle.contains("SHA256SUMS"), "{bundle}");
}

#[test]
fn the_shipped_id_list_matches_the_manifest() {
    let shipped: std::collections::BTreeSet<String> =
        read("crates/oc-check/src/manifest_ids.txt").lines().map(str::to_owned).collect();
    let files: std::collections::BTreeSet<String> = rule_pages().iter().flat_map(|(_, t)| rule_ids(t)).collect();
    assert_eq!(shipped, files, "regenerate crates/oc-check/src/manifest_ids.txt from manifest/");
}

#[test]
fn oc_check_reads_no_file_outside_its_crate() {
    for f in ["crates/oc-check/src/lib.rs", "crates/oc-check/src/deviations.rs", "crates/oc-check/src/main.rs"] {
        assert!(
            !read(f).contains("include_str!(\"../../"),
            "{f} embeds a file from outside the crate; vendoring breaks"
        );
    }
}
