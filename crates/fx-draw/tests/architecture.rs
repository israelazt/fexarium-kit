//! Guards of the architecture (see `ARCHITECTURE.md`). They fail when a rule the design depends
//! on is broken.

use std::fs;
use std::path::{Path, PathBuf};

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n != "target") {
                files(&path, out);
            }
        } else {
            out.push(path);
        }
    }
}

fn shown(path: &Path) -> String {
    path.strip_prefix(workspace())
        .unwrap_or(path)
        .to_string_lossy()
        .replace('\\', "/")
}

/// `(path, text)` of every Rust file of `crates/` and `apps/`.
fn rust_files() -> Vec<(String, String)> {
    let mut found = Vec::new();
    files(&workspace().join("crates"), &mut found);
    files(&workspace().join("apps"), &mut found);
    found
        .iter()
        .filter(|p| p.extension().is_some_and(|e| e == "rs"))
        .map(|p| (shown(p), fs::read_to_string(p).unwrap()))
        .collect()
}

/// Without integration tests and examples.
fn product_files() -> Vec<(String, String)> {
    let mut all = rust_files();
    all.retain(|(path, _)| !path.contains("/tests/") && !path.contains("/examples/"));
    all
}

/// `(table, name, line)` of every dependency entry of a manifest.
fn dependencies(manifest: &str) -> Vec<(String, String, String)> {
    let mut table = String::new();
    let mut found = Vec::new();
    for line in manifest.lines().map(str::trim) {
        if line.starts_with('[') {
            table = line.trim_matches(['[', ']']).to_string();
        } else if table.ends_with("dependencies") && !line.starts_with('#') {
            if let Some((name, _)) = line.split_once('=') {
                let name = name.trim().split('.').next().unwrap_or("").to_string();
                found.push((table.clone(), name, line.to_string()));
            }
        }
    }
    found
}

fn manifest(krate: &str) -> String {
    let app = workspace().join("apps").join(krate);
    let dir = if app.is_dir() {
        app
    } else {
        workspace().join("crates").join(krate)
    };
    fs::read_to_string(dir.join("Cargo.toml")).unwrap_or_default()
}

/// The table of `ARCHITECTURE.md`, "Allowed dependencies".
const ALLOWED: [(&str, &[&str]); 9] = [
    ("fx-draw", &[]),
    ("fx-assets", &[]),
    ("fx-tokens", &["fx-draw"]),
    ("fx-arena", &["fx-draw", "fx-tokens", "fx-assets"]),
    (
        "fx-shell",
        &["fx-draw", "fx-tokens", "fx-assets", "fx-arena"],
    ),
    (
        "fx-paint-win",
        &["fx-draw", "fx-assets", "windows", "windows-numerics"],
    ),
    (
        "fx-ui",
        &["fx-draw", "fx-tokens", "fx-assets", "fx-arena", "fx-shell"],
    ),
    ("fx-win", &["fx-paint-win"]),
    ("fx-gallery", &["fx-ui", "fx-win", "winit"]),
];

#[test]
fn each_crate_depends_only_on_what_the_table_allows() {
    for (krate, may) in ALLOWED {
        for (table, name, line) in dependencies(&manifest(krate)) {
            if table.ends_with("dev-dependencies") {
                assert!(
                    name.starts_with("fx-"),
                    "{krate}: dev-dependencies stay inside the kit, not {name}"
                );
                continue;
            }
            assert!(
                may.contains(&name.as_str()),
                "{krate} must not depend on {name} (allowed: {may:?})"
            );
            if name.starts_with("windows") {
                assert!(
                    line.contains("workspace = true"),
                    "{krate}: `{name}` takes the version of the workspace"
                );
            }
        }
    }
}

#[test]
fn every_crate_of_the_workspace_is_in_the_table() {
    for top in ["crates", "apps"] {
        let folders = fs::read_dir(workspace().join(top));
        for entry in folders.into_iter().flatten().flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            assert!(
                ALLOWED.iter().any(|(k, _)| *k == name),
                "{top}/{name} is not in the table of allowed dependencies"
            );
        }
    }
}

fn before_the_tests_module(text: &str) -> &str {
    let mut from = 0;
    while let Some(found) = text[from..].find("#[cfg(test)]") {
        let at = from + found;
        if text[at + 12..].trim_start().starts_with("mod tests {") {
            return &text[..at];
        }
        from = at + 1;
    }
    text
}

#[test]
fn no_source_file_is_too_big() {
    let too_big: Vec<String> = product_files()
        .iter()
        .filter_map(|(path, text)| {
            let (counted, limit) = if path.ends_with("/tests.rs") {
                (text.as_str(), 1000)
            } else {
                (before_the_tests_module(text), 400)
            };
            let lines = counted.lines().filter(|l| !l.trim().is_empty()).count();
            (lines > limit).then(|| format!("{path}: {lines} lines (limit {limit})"))
        })
        .collect();
    assert!(too_big.is_empty(), "split these files:\n{too_big:#?}");
}

/// Lines of code (comments cut) that hold any of `needles`.
fn offenders(files: &[(String, String)], needles: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    for (path, text) in files {
        for (number, line) in text.lines().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            if needles.iter().any(|n| code.contains(n)) {
                found.push(format!("{path}:{}", number + 1));
            }
        }
    }
    found
}

#[test]
fn nothing_prints() {
    // The gallery is a command line tool: what it says goes through `say.rs`.
    let mut files = product_files();
    // A build script talks to cargo by printing.
    files.retain(|(p, _)| p != "apps/fx-gallery/src/say.rs" && p != "apps/fx-gallery/build.rs");
    let found = offenders(&files, &["println!(", "eprintln!(", "print!(", "eprint!("]);
    assert!(found.is_empty(), "do not print:\n{found:#?}");
}

#[test]
fn windows_and_unsafe_live_only_in_the_painter() {
    let mut all = rust_files();
    all.retain(|(path, _)| {
        !path.starts_with("crates/fx-paint-win/") && !path.ends_with("tests/architecture.rs")
    });
    let needles = [
        "unsafe {",
        "unsafe fn",
        "unsafe impl",
        "unsafe extern",
        "use windows::",
    ];
    let found = offenders(&all, &needles);
    assert!(found.is_empty(), "only fx-paint-win:\n{found:#?}");
}

/// The names of the apps built on the kit. Split so this file does not name them itself.
fn app_names() -> [String; 4] {
    ["lumin", "dict", "imper", "spectr"].map(|stem| format!("{stem}ifex"))
}

#[test]
fn the_kit_knows_no_app() {
    let mut all = Vec::new();
    files(&workspace().join("crates"), &mut all);
    let names = app_names();
    let found: Vec<String> = all
        .iter()
        .filter(|p| p.extension().is_none_or(|e| e != "ttf" && e != "png"))
        .filter(|p| {
            let text = String::from_utf8_lossy(&fs::read(p).unwrap()).to_lowercase();
            names.iter().any(|n| text.contains(n))
        })
        .map(|p| shown(p))
        .collect();
    assert!(
        found.is_empty(),
        "no file under crates/ names an app: {found:#?}"
    );
}

#[test]
fn only_the_logo_draws_polygons() {
    let production: Vec<(String, String)> = product_files()
        .iter()
        .filter(|(p, _)| {
            p != "crates/fx-arena/src/logo.rs"
                && !p.starts_with("crates/fx-draw/")
                && !p.starts_with("crates/fx-paint-win/")
        })
        .map(|(p, t)| (p.clone(), before_the_tests_module(t).to_string()))
        .collect();
    let found = offenders(&production, &[".shape(", ".shape_from("]);
    assert!(found.is_empty(), "polygons are for the brand:\n{found:#?}");
}

#[test]
fn only_the_record_icon_draws_a_disc() {
    // Apps with their own painter rely on this: what the kit sends as round is the record icon.
    let production: Vec<(String, String)> = product_files()
        .iter()
        .filter(|(p, _)| {
            p != "crates/fx-arena/src/primary_action.rs"
                && !p.starts_with("crates/fx-draw/")
                && !p.starts_with("crates/fx-paint-win/")
        })
        .map(|(p, t)| (p.clone(), before_the_tests_module(t).to_string()))
        .collect();
    let found = offenders(&production, &[".disc("]);
    assert!(
        found.is_empty(),
        "only the record icon is round:\n{found:#?}"
    );
}
