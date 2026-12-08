//! A palette of one's own, from lines of `token = 0xRRGGBB`. `#` starts a comment line.

use fx_ui::draw::Rgba;
use fx_ui::tokens::Palette;

/// Changes in `palette` the tokens the text names.
pub fn apply(palette: &mut Palette, text: &str) -> Result<(), String> {
    for (number, line) in text.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let fail = |what: &str| format!("line {}: {what}", number + 1);
        let (token, value) = line.split_once('=').ok_or_else(|| fail("no `=`"))?;
        let hex = value.trim().trim_start_matches("0x").replace('_', "");
        let value = u32::from_str_radix(&hex, 16)
            .ok()
            .filter(|_| hex.len() == 6)
            .ok_or_else(|| fail("the value is not 0xRRGGBB"))?;
        if !palette.set(token.trim(), Rgba::hex(value)) {
            return Err(fail("there is no such token"));
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use fx_ui::tokens::DARK;

    #[test]
    fn a_line_changes_one_token() {
        let mut palette = DARK;
        apply(&mut palette, "# mine\naccent = 0xFF8800\n").unwrap();
        assert_eq!(palette.accent, Rgba::hex(0x00FF_8800));
        assert_eq!(palette.text, DARK.text);
    }

    #[test]
    fn a_mistake_says_its_line() {
        for bad in ["accent 1", "accent = 0xFFF", "nothing = 0x000000"] {
            let error = apply(&mut DARK.clone(), bad).unwrap_err();
            assert!(error.starts_with("line 1:"), "{bad}: {error}");
        }
    }
}
