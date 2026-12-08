r"""Cuts fonts down to what is drawn. Needs fontTools (`pip install fonttools`).

    python tools/subset_fonts.py mono
        Cuts Iosevka Charon Mono (Latin, arrows, box drawing) into fx-assets.

    python tools/subset_fonts.py icons --out path/to/lucide.ttf [--icons-from path/to/icons.rs ...]
        Cuts Lucide to the icons of the kit (`KIT_ICONS`) plus every `\u{eXXX}` written in the
        given sources of an app.
"""

import argparse
import re
import sys
from pathlib import Path

from fontTools import subset

ROOT = Path(__file__).resolve().parent.parent
ASSETS = ROOT / "crates" / "fx-assets"
FONTS = ASSETS / "assets" / "fonts"
FULL = FONTS / "full"

MONO_RANGES = [
    (0x0020, 0x007E),  # Basic Latin
    (0x00A0, 0x00FF),  # Latin-1 Supplement
    (0x2010, 0x2027),  # Dashes, quotes, bullets, ellipsis
    (0x2190, 0x21FF),  # Arrows
    (0x2500, 0x259F),  # Box drawing and blocks
]
ICON = re.compile(r"\\u\{(e[0-9a-fA-F]{3})\}")


def cut(source: Path, target: Path, unicodes: set[int], features: list[str]) -> None:
    options = subset.Options()
    options.layout_features = features
    options.hinting = True  # without it the pixels of the glyphs change
    options.glyph_names = False
    options.notdef_outline = True
    options.name_IDs = ["*"]
    options.legacy_kern = False
    font = subset.load_font(str(source), options)
    subsetter = subset.Subsetter(options)
    subsetter.populate(unicodes=sorted(unicodes))
    subsetter.subset(font)
    target.parent.mkdir(parents=True, exist_ok=True)
    subset.save_font(font, str(target), options)
    font.close()
    print(f"{target.name}: {source.stat().st_size} -> {target.stat().st_size} bytes")


def icons_in(source: Path) -> set[int]:
    return {int(m, 16) for m in ICON.findall(source.read_text(encoding="utf-8"))}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    commands.add_parser("mono")
    icons = commands.add_parser("icons")
    icons.add_argument("--out", type=Path, required=True)
    icons.add_argument("--icons-from", type=Path, nargs="*", default=[])
    args = parser.parse_args()

    if args.command == "mono":
        wanted = {c for first, last in MONO_RANGES for c in range(first, last + 1)}
        name = "IosevkaCharonMono-Regular.ttf"
        cut(FULL / name, FONTS / name, wanted, ["ccmp", "locl", "mark", "mkmk"])
        return 0

    wanted = icons_in(ASSETS / "src" / "icons.rs")
    for source in args.icons_from:
        wanted |= icons_in(source)
    cut(FULL / "lucide.ttf", args.out, wanted, [])
    print(f"icons kept: {len(wanted)}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
