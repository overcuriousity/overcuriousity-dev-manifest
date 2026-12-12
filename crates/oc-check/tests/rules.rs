use std::path::Path;

use oc_check::{check_file, check_html};

fn rules(path: &str, text: &str) -> Vec<&'static str> {
    check_file(Path::new(path), text).into_iter().map(|f| f.rule).collect()
}

#[test]
fn each_bad_snippet_triggers_exactly_its_rule() {
    let unsafe_inline = concat!("script-src 'unsafe", "-inline'");
    let cases: [(&str, String, &str); 10] = [
        ("a/x.html", "<button onclick=\"go()\">x</button>".into(), "inline-handler"),
        ("a/x.css", ".a { color: #ff0000; }".into(), "literal-colour"),
        ("a/x.js", "el.textContent = 'rgb(1, 2, 3)';".into(), "literal-colour"),
        ("a/x.html", "<p style=\"margin:0\">x</p>".into(), "inline-style"),
        ("a/x.html", "<script>alert1()</script>".into(), "inline-script"),
        ("a/x.html", "<button hx-on:click=\"x\">".into(), "hx-on"),
        ("a/x.js", "if (confirm(\"Sure?\")) go();".into(), "native-dialog"),
        ("a/x.css", "@import url(https://cdn.example/x.css);".into(), "external-url"),
        ("a/x.rs", format!("const CSP: &str = \"{unsafe_inline}\";"), "csp-unsafe"),
        ("a/x.css", ".a { font-size: 0.8rem; }".into(), "small-text"),
    ];
    for (path, text, rule) in cases {
        assert_eq!(rules(path, &text), vec![rule], "{path}: {text}");
    }
}

#[test]
fn clean_snippets_pass() {
    assert!(rules("a/00-tokens.css", ":root { --c: #ffffff; }").is_empty());
    assert!(rules("a/x.css", ".a { color: var(--c); font-size: max(0.75rem, 12px); background: color-mix(in srgb, var(--c) 10%, transparent); }").is_empty());
    assert!(
        rules(
            "a/x.html",
            "<svg xmlns=\"http://www.w3.org/2000/svg\"></svg><a href=\"#main\">x</a><script src=\"/a.js\"></script>"
        )
        .is_empty()
    );
    assert!(rules("a/x.js", "export function confirmEnabled(a, b) { return a === b; }").is_empty());
}

#[test]
fn vendor_files_may_contain_urls_but_not_unsafe_csp() {
    assert!(rules("assets/vendor/htmx.min.js", "var u = 'https://htmx.org';").is_empty());
    let bad = concat!("'unsafe", "-eval'");
    assert_eq!(rules("assets/vendor/x.js", bad), vec!["csp-unsafe"]);
}

#[test]
fn rendered_html_allows_the_theme_color_meta_only() {
    let ok = "<meta name=\"theme-color\" media=\"(prefers-color-scheme: light)\" content=\"#f8f6f1\">";
    assert!(check_html(ok).is_empty());
    assert_eq!(check_html("<div style=\"color:red\">").len(), 1);
}

#[test]
fn own_origin_links_are_allowed_in_rendered_pages() {
    assert!(
        oc_check::check_html_for("<a href=\"http://localhost:8080/notes/1\">x</a>", "http://localhost:8080").is_empty()
    );
    assert_eq!(oc_check::check_html_for("<a href=\"https://evil.example/\">x</a>", "http://localhost:8080").len(), 1);
}

#[test]
fn tsx_flags_literal_colours_and_native_dialogs() {
    assert_eq!(rules("a/X.tsx", "const c = \"#ff0000\";"), vec!["literal-colour"]);
    assert_eq!(rules("a/X.tsx", "if (confirm(\"Sure?\")) go();"), vec!["native-dialog"]);
    assert_eq!(rules("a/x.ts", "fetch(\"https://cdn.example/x.js\");"), vec!["external-url"]);
}

#[test]
fn tsx_style_props_and_handlers_are_not_csp_violations() {
    assert!(rules("a/X.tsx", "<div style={{ width: w }} onClick={go} />").is_empty());
    assert!(rules("a/X.jsx", "<button onClick={() => remove(id)}>x</button>").is_empty());
}

#[test]
fn every_finding_carries_the_manifest_id_of_its_rule() {
    let f = check_file(Path::new("a/x.css"), ".a { color: #ff0000; }");
    assert_eq!(f[0].id, "VIS-06");
    let f = check_file(Path::new("a/x.html"), "<p style=\"margin:0\">x</p>");
    assert_eq!(f[0].id, "SEC-03");
    for (rule, id) in oc_check::RULE_IDS {
        assert!(id.contains('-'), "{rule} maps to {id}");
    }
}

#[test]
fn each_security_check_has_its_own_rule_id() {
    let id = |r: &str| oc_check::RULE_IDS.iter().find(|(n, _)| *n == r).map(|(_, i)| *i).unwrap_or_default();
    let ids = [id("inline-style"), id("inline-script"), id("csp-unsafe")];
    assert!(ids[0] != ids[1] && ids[1] != ids[2] && ids[0] != ids[2], "{ids:?}");
    assert_eq!(id("inline-script"), id("inline-handler"));
}

#[test]
fn ts_hex_in_comments_and_private_names_is_not_a_colour() {
    assert!(rules("a/x.ts", "// fixes #123").is_empty());
    assert!(rules("a/x.ts", "class A { #add() { return 1; } }").is_empty());
    assert_eq!(rules("a/x.ts", "const c = `#ff0000`;"), vec!["literal-colour"]);
}

#[test]
fn tests_and_build_output_are_not_scanned() {
    let dir = std::env::temp_dir().join(format!("oc-check-skip-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    for p in ["b.test.tsx", "c.spec.ts", "dist/x.js", "build/y.js", "coverage/z.js"] {
        let f = dir.join(p);
        std::fs::create_dir_all(f.parent().unwrap_or(&dir)).unwrap_or_else(|e| panic!("{e}"));
        std::fs::write(&f, "const c = \"#ff0000\";\n").unwrap_or_else(|e| panic!("{e}"));
    }
    assert!(oc_check::check_tree(&dir).is_empty());
}

#[test]
fn html_flags_urls_only_where_the_browser_loads_or_follows_them() {
    let loads = [
        "<script src=\"https://cdn.example/x.js\"></script>",
        "<link rel=\"stylesheet\" href=\"https://cdn.example/x.css\">",
        "<a href='https://evil.example/'>x</a>",
        "<form action=https://evil.example/post>",
        "<button formaction=\"https://evil.example/\">x</button>",
        "<img srcset=\"/a.png 1x, https://cdn.example/b.png 2x\">",
        "<video poster=\"https://cdn.example/p.jpg\"></video>",
        "<object data=\"https://cdn.example/x.svg\"></object>",
        "<img data-src=\"https://cdn.example/x.png\">",
        "<button hx-get=\"https://evil.example/x\">x</button>",
        "<meta http-equiv=\"refresh\" content=\"0; url=https://evil.example/\">",
        "<style>@import url(https://cdn.example/x.css);</style>",
        "<style>@import \"https://cdn.example/x.css\";</style>",
    ];
    for html in loads {
        assert_eq!(check_html(html).iter().map(|f| f.rule).collect::<Vec<_>>(), vec!["external-url"], "{html}");
        assert_eq!(rules("a/x.html", html), vec!["external-url"], "{html}");
    }
    let shown = [
        "<input name=\"server\" value=\"https://cloud.example\">",
        "<td>https://cloud.example/remote.php/dav</td>",
        "<code>curl https://cloud.example</code>",
        "<input placeholder=\"https://cloud.example\">",
        "<span title=\"https://cloud.example\">x</span>",
        "<meta property=\"og:url\" content=\"https://cloud.example/\">",
    ];
    for html in shown {
        assert!(check_html(html).is_empty(), "{html}");
        assert!(rules("a/x.html", html).is_empty(), "{html}");
    }
}
