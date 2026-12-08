//! Puts the kit's icon inside the gallery's executable (resource 1), for Explorer, the taskbar and
//! Alt+Tab. The linker takes a `.res` file as it is, and one is a few headers around the images
//! of the `.ico`, so no resource compiler or build dependency is needed.

use std::path::PathBuf;

const ICON: &str = "assets/icon.ico";
const RT_ICON: u16 = 3;
const RT_GROUP_ICON: u16 = 14;
const US_ENGLISH: u16 = 0x0409;

fn word(bytes: &[u8], at: usize) -> Option<u16> {
    Some(u16::from_le_bytes(bytes.get(at..at + 2)?.try_into().ok()?))
}

fn long(bytes: &[u8], at: usize) -> Option<usize> {
    let four = bytes.get(at..at + 4)?.try_into().ok()?;
    usize::try_from(u32::from_le_bytes(four)).ok()
}

/// One resource: its header, with a numbered type and name, and the data padded to 4 bytes.
fn entry(out: &mut Vec<u8>, kind: u16, name: u16, data: &[u8]) {
    let size = u32::try_from(data.len()).unwrap_or(0);
    out.extend_from_slice(&size.to_le_bytes());
    out.extend_from_slice(&32_u32.to_le_bytes());
    for part in [0xFFFF, kind, 0xFFFF, name] {
        out.extend_from_slice(&part.to_le_bytes());
    }
    out.extend_from_slice(&0_u32.to_le_bytes());
    out.extend_from_slice(&0x1030_u16.to_le_bytes());
    out.extend_from_slice(&US_ENGLISH.to_le_bytes());
    out.extend_from_slice(&[0; 8]);
    out.extend_from_slice(data);
    out.resize(out.len().next_multiple_of(4), 0);
}

/// The `.res` with every image of the icon and the group that lists them.
fn resources(ico: &[u8]) -> Option<Vec<u8>> {
    let count = word(ico, 4)?;
    // A `.res` begins with an empty entry.
    let mut out = vec![0, 0, 0, 0, 32, 0, 0, 0, 0xFF, 0xFF, 0, 0, 0xFF, 0xFF, 0, 0];
    out.resize(32, 0);
    let mut group = ico.get(..6)?.to_vec();
    for i in 0..count {
        let at = 6 + 16 * usize::from(i);
        let (size, offset) = (long(ico, at + 8)?, long(ico, at + 12)?);
        entry(&mut out, RT_ICON, i + 1, ico.get(offset..offset + size)?);
        // In the group each image has the same 12 bytes and its number instead of the offset.
        group.extend_from_slice(ico.get(at..at + 12)?);
        group.extend_from_slice(&(i + 1).to_le_bytes());
    }
    entry(&mut out, RT_GROUP_ICON, 1, &group);
    Some(out)
}

fn main() -> Result<(), String> {
    println!("cargo:rerun-if-changed={ICON}");
    println!("cargo:rerun-if-changed=build.rs");
    if std::env::var("CARGO_CFG_TARGET_ENV").as_deref() != Ok("msvc") {
        return Ok(());
    }
    let ico = std::fs::read(ICON).map_err(|e| format!("{ICON}: {e}"))?;
    let res = resources(&ico).ok_or_else(|| format!("{ICON} is not a valid icon"))?;
    let folder = std::env::var_os("OUT_DIR").ok_or("OUT_DIR is not set")?;
    let path = PathBuf::from(folder).join("icon.res");
    std::fs::write(&path, res).map_err(|e| e.to_string())?;
    println!("cargo:rustc-link-arg-bins={}", path.display());
    Ok(())
}
