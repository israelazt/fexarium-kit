//! A test helper: colours live in the tokens and nowhere else.
//!
//! An app calls [`only_tokens_in`] from its own architecture test.

use std::fs;
use std::path::Path;

/// Every line under `dir` that writes a colour of its own, as `file:line`. Files whose name is
/// in `allowed_files` are skipped, and so is everything after `#[cfg(test)] mod tests`.
pub fn only_tokens_in(dir: &Path, allowed_files: &[&str]) -> Vec<String> {
    let mut found = Vec::new();
    visit(dir, allowed_files, &mut found);
    found.sort();
    found
}

fn visit(dir: &Path, allowed: &[&str], found: &mut Vec<String>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().into_owned();
        if path.is_dir() {
            visit(&path, allowed, found);
        } else if name.ends_with(".rs") && name != "tests.rs" && !allowed.contains(&name.as_str()) {
            let text = fs::read_to_string(&path).unwrap_or_default();
            let production = text.split("#[cfg(test)]\nmod tests {").next().unwrap_or("");
            for (number, line) in production.replace('\r', "").lines().enumerate() {
                if writes_a_colour(line.split("//").next().unwrap_or("")) {
                    found.push(format!("{}:{}", path.display(), number + 1));
                }
            }
        }
    }
}

/// `Rgba::hex(`, an `Rgba` literal, or a bare `0xRRGGBB`.
fn writes_a_colour(code: &str) -> bool {
    code.contains("Rgba::hex(")
        || code.contains("Rgba {")
        || code.split("0x").skip(1).any(|rest| {
            let digits = rest
                .chars()
                .take_while(|c| c.is_ascii_hexdigit() || *c == '_')
                .filter(|c| *c != '_')
                .count();
            digits == 6
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_loose_colour_is_reported_and_allowed_files_are_not() {
        let dir = std::env::temp_dir().join(format!("fx-guard-{}", std::process::id()));
        fs::create_dir_all(dir.join("inner")).unwrap();
        fs::write(dir.join("palette.rs"), "const A: u32 = 0x112233;\n").unwrap();
        fs::write(
            dir.join("inner/view.rs"),
            "// 0x112233 in a comment\nconst B: u32 = 0x00E5A8;\nconst C: u16 = 0x1F;\n",
        )
        .unwrap();
        let found = only_tokens_in(&dir, &["palette.rs"]);
        fs::remove_dir_all(&dir).unwrap();
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].ends_with("view.rs:2"));
    }
}
