#!/usr/bin/env python3
"""Turns a logo SVG made of straight paths into a Rust `LogoArt` constant for fx-arena.

    python tools/svg_points.py logo.svg --name LOGO_FULL --stripe "#7CF5C8" > logo_full.rs

Paths whose fill is one of the --stripe colours take `Ink::Stripe`, the rest `Ink::Letter`.
Only absolute M, L, H, V and Z commands are accepted: curves and relative commands are an error,
because the painter fills polygons.
"""

import argparse
import re
import sys
import xml.etree.ElementTree as ElementTree

TOKEN = re.compile(r"[A-Za-z]|-?(?:\d+\.\d*|\.\d+|\d+)(?:[eE]-?\d+)?")


def polygons(path):
    """The polygons of a path's `d` attribute, as lists of (x, y)."""
    tokens = TOKEN.findall(path)
    found, points, command, i = [], [], None, 0
    x = y = 0.0
    while i < len(tokens):
        if tokens[i].isalpha():
            command = tokens[i]
            i += 1
            if command in "Zz":
                found.append(points)
                points, command = [], None
                continue
            if command == "M" and points:
                found.append(points)
                points = []
        if command in ("M", "L"):
            x, y = float(tokens[i]), float(tokens[i + 1])
            i += 2
            command = "L"
        elif command == "H":
            x = float(tokens[i])
            i += 1
        elif command == "V":
            y = float(tokens[i])
            i += 1
        else:
            raise ValueError(f"unsupported path command: {command!r}")
        points.append((x, y))
    found.append(points)
    return [p for p in found if len(p) >= 3]


def fills(element, inherited=None):
    """Every path of the tree with the fill that applies to it."""
    fill = element.get("fill", inherited)
    tag = element.tag.rsplit("}", 1)[-1]
    if "transform" in element.attrib:
        raise ValueError(f"<{tag}> has a transform; flatten the drawing first")
    if tag == "path":
        yield element.get("d", ""), fill
    elif tag in ("rect", "circle", "ellipse", "polygon", "line", "polyline"):
        raise ValueError(f"<{tag}> is not supported; convert it to a path")
    for child in element:
        yield from fills(child, fill)


def convert(svg, name, stripes):
    root = ElementTree.fromstring(svg)
    view = root.get("viewBox")
    if view is None:
        raise ValueError("the SVG has no viewBox")
    left, top, width, height = (float(v) for v in view.replace(",", " ").split())
    stripes = {s.lower() for s in stripes}
    lines = [
        f"pub const {name}: LogoArt = LogoArt {{",
        f"    width: {width:.3f},",
        f"    height: {height:.3f},",
        "    parts: &[",
    ]
    for path, fill in fills(root):
        ink = "Stripe" if (fill or "").lower() in stripes else "Letter"
        for polygon in polygons(path):
            points = ", ".join(f"[{x - left:.3f}, {y - top:.3f}]" for x, y in polygon)
            lines.append(f"        (&[{points}], Ink::{ink}),")
    lines += ["    ],", "};"]
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("svg")
    parser.add_argument("--name", default="LOGO")
    parser.add_argument("--stripe", action="append", default=[], help="a fill that is a stripe")
    args = parser.parse_args()
    with open(args.svg, encoding="utf-8") as file:
        svg = file.read()
    try:
        sys.stdout.write(convert(svg, args.name, args.stripe))
    except ValueError as error:
        sys.exit(f"{args.svg}: {error}")


if __name__ == "__main__":
    main()
