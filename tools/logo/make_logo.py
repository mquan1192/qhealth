#!/usr/bin/env python3
"""Draw the QHealth logo: a gold magnifier Q over a green medical cross with a silver rim.

Same family as the QLaw and QStock logos: 128 frame, ring, Q tail, QHome gold and silver, rounded
tile with a gold border. Standard library only. From the repository root:

    python3 tools/logo/make_logo.py <out>     # SVG files into <out>, favicon.svg also into web/static/
    node tools/logo/render_png.js <out>       # PNG files from those SVG files (needs Playwright)

The set handed to qhome-network (logo/health/) comes from here; names follow its logo/README.md.
"""
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]

GOLD = [(0, "#FFF1B8"), (0.35, "#F6C552"), (0.7, "#D4952A"), (1, "#8F520C")]
TAIL = [(0, "#FFF1B8"), (0.45, "#F6C552"), (1, "#8F520C")]
SILVER = [(0, "#FFFFFF"), (0.35, "#E8EDF3"), (0.7, "#B8C3D0"), (1, "#7C889A")]
JADE = [(0, "#B9FFE0"), (0.4, "#3FDDA0"), (1, "#0E8F62")]  # the green of QStock
TILE = [(0, "#2A62C6"), (0.55, "#052F7E"), (1, "#021435")]  # blue, QHealth's share of the QHome palette

X, Y, R = 65.28, 61.44, 51.2  # ring centre and outer radius, as in QStock

TAIL_PATH = ("M94.65 101.62L97.29 104.76L98.16 106.04L103.91 114.24A4.35 4.35 0 0 0 110.58 108.65"
             "L103.49 101.56L102.39 100.48L99.75 97.35Z")


def gradient(name, colours, x1, y1, x2, y2):
    s = "".join(f'<stop offset="{o}" stop-color="{c}"/>' for o, c in colours)
    return (f'<linearGradient id="qh-{name}" gradientUnits="userSpaceOnUse" x1="{x1}" y1="{y1}" '
            f'x2="{x2}" y2="{y2}">{s}</linearGradient>')


def cross(arm, half, r):
    """Cross centred on the origin: arms reach `arm`, are 2 * `half` wide, outer corners rounded by `r`."""
    a, h = arm, half
    side = a - h  # from an outer corner to the inner corner
    return (f"M{-h} {-a + r}a{r} {r} 0 0 1 {r} {-r}H{h - r}a{r} {r} 0 0 1 {r} {r}v{side - r}h{side - r}"
            f"a{r} {r} 0 0 1 {r} {r}V{h - r}a{r} {r} 0 0 1 {-r} {r}h{r - side}v{side - r}"
            f"a{r} {r} 0 0 1 {-r} {r}H{r - h}a{r} {r} 0 0 1 {-r} {-r}v{r - side}h{r - side}"
            f"a{r} {r} 0 0 1 {-r} {-r}V{r - h}a{r} {r} 0 0 1 {r} {-r}h{side - r}Z")


def symbol(small):
    if small:
        return f'<path d="{cross(31, 11.5, 4)}" fill="url(#qh-ngoc)"/>'
    return (f'<path d="{cross(31, 12, 5)}" fill="url(#qh-bac)"/>'
            f'<path d="{cross(28.6, 9.6, 3.2)}" fill="url(#qh-ngoc)"/>')


def logo(small=False, bleed=0):
    """small: 16-48 px, no silver rim, thicker ring. bleed: full square background, drawing at this scale."""
    width = 7.2 if small else 4.61
    r = R - width / 2
    ring = f'<circle cx="{X}" cy="{Y}" r="{r:.2f}" fill="none" stroke'
    defs = (
        gradient("vang", GOLD, 14.08, 10.24, 116.48, 112.64) + gradient("duoi", TAIL, 97.2, 99.48, 110.04, 114.78)
        + gradient("vien", GOLD, 0, 0, 128, 128) + gradient("nen", TILE, 0, 0, 128, 128)
        + gradient("bac", SILVER, -24, -24, 24, 24) + gradient("ngoc", JADE, -26, -26, 26, 26)
        + '<radialGradient id="qh-kinh" gradientUnits="userSpaceOnUse" cx="49.92" cy="43.52" r="61.44">'
        '<stop offset="0" stop-color="#fff" stop-opacity=".16"/><stop offset=".6" stop-color="#fff" '
        'stop-opacity=".05"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>'
        '<linearGradient id="qh-sang" gradientUnits="userSpaceOnUse" x1="14" y1="10" x2="91" y2="87">'
        '<stop offset="0" stop-color="#fff"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>'
        '<filter id="qh-do" x="-20%" y="-20%" width="140%" height="140%"><feDropShadow dx="0" dy="1.54" '
        'stdDeviation="1.69" flood-color="#000" flood-opacity=".45"/></filter>'
    )
    if bleed:
        tile = '<rect width="128" height="128" fill="url(#qh-nen)"/>'
    else:
        v = 2.4 if small else 1.28
        tile = (f'<rect x="{v / 2}" y="{v / 2}" width="{128 - v}" height="{128 - v}" rx="{28.8 - v / 2:.2f}" '
               f'fill="url(#qh-nen)" stroke="url(#qh-vien)" stroke-width="{v}"/>')
    shapes = [f'<circle cx="{X}" cy="{Y}" r="{R - width:.2f}" fill="url(#qh-kinh)"/>',
            f'<g transform="translate({X} {Y})">{symbol(small)}</g>']
    if not small:
        shapes.append('<path d="M25.87 50.14A41 41 0 0 1 49.92 23.42" fill="none" stroke="#fff" '
                    'stroke-opacity=".5" stroke-width="2.2" stroke-linecap="round"/>')
    tail_edge = ' stroke="url(#qh-duoi)" stroke-width="3" stroke-linejoin="round"' if small else ""
    shapes.append(f'<path d="{TAIL_PATH}" fill="url(#qh-duoi)"{tail_edge}/>')
    shapes.append(f'{ring}="url(#qh-vang)" stroke-width="{width}"/>')
    if not small:
        shapes.append(f'<circle cx="{X}" cy="{Y}" r="{R - 0.5:.2f}" fill="none" stroke="url(#qh-sang)" '
                    'stroke-opacity=".8" stroke-width="1"/>')
    body = f'<g filter="url(#qh-do)">{"".join(shapes)}</g>'
    if bleed:
        body = f'<g transform="translate(64 64) scale({bleed}) translate(-64 -64)">{body}</g>'
    return ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 128 128" role="img" aria-label="QHealth">'
            f"<title>QHealth</title><defs>{defs}</defs>{tile}{body}</svg>\n")


def main():
    if len(sys.argv) != 2:
        sys.exit("usage: make_logo.py <out>")
    out = pathlib.Path(sys.argv[1])
    out.mkdir(parents=True, exist_ok=True)
    files = {
        out / "icon.svg": logo(),
        out / "favicon.svg": logo(small=True),
        out / "apple-touch-icon.svg": logo(bleed=0.92),
        out / "icon-maskable.svg": logo(bleed=0.74),
        ROOT / "web" / "static" / "favicon.svg": logo(small=True),
    }
    for path, text in files.items():
        path.write_text(text, encoding="utf-8")
        print("wrote", path)


main()
