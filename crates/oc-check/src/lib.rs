//! The mechanical half of `manifest/99-review-checklist.md`.

use std::path::Path;
use std::sync::LazyLock;

use regex::Regex;

mod deviations;
pub use deviations::{DeviationError, load_accepted, manifest_ids};

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Finding {
    pub line: usize,
    pub rule: &'static str,
    pub id: &'static str,
    pub message: String,
}

/// The manifest rule each check enforces; a test keeps these in step with `manifest/`.
pub const RULE_IDS: [(&str, &str); 9] = [
    ("csp-unsafe", "SEC-05"),
    ("literal-colour", "VIS-06"),
    ("inline-style", "SEC-03"),
    ("inline-script", "SEC-04"),
    ("inline-handler", "SEC-04"),
    ("hx-on", "STK-07"),
    ("native-dialog", "INT-03"),
    ("external-url", "SEC-20"),
    ("small-text", "VIS-16"),
];

fn id_of(rule: &str) -> &'static str {
    RULE_IDS.iter().find(|(r, _)| *r == rule).map_or("", |(_, id)| id)
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Css,
    Html,
    Js,
    Jsx,
    Rust,
}

fn re(p: &str) -> Regex {
    Regex::new(p).unwrap_or_else(|e| panic!("bad rule pattern {p}: {e}"))
}

static HEX: LazyLock<Regex> = LazyLock::new(|| re(r"#[0-9a-fA-F]{3,8}\b"));
static HEX_IN_STRING: LazyLock<Regex> = LazyLock::new(|| re(r"[\x22'`]#[0-9a-fA-F]{3,8}\b"));
static COLOR_FN: LazyLock<Regex> = LazyLock::new(|| re(r"\b(rgba?|hsla?)\("));
static STYLE_ATTR: LazyLock<Regex> = LazyLock::new(|| re(r#"\sstyle\s*="#));
static SCRIPT_TAG: LazyLock<Regex> = LazyLock::new(|| re(r"<script\b[^>]*>"));
static HX_ON: LazyLock<Regex> = LazyLock::new(|| re(r"\bhx-on"));
static INLINE_HANDLER: LazyLock<Regex> = LazyLock::new(|| re(r"<[^>]*\son[a-z]+\s*="));
static NATIVE_DIALOG: LazyLock<Regex> = LazyLock::new(|| re(r"\b(confirm|alert|prompt)\s*\("));
static URL: LazyLock<Regex> = LazyLock::new(|| re(r"https?://[^\s\x22')]+"));
/// In HTML, the places a browser fetches or follows a URL: loading attributes (and htmx's verbs),
/// a refresh meta's `content`, and CSS `url(...)` and `@import`. A URL anywhere else is only shown.
static LOAD_ATTR: LazyLock<Regex> = LazyLock::new(|| {
    re(concat!(
        r#"(?i)(?:^|[\s<])(?:data-)?(?:src|srcset|href|xlink:href|action|formaction|poster|data|background|ping|manifest"#,
        r#"|hx-(?:get|post|put|patch|delete))\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+)"#,
    ))
});
static REFRESH: LazyLock<Regex> = LazyLock::new(|| re(r#"(?i)http-equiv\s*=\s*["']?refresh"#));
static CONTENT_ATTR: LazyLock<Regex> = LazyLock::new(|| re(r#"(?i)\scontent\s*=\s*(?:"[^"]*"|'[^']*'|[^\s>]+)"#));
static CSS_LOAD: LazyLock<Regex> = LazyLock::new(|| re(r#"(?i)url\([^)]*\)?|@import\s+[^;]+"#));
static CSP_UNSAFE: LazyLock<Regex> = LazyLock::new(|| re(concat!("'unsafe", r"-(inline|eval|hashes)'")));
static FONT_SIZE: LazyLock<Regex> = LazyLock::new(|| re(r"font-size:\s*([0-9.]+)(px|rem)\b"));

const SVG_NS: &str = "http://www.w3.org/2000/svg";
const COMPACT_ROOT_PX: f64 = 14.0;

fn kind(path: &Path) -> Option<Kind> {
    match path.extension()?.to_str()? {
        "css" => Some(Kind::Css),
        "html" => Some(Kind::Html),
        "js" | "mjs" => Some(Kind::Js),
        "jsx" | "tsx" | "ts" => Some(Kind::Jsx),
        "rs" => Some(Kind::Rust),
        _ => None,
    }
}

fn check(
    text: &str,
    kind: Kind,
    is_tokens: bool,
    is_vendor: bool,
    rendered: bool,
    origin: Option<&str>,
) -> Vec<Finding> {
    let mut out = Vec::new();
    let mut push =
        |line: usize, rule: &'static str, message: String| out.push(Finding { line, rule, id: id_of(rule), message });
    for (i, line) in text.lines().enumerate() {
        let n = i + 1;
        if let Some(m) = CSP_UNSAFE.find(line) {
            push(n, "csp-unsafe", format!("{} weakens the CSP; the manifest forbids it.", m.as_str()));
        }
        if kind == Kind::Rust {
            continue;
        }
        let theme_meta = rendered && line.contains("name=\"theme-color\"");
        if !is_tokens
            && !is_vendor
            && !theme_meta
            && let Some(m) =
                if kind == Kind::Jsx { &HEX_IN_STRING } else { &HEX }.find(line).or_else(|| COLOR_FN.find(line))
        {
            push(n, "literal-colour", format!("{} is a literal colour; use a token from 00-tokens.css.", m.as_str()));
        }
        if kind == Kind::Html {
            if STYLE_ATTR.is_match(line) {
                push(n, "inline-style", "style= attributes break the strict CSP; use a class.".into());
            }
            for tag in SCRIPT_TAG.find_iter(line) {
                if !tag.as_str().contains("src=") {
                    push(n, "inline-script", "Inline scripts break the strict CSP; load a same-origin file.".into());
                }
            }
            if INLINE_HANDLER.is_match(line) {
                push(n, "inline-handler", "on* attributes are inline scripts; bind events in a JS module.".into());
            }
            if HX_ON.is_match(line) {
                push(n, "hx-on", "hx-on needs eval; use a JS module instead.".into());
            }
        }
        if kind != Kind::Css && !is_vendor && NATIVE_DIALOG.is_match(line) {
            push(
                n,
                "native-dialog",
                "Native confirm/alert/prompt is banned; use undo or the typed-name dialog.".into(),
            );
        }
        if !is_vendor {
            let own = |u: &str| origin.is_some_and(|o| u == o || u.starts_with(&format!("{o}/")));
            let urls: Vec<_> = if kind == Kind::Html {
                let mut spans: Vec<_> = LOAD_ATTR.find_iter(line).chain(CSS_LOAD.find_iter(line)).collect();
                if REFRESH.is_match(line) {
                    spans.extend(CONTENT_ATTR.find_iter(line));
                }
                let mut found: Vec<_> = spans
                    .iter()
                    .flat_map(|s| URL.find_iter(s.as_str()).map(move |m| (s.start() + m.start(), m.as_str())))
                    .collect();
                found.sort_unstable();
                found.dedup();
                found.into_iter().map(|(_, u)| u).collect()
            } else {
                URL.find_iter(line).map(|m| m.as_str()).collect()
            };
            for u in urls.into_iter().filter(|u| !u.starts_with(SVG_NS) && !own(u)) {
                push(n, "external-url", format!("{u} points outside the app; vendor the file instead."));
            }
        }
        if kind == Kind::Css {
            for c in FONT_SIZE.captures_iter(line) {
                let value: f64 = c[1].parse().unwrap_or(0.0);
                let px = if &c[2] == "rem" { value * COMPACT_ROOT_PX } else { value };
                if px < 12.0 {
                    push(
                        n,
                        "small-text",
                        format!("font-size {}{} renders at {px:.1}px in compact; the floor is 12px.", &c[1], &c[2]),
                    );
                }
            }
        }
    }
    out
}

pub fn check_file(path: &Path, text: &str) -> Vec<Finding> {
    let Some(kind) = kind(path) else {
        return Vec::new();
    };
    let is_tokens = path.file_name().is_some_and(|n| n == "00-tokens.css");
    let is_vendor = path.components().any(|c| c.as_os_str() == "vendor");
    check(text, kind, is_tokens, is_vendor, false, None)
}

/// Rules for a page the app rendered, used by apps' tests against every route.
pub fn check_html(text: &str) -> Vec<Finding> {
    check(text, Kind::Html, false, false, true, None)
}

/// Like [`check_html`], with links to the app's own origin allowed.
pub fn check_html_for(text: &str, origin: &str) -> Vec<Finding> {
    check(text, Kind::Html, false, false, true, Some(origin))
}

const SKIP_DIRS: [&str; 9] =
    ["target", ".git", ".superpowers", ".claude", "node_modules", ".sqlx", "dist", "build", "coverage"];

pub fn check_tree(root: &Path) -> Vec<(std::path::PathBuf, Finding)> {
    let mut out = Vec::new();
    let walker = walkdir::WalkDir::new(root)
        .into_iter()
        .filter_entry(|e| !(e.file_type().is_dir() && e.file_name().to_str().is_some_and(|n| SKIP_DIRS.contains(&n))));
    for entry in walker.filter_map(Result::ok).filter(|e| e.file_type().is_file()) {
        let path = entry.path();
        if path.file_name().and_then(|n| n.to_str()).is_some_and(|n| n.contains(".test.") || n.contains(".spec.")) {
            continue;
        }
        let Ok(text) = std::fs::read_to_string(path) else {
            continue;
        };
        out.extend(check_file(path, &text).into_iter().map(|f| (path.to_path_buf(), f)));
    }
    out
}
