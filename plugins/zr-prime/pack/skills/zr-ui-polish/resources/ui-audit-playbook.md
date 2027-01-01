# ZR UI Polish Playbook

Reference patterns, token blueprints, and zero-dependency Python 3 stdlib verification scripts supporting `zr-ui-polish`. Every script runs on macOS, Linux, Windows, and Android ARM64 without npm packages or Docker.

## 1. Visual Defect Taxonomy (18 Patterns)

Use these concrete fixes when triaging rendered UIs.

### 1.1 Nested Bordered Cards
- **Symptom:** Cards placed inside bordered panels create dense box soup and flatten visual priority.
- **Before:**
  ```css
  .panel { border: 1px solid #2b2f45; padding: 16px; border-radius: 12px; }
  .panel .item { border: 1px solid #2b2f45; padding: 16px; border-radius: 12px; }
  ```
- **After:** Keep one outer surface and separate inner items with spacing or a single bottom divider.
  ```css
  .panel { background: var(--surface-1); border: 1px solid var(--border-subtle); border-radius: 12px; }
  .panel .item { padding: 16px 20px; border-bottom: 1px solid var(--border-subtle); }
  .panel .item:last-child { border-bottom: 0; }
  ```

### 1.2 Low-Contrast Muted Labels
- **Symptom:** Secondary dark-mode text uses faint grey (`#5a6078` on `#0e0f16` gives ~`3.0:1`), failing WCAG AA.
- **Before:** `color: #5a6078;`
- **After:** Raise luminance until normal text hits `>= 4.5:1`.
  ```css
  color: #a6aec4; /* ~8.5:1 on #0e0f16 */
  ```

### 1.3 Decorative Gradient Behind Body Copy
- **Symptom:** Multi-stop bright gradients under paragraphs reduce legibility and create uneven contrast across lines.
- **Before:** `background: linear-gradient(135deg, #6d28d9, #06b6d4); color: #e2e8f0;`
- **After:** Place long copy on a solid neutral surface; confine gradients to small accents or subtle non-text borders.
  ```css
  background: var(--surface-1);
  color: var(--text-primary);
  ```

### 1.4 Competing Primary Accent Buttons
- **Symptom:** Every button on a row uses a saturated solid fill, hiding the primary action.
- **Before:** Three adjacent buttons all styled with solid accent backgrounds.
- **After:** Reserve the solid accent for one primary action; use outlined or quiet text styles for secondary actions.
  ```css
  .btn-primary { background: var(--accent); color: var(--accent-fg); }
  .btn-secondary { background: transparent; color: var(--text-primary); border: 1px solid var(--border-strong); }
  ```

### 1.5 Off-Grid Arbitrary Spacing
- **Symptom:** Margins like `7px`, `13px`, `19px`, and `27px` break rhythm and misalign neighboring cards.
- **Before:** `padding: 13px 19px; gap: 11px;`
- **After:** Snap spacing to the `4px` scale (`4, 8, 12, 16, 20, 24, 32, 48, 64px`).
  ```css
  padding: 12px 20px;
  gap: 12px;
  ```

### 1.6 Sub-44px Mobile Touch Targets
- **Symptom:** Compact icon buttons (`24x24px` or `28x28px`) cause mis-taps on phones.
- **Before:** `.icon-btn { width: 28px; height: 28px; padding: 0; }`
- **After:** Expand hit area to at least `44x44px` while keeping the inner SVG at `20px`.
  ```css
  .icon-btn {
    min-width: 44px;
    min-height: 44px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  ```

### 1.7 Fixed Pixel Width Causing Horizontal Overflow
- **Symptom:** Elements with `width: 420px` push past `360px` or `390px` mobile viewports.
- **Before:** `.card { width: 420px; }`
- **After:** Fluid width with max bound and `min-width: 0` inside flex/grid parents.
  ```css
  .card { width: 100%; max-width: 420px; min-width: 0; }
  ```

### 1.8 Unconstrained Long Prose Width
- **Symptom:** Paragraphs span `1200px` wide on desktop, making line tracking tiring.
- **Before:** `.article p { max-width: none; }`
- **After:** Cap reading measure between `55ch` and `72ch`.
  ```css
  .article p { max-width: 65ch; line-height: 1.55; }
  ```

### 1.9 Cramped Body Line-Height or Loose Display Leading
- **Symptom:** Body copy sits at `line-height: 1.15` while large hero headings float apart at `1.6`.
- **Before:** `body { line-height: 1.15; } h1 { line-height: 1.6; }`
- **After:** Invert the ratio: tight display leading, generous body leading.
  ```css
  body { font-size: 16px; line-height: 1.55; }
  h1 { font-size: clamp(1.75rem, 4vw, 2.75rem); line-height: 1.15; letter-spacing: -0.02em; }
  ```

### 1.10 Jittering Numeric Columns
- **Symptom:** Timers, counters, and tables shift horizontally as digits change width.
- **Before:** `.metric { font-variant-numeric: normal; }`
- **After:** `.metric { font-variant-numeric: tabular-nums; }`

### 1.11 Missing Focus Indicator
- **Symptom:** Keyboard users cannot tell which control is active because `outline: none` removed focus styling.
- **Before:** `button:focus { outline: none; }`
- **After:** Preserve clear contrast rings on keyboard navigation only.
  ```css
  :focus { outline: none; }
  :focus-visible { outline: 2px solid var(--accent-focus); outline-offset: 2px; }
  ```

### 1.12 Hover-Only Actions on Touch Devices
- **Symptom:** Edit/delete controls remain `opacity: 0` until mouse hover, hiding them completely on phones.
- **Before:** `.row-actions { opacity: 0; } .row:hover .row-actions { opacity: 1; }`
- **After:** Show actions by default on coarse pointers and reveal on hover/focus-within on desktop.
  ```css
  @media (hover: hover) and (pointer: fine) {
    .row-actions { opacity: 0; }
    .row:hover .row-actions,
    .row:focus-within .row-actions { opacity: 1; }
  }
  ```

### 1.13 Unaligned Icon and Label Baselines
- **Symptom:** Inline icons sit `2px` too high or low next to button text.
- **Before:** `.btn svg { vertical-align: baseline; margin-right: 6px; }`
- **After:** Use flex centering with `gap` and `flex-shrink: 0`.
  ```css
  .btn { display: inline-flex; align-items: center; gap: 8px; }
  .btn svg { width: 18px; height: 18px; flex-shrink: 0; }
  ```

### 1.14 Flex Children Refusing to Wrap or Ellipsize
- **Symptom:** Long URLs, hashes, or Indonesian words blow out flex rows past screen edges.
- **Before:** `.meta { display: flex; } .meta-val { white-space: nowrap; }`
- **After:** Allow flex children to shrink and wrap safely.
  ```css
  .meta { display: flex; flex-wrap: wrap; gap: 8px; }
  .meta-val { min-width: 0; overflow-wrap: anywhere; }
  ```

### 1.15 Idle Pulsing or Bouncing Distractions
- **Symptom:** Continuous CSS pulse/bounce animations pull attention away from content and ignore motion preferences.
- **Before:** `.badge { animation: pulse 1.2s infinite; }`
- **After:** Reserve motion for user-initiated transitions (`150ms` to `250ms`) and respect reduced motion.
  ```css
  .btn { transition: background-color 160ms ease-out, border-color 160ms ease-out; }
  @media (prefers-reduced-motion: reduce) {
    *, *::before, *::after {
      animation-duration: 0.01ms !important;
      transition-duration: 0.01ms !important;
      scroll-behavior: auto !important;
    }
  }
  ```

### 1.16 Card Walls With Identical Visual Weight
- **Symptom:** Twelve identical bordered cards stack with no focal entry point or grouping.
- **Before:** Repeating the same 3-column grid for primary actions, secondary features, and footnotes.
- **After:** Feature 1 to 3 primary items, present secondary catalogs as compact aligned rows, and keep footnotes plain.

### 1.17 Missing Empty, Loading, and Error States
- **Symptom:** Blank white/dark box appears while fetching data or when search yields zero matches.
- **After:** Provide concise state copy plus one clear recovery action (for example `Reset filter` or `Retry`).

### 1.18 Blocked Pinch-Zoom or Ignored Safe Areas
- **Symptom:** Mobile viewport tag locks zoom or fixed bottom bars collide with gesture navigation indicators.
- **Before:** `<meta name="viewport" content="width=device-width, initial-scale=1, user-scalable=no">`
- **After:**
  ```html
  <meta name="viewport" content="width=device-width, initial-scale=1, viewport-fit=cover">
  ```
  ```css
  .bottom-bar { padding-bottom: max(12px, env(safe-area-inset-bottom)); }
  ```

## 2. 4px Spacing and Neutral Token Blueprint

Copy and tune these tokens to match project brand colors while keeping text contrast passing:

```css
:root {
  /* 4px spacing scale */
  --space-1: 4px;
  --space-2: 8px;
  --space-3: 12px;
  --space-4: 16px;
  --space-5: 20px;
  --space-6: 24px;
  --space-8: 32px;
  --space-12: 48px;
  --space-16: 64px;

  /* Dark neutral ramp */
  --surface-0: #0e0f16;
  --surface-1: #161824;
  --surface-2: #1f2233;
  --border-subtle: #2a2f45;
  --border-strong: #4b5270;

  /* Three WCAG AA text tiers on #0e0f16 */
  --text-primary: #f3f4f8;
  --text-secondary: #c5cbe0;
  --text-muted: #9aa3bd;

  /* Single primary accent */
  --accent: #7c3aed;
  --accent-fg: #ffffff;
  --accent-focus: #a78bfa;
}

@media (prefers-color-scheme: light) {
  :root {
    --surface-0: #f6f7fb;
    --surface-1: #ffffff;
    --surface-2: #eef0f6;
    --border-subtle: #d8dce8;
    --border-strong: #7d859c;

    --text-primary: #11131f;
    --text-secondary: #343a52;
    --text-muted: #565d75;

    --accent: #6d28d9;
    --accent-fg: #ffffff;
    --accent-focus: #5b21b6;
  }
}
```

### Standalone Python 3 Stdlib WCAG AA Contrast Checker

```python
#!/usr/bin/env python3
"""Check WCAG 2.1 contrast ratios using Python 3 stdlib only."""
import sys


def _channel_luminance(value: int) -> float:
    srgb = value / 255.0
    if srgb <= 0.03928:
        return srgb / 12.92
    return ((srgb + 0.055) / 1.055) ** 2.4


def relative_luminance(hex_color: str) -> float:
    raw = hex_color.strip().lstrip("#")
    if len(raw) == 3:
        raw = "".join(ch * 2 for ch in raw)
    if len(raw) != 6:
        raise ValueError(f"Expected #RGB or #RRGGBB hex color, got: {hex_color!r}")
    r = _channel_luminance(int(raw[0:2], 16))
    g = _channel_luminance(int(raw[2:4], 16))
    b = _channel_luminance(int(raw[4:6], 16))
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast_ratio(fg: str, bg: str) -> float:
    l1 = relative_luminance(fg)
    l2 = relative_luminance(bg)
    lighter, darker = max(l1, l2), min(l1, l2)
    return (lighter + 0.05) / (darker + 0.05)


def check_pair(name: str, fg: str, bg: str, min_ratio: float = 4.5) -> bool:
    ratio = contrast_ratio(fg, bg)
    passed = ratio >= min_ratio
    status = "PASS" if passed else "FAIL"
    print(f"[{status}] {name}: {fg} on {bg} = {ratio:.2f}:1 (min {min_ratio:.1f}:1)")
    return passed


if __name__ == "__main__":
    pairs = [
        ("dark primary", "#f3f4f8", "#0e0f16", 4.5),
        ("dark secondary", "#c5cbe0", "#0e0f16", 4.5),
        ("dark muted", "#9aa3bd", "#0e0f16", 4.5),
        ("dark accent btn", "#ffffff", "#7c3aed", 4.5),
        ("light primary", "#11131f", "#ffffff", 4.5),
        ("light muted", "#565d75", "#ffffff", 4.5),
    ]
    ok = all(check_pair(*p) for p in pairs)
    sys.exit(0 if ok else 1)
```

## 3. Localization, Long Strings, and RTL Guide

Translate physical CSS properties to logical properties so Arabic, Hebrew, and Persian layouts mirror cleanly without duplicate stylesheets:

| Physical property | Logical replacement |
| :--- | :--- |
| `margin-left` / `margin-right` | `margin-inline-start` / `margin-inline-end` |
| `padding-left` / `padding-right` | `padding-inline-start` / `padding-inline-end` |
| `border-left` / `border-right` | `border-inline-start` / `border-inline-end` |
| `left` / `right` | `inset-inline-start` / `inset-inline-end` |
| `text-align: left` / `right` | `text-align: start` / `end` |

Extra checks for multilingual UIs (for example English vs Indonesian):
- Indonesian labels often run 15% to 30% longer than English equivalents. Test buttons and tabs with the longest translation rather than short placeholder text.
- Avoid fixed heights (`height: 36px`) on buttons or badges that may wrap to 2 lines; use `min-height: 44px; padding-block: 10px;`.
- Inside flex/grid rows containing user text, add `min-width: 0` on the text wrapper so truncation or wrapping fires cleanly.

## 4. Headless Chromium Visual & DOM Audit Harness

Run this zero-dependency script against any static folder to capture desktop (`1280x900`) and mobile (`390x844`) PNGs and inspect real rendered overflow without relying on external servers:

```python
#!/usr/bin/env python3
"""Serve a static folder on 127.0.0.1:0 and capture desktop/mobile screenshots."""
import http.server
import pathlib
import shutil
import subprocess
import sys
import threading


def find_chromium() -> str:
    for candidate in ("chromium-browser", "chromium", "google-chrome"):
        found = shutil.which(candidate)
        if found:
            return found
    raise FileNotFoundError("No Chromium/Chrome binary found in PATH")


def capture(url: str, out_png: pathlib.Path, width: int, height: int) -> None:
    chrome = find_chromium()
    cmd = [
        chrome,
        "--headless",
        "--no-sandbox",
        "--disable-gpu",
        "--disable-dev-shm-usage",
        f"--window-size={width},{height}",
        "--hide-scrollbars",
        f"--screenshot={out_png}",
        url,
    ]
    subprocess.run(cmd, check=True, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)


def serve_and_capture(doc_root: pathlib.Path, out_dir: pathlib.Path, rel_path: str = "index.html") -> None:
    out_dir.mkdir(parents=True, exist_ok=True)

    class QuietHandler(http.server.SimpleHTTPRequestHandler):
        def __init__(self, *args, **kwargs):
            super().__init__(*args, directory=str(doc_root), **kwargs)

        def log_message(self, format, *args):
            pass

    server = http.server.ThreadingHTTPServer(("127.0.0.1", 0), QuietHandler)
    port = server.server_address[1]
    thread = threading.Thread(target=server.serve_forever, daemon=True)
    thread.start()
    try:
        url = f"http://127.0.0.1:{port}/{rel_path}"
        capture(url, out_dir / "ui-desktop-1280x900.png", 1280, 900)
        capture(url, out_dir / "ui-mobile-390x844.png", 390, 844)
        print(f"CAPTURED: {out_dir / 'ui-desktop-1280x900.png'}")
        print(f"CAPTURED: {out_dir / 'ui-mobile-390x844.png'}")
    finally:
        server.shutdown()
        server.server_close()
        thread.join(timeout=2)


if __name__ == "__main__":
    if len(sys.argv) < 3:
        print("Usage: audit_capture.py <doc_root> <out_dir> [rel_path]", file=sys.stderr)
        sys.exit(2)
    rel = sys.argv[3] if len(sys.argv) > 3 else "index.html"
    serve_and_capture(pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2]), rel)
```

When verifying interactive DOM metrics (`scrollWidth <= clientWidth` and tap-target bounds), inject a temporary assertion inside a scratch copy or run Playwright / CDP `Runtime.evaluate` against the same `http://127.0.0.1:<port>/` URL, then remove the scratch directory after inspecting the screenshots.
