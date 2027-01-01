# ZR SVG Polish Playbook

Grid standards, markup patterns, and zero-dependency Python 3 stdlib tools supporting `zr-svg-polish`. Everything runs natively on macOS, Linux, Windows, and Android ARM64 without external packages.

## 1. Grid and Optical Alignment Reference

### Standard ViewBox Grids

| Asset type | `viewBox` | Live area | Outer margin | Typical stroke | Typical corner radius |
| :--- | :--- | :--- | :--- | :--- | :--- |
| Compact UI icon | `0 0 16 16` | `12x12` to `14x14` | `1` to `2` | `1.25` to `1.5` | `1.5` |
| Standard UI icon | `0 0 24 24` | `20x20` | `2` | `1.5`, `1.75`, or `2` | `2` |
| Feature spot icon | `0 0 32 32` | `26x26` | `3` | `1.75` to `2` | `3` |
| App / plugin logo | `0 0 512 512` | `456x456` tile | `28` | `2` to `6` accents | `108` squircle |

### Optical Overshoot Rules (`24x24` grid)

Human eyes read equal-width circles and triangles as smaller than squares:

| Shape | Target bounding box on `24x24` | Adjustment note |
| :--- | :--- | :--- |
| Square | `18 x 18` (`x=3..21, y=3..21`) | Baseline perceived mass |
| Circle | `20 x 20` (`cx=12, cy=12, r=10` or `r=9.5`) | Overshoot ~`1px` per side |
| Diamond / rotated square | `20 x 20` tip-to-tip | Slightly taller than flat square |
| Play triangle | `16` wide, shifted `+1` toward apex side | Visual center of mass sits left of bounding box midpoint |

### Stroke-to-Radius Pairing

- Crisp technical feel: `stroke-linecap="square"`, `stroke-linejoin="miter"`, `rx="0"` to `rx="1"`.
- Balanced modern UI: `stroke-linecap="round"`, `stroke-linejoin="round"`, `rx="2"`.
- Soft friendly UI: `stroke-width="2"`, round caps/joins, `rx="3"`.

Pick one pairing per icon set and keep it identical across every icon.

## 2. Markup Hygiene, Theming, and Wrapper Patterns

### Clean Outline UI Icon (`24x24`, `currentColor`)

```svg
<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"
     fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round"
     stroke-linejoin="round" aria-hidden="true" focusable="false">
  <rect x="3" y="4" width="18" height="16" rx="2"/>
  <path d="M3 10h18"/>
  <path d="M8 15h4"/>
</svg>
```

### Clean Solid UI Icon (`24x24`, `currentColor`)

```svg
<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24"
     fill="currentColor" aria-hidden="true" focusable="false">
  <path d="M12 2.5a9.5 9.5 0 1 0 0 19 9.5 9.5 0 0 0 0-19Zm-1 13.7-3.6-3.6 1.4-1.4 2.2 2.2 4.6-4.6 1.4 1.4-6 6Z"/>
</svg>
```

### Unique Prefixed `<defs>` IDs (Logos and Badges)

When multiple SVGs are inlined in one HTML page, duplicate IDs like `#grad1` cause one logo's gradient to hijack another logo. Prefix every ID with the asset slug:

- Good: `id="zr_prime_bg"`, `id="zr_prime_ring"`, `url(#zr_prime_bg)`
- Bad: `id="a"`, `id="bg"`, `id="linearGradient1"`

### Cleanup Checklist

- Remove `inkscape:*`, `sodipodi:*`, `sketch:*`, XML prologs if unneeded, and `<metadata>` blocks.
- Delete hidden layers (`display="none"`, `opacity="0"`), unused gradients, and empty `<g>` wrappers.
- Round floating-point coordinates to `<= 2` decimals (`12.345678` -> `12.35`).
- Set explicit `width` and `height` alongside `viewBox` so layout does not jump before CSS loads.

### Accessibility Embedding Patterns

- **Icon beside text label:**
  ```html
  <button type="button">
    <svg viewBox="0 0 24 24" width="18" height="18" aria-hidden="true" focusable="false">...</svg>
    <span>Save changes</span>
  </button>
  ```
- **Icon-only button:**
  ```html
  <button type="button" aria-label="Close dialog">
    <svg viewBox="0 0 24 24" width="20" height="20" aria-hidden="true" focusable="false">...</svg>
  </button>
  ```
- **Standalone meaningful logo or diagram:**
  ```html
  <svg viewBox="0 0 512 512" width="64" height="64" role="img" aria-labelledby="app-logo-title">
    <title id="app-logo-title">App Name logo</title>
    ...
  </svg>
  ```

## 3. Standalone Python 3 Stdlib SVG Security & Quality Validator

Save as a helper or import directly to verify XML validity, `viewBox`, duplicate IDs, and security hygiene:

```python
#!/usr/bin/env python3
"""Validate SVG XML, viewBox, unique IDs, precision, and security hygiene (stdlib only)."""
import pathlib
import re
import sys
import xml.etree.ElementTree as ET

BLOCKED_TAGS = {"script", "foreignobject", "iframe", "object", "embed"}
UNSAFE_URI_RE = re.compile(r"^\s*(javascript:|vbscript:|data\s*:\s*text/html)", re.IGNORECASE)
EXTERNAL_URI_RE = re.compile(r"^\s*(https?:)?//", re.IGNORECASE)
HIGH_PRECISION_RE = re.compile(r"-?\d+\.\d{4,}")


def _local_name(tag: str) -> str:
    return tag.split("}", 1)[-1].lower() if "}" in tag else tag.lower()


def validate_svg(svg_text: str, label: str = "<svg>") -> tuple[list[str], list[str]]:
    errors: list[str] = []
    warnings: list[str] = []

    try:
        root = ET.fromstring(svg_text)
    except ET.ParseError as exc:
        return [f"{label}: invalid XML ({exc})"], warnings

    if _local_name(root.tag) != "svg":
        errors.append(f"{label}: root element must be <svg>, found <{_local_name(root.tag)}>")
        return errors, warnings

    viewbox = root.attrib.get("viewBox", "").strip()
    if not viewbox:
        errors.append(f"{label}: missing viewBox attribute")
    else:
        parts = re.split(r"[\s,]+", viewbox)
        if len(parts) != 4:
            errors.append(f"{label}: viewBox must have 4 numbers, got {viewbox!r}")
        else:
            try:
                _x, _y, w, h = (float(p) for p in parts)
                if w <= 0 or h <= 0:
                    errors.append(f"{label}: viewBox width and height must be > 0, got {viewbox!r}")
            except ValueError:
                errors.append(f"{label}: viewBox contains non-numeric values: {viewbox!r}")

    seen_ids: set[str] = set()
    high_precision_hits = 0

    for elem in root.iter():
        tag = _local_name(elem.tag)
        if tag in BLOCKED_TAGS:
            errors.append(f"{label}: blocked tag <{tag}>")

        for raw_attr, raw_val in elem.attrib.items():
            attr = _local_name(raw_attr)
            val = raw_val.strip()

            if attr.startswith("on"):
                errors.append(f"{label}: blocked event handler attribute {raw_attr!r} on <{tag}>")

            if attr == "id":
                if val in seen_ids:
                    errors.append(f"{label}: duplicate id={val!r}")
                else:
                    seen_ids.add(val)

            if attr in {"href", "src"} or "url(" in val.lower():
                if UNSAFE_URI_RE.search(val):
                    errors.append(f"{label}: blocked unsafe URI in {raw_attr!r} on <{tag}>")
                elif attr in {"href", "src"} and EXTERNAL_URI_RE.search(val):
                    errors.append(f"{label}: blocked external resource load in {raw_attr!r} on <{tag}>")
                elif "url(" in val.lower() and re.search(r"url\(\s*['\"]?\s*(https?:)?//", val, re.IGNORECASE):
                    errors.append(f"{label}: blocked external url() load in {raw_attr!r} on <{tag}>")

            if attr in {"d", "points", "transform"} and HIGH_PRECISION_RE.search(val):
                high_precision_hits += 1

    if high_precision_hits:
        warnings.append(
            f"{label}: {high_precision_hits} geometry attribute(s) contain 4+ decimal digits; round to <= 2"
        )

    return errors, warnings


def main(paths: list[str]) -> int:
    total_errors = 0
    for p in paths:
        path = pathlib.Path(p)
        errs, warns = validate_svg(path.read_text(encoding="utf-8"), label=str(path))
        for w in warns:
            print(f"[WARN] {w}")
        for e in errs:
            print(f"[FAIL] {e}")
        if not errs:
            print(f"[PASS] {path}")
        total_errors += len(errs)
    return 0 if total_errors == 0 else 1


if __name__ == "__main__":
    if len(sys.argv) < 2:
        print("Usage: validate_svg.py <file1.svg> [file2.svg ...]", file=sys.stderr)
        sys.exit(2)
    sys.exit(main(sys.argv[1:]))
```

Note: some valid logo files declare `xmlns="http://www.w3.org/2000/svg"` on `<svg>`. Because `ElementTree` strips namespace URIs into `root.tag` rather than exposing `xmlns` in `root.attrib`, the validator cleanly permits standard SVG XML namespaces while blocking `href`/`src`/`url()` external fetches.

## 4. Multi-Size Light and Dark Contact-Sheet Generator

Generate an HTML grid showing icons or logos across light (`#FFFFFF`, `#F4F5F7`) and dark (`#0E0F16`, `#181B28`) panels, then capture it with headless Chromium:

```python
#!/usr/bin/env python3
"""Build a light/dark multi-size SVG preview HTML sheet (stdlib only)."""
import html
import pathlib
import shutil
import subprocess
import sys


def build_contact_sheet(svg_paths: list[pathlib.Path], sizes: list[int], out_html: pathlib.Path) -> None:
    panels = [
        ("Light #FFFFFF", "#FFFFFF", "#11131F", "#E5E7EB"),
        ("Soft #F4F5F7", "#F4F5F7", "#11131F", "#D8DCE8"),
        ("Dark #0E0F16", "#0E0F16", "#F3F4F8", "#2A2F45"),
        ("Slate #181B28", "#181B28", "#F3F4F8", "#323850"),
    ]
    rows_html: list[str] = []
    for svg_path in svg_paths:
        raw_svg = svg_path.read_text(encoding="utf-8")
        panel_cards: list[str] = []
        for title, bg, fg, border in panels:
            samples = "".join(
                f'<div class="sample" style="color:{fg}">'
                f'<div class="box" style="width:{sz}px;height:{sz}px">{raw_svg}</div>'
                f'<span>{sz}px</span></div>'
                for sz in sizes
            )
            panel_cards.append(
                f'<div class="panel" style="background:{bg};color:{fg};border-color:{border}">'
                f'<div class="panel-title">{html.escape(title)}</div>'
                f'<div class="samples">{samples}</div></div>'
            )
        rows_html.append(
            f'<section><h2>{html.escape(svg_path.name)}</h2>'
            f'<div class="grid">{"".join(panel_cards)}</div></section>'
        )

    doc = f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<title>SVG Contact Sheet</title>
<style>
  * {{ box-sizing: border-box; }}
  body {{ margin: 0; padding: 24px; font: 14px/1.4 system-ui, sans-serif; background: #10121a; color: #f3f4f8; }}
  h2 {{ margin: 0 0 12px; font-size: 16px; }}
  section {{ margin-bottom: 24px; }}
  .grid {{ display: grid; grid-template-columns: repeat(2, minmax(0, 1fr)); gap: 12px; }}
  .panel {{ border: 1px solid; border-radius: 12px; padding: 16px; }}
  .panel-title {{ font-size: 12px; opacity: 0.78; margin-bottom: 12px; }}
  .samples {{ display: flex; flex-wrap: wrap; align-items: flex-end; gap: 16px; }}
  .sample {{ display: flex; flex-direction: column; align-items: center; gap: 6px; font-size: 11px; }}
  .box {{ display: flex; align-items: center; justify-content: center; }}
  .box > svg {{ width: 100%; height: 100%; display: block; }}
</style>
</head>
<body>
{"".join(rows_html)}
</body>
</html>
"""
    out_html.write_text(doc, encoding="utf-8")


def render_sheet(html_path: pathlib.Path, png_path: pathlib.Path, width: int = 1040, height: int = 760) -> None:
    chrome = next((shutil.which(c) for c in ("chromium-browser", "chromium", "google-chrome") if shutil.which(c)), None)
    if not chrome:
        raise FileNotFoundError("Chromium/Chrome not found in PATH")
    subprocess.run(
        [
            chrome,
            "--headless",
            "--no-sandbox",
            "--disable-gpu",
            "--disable-dev-shm-usage",
            f"--window-size={width},{height}",
            "--hide-scrollbars",
            f"--screenshot={png_path}",
            html_path.resolve().as_uri(),
        ],
        check=True,
        stdout=subprocess.DEVNULL,
        stderr=subprocess.DEVNULL,
    )


if __name__ == "__main__":
    if len(sys.argv) < 4:
        print("Usage: svg_sheet.py <out.html> <out.png> <icon1.svg> [icon2.svg ...]", file=sys.stderr)
        sys.exit(2)
    out_html = pathlib.Path(sys.argv[1])
    out_png = pathlib.Path(sys.argv[2])
    svgs = [pathlib.Path(p) for p in sys.argv[3:]]
    build_contact_sheet(svgs, [16, 24, 32, 48, 64], out_html)
    render_sheet(out_html, out_png)
    print(f"RENDERED: {out_png}")
```

For `512x512` logos, pass `[32, 64, 128, 256]` to `build_contact_sheet` and increase viewport height if showing multiple logos. Visually inspect the generated PNG before shipping any asset.
