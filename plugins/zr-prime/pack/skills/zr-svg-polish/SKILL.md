---
name: zr-svg-polish
description: Design, refine, validate, and visually inspect clean original SVG UI icons, badges, and app or plugin logos aligned to a project design system. Enforces consistent viewBox grids, optical balance, stroke and fill discipline, SVG security hygiene, and multi-size light/dark preview verification. Use when creating or polishing SVG icons, logos, or vector UI assets.
---

# ZR SVG Polish

Create and refine crisp, lightweight, secure SVG icons and logos drawn from original geometry that match the surrounding product's visual language.

## Use this skill when

- Designing original UI icon sets tailored to an app's stroke weight, corner radii, and theme tokens
- Crafting or polishing standalone `512x512` app or plugin SVG logos and badges
- Cleaning exported SVGs to remove editor metadata, redundant `<defs>`, and excessive path decimals
- Auditing SVG security hygiene, `viewBox` consistency, duplicate IDs, and light/dark render quality

## Do not use this skill when

- Auditing page layout, spacing, CSS contrast, or mobile overflow across full screens (use `zr-ui-polish`)
- Producing photorealistic illustrations or raster photography
- Writing headlines, documentation prose, or social copy (use `zr-copywriting`)

## Core Workflow

### 1. Match the Project Design Language

Inspect existing CSS variables, border radii, surface colors, stroke weights, and target display sizes before authoring any paths. Draw original geometry from primitives and clean Bézier paths; do not copy raw paths from third-party icon packs without verifying license compatibility.

### 2. Lock Grid, Stroke, and Optical Rules

- **UI icons (`24x24` grid):** set explicit `viewBox="0 0 24 24"`, keep primary strokes inside a `20x20` live box (`2px` outer padding), use one shared `stroke-width` (`1.5`, `1.75`, or `2`) across the whole set, and keep matching `stroke-linecap` and `stroke-linejoin`. Snap straight segments to whole or half units for crisp pixel rendering at `16px` to `24px`.
- **Logos and badges (`512x512` grid):** set explicit `viewBox="0 0 512 512"`, keep the primary silhouette readable when shrunk to `24px` to `32px`, leave safe outer margins for squircle or circular masks, and prefix every `<defs>` `id` with the asset name (for example `zr_prime_bg` instead of `#grad1`) so multiple inline SVGs never collide.
- **Optical balance:** overshoot circular and triangular shapes slightly (`4%` to `6%`) beyond square bounds so perceived size matches squares. Shift asymmetric triangles (like play buttons) slightly toward their visual center of mass rather than geometric bounding-box center.

### 3. Pilot Sample First (For Icon Sets)

When designing 8 or more UI icons, draw 4 to 6 pilot icons first covering varied geometry (orthogonal box, circular outline, diagonal arrow, asymmetric shape, denser compound icon). Render them in a light/dark multi-size contact sheet (`16px`, `24px`, `32px`, `48px`), check weight parity and legibility, then produce the remaining icons with the locked rules.

### 4. Clean Markup, Theming, and Accessibility

- **Theme-safe fills/strokes:** use `fill="none" stroke="currentColor"` for outline UI icons and `fill="currentColor"` for solid UI icons so light and dark themes adapt automatically without hardcoding colors.
- **Minimal clean markup:** strip editor namespaces, comments, unused `<defs>`, invisible layers, and excessive floating-point precision (round coordinates to at most 2 decimals).
- **Accessible embedding:**
  - Decorative icon paired with visible text: add `aria-hidden="true" focusable="false"`.
  - Icon-only button or link: put `aria-label="..."` on the interactive `<button>`/`<a>` and hide the SVG from screen readers.
  - Standalone meaningful logo or vector diagram: add `role="img"` and an explicit `<title>` element.

### 5. Strict SVG Security and XML Gate

Run the pure Python 3 stdlib validator in `resources/svg-craft-playbook.md` before finishing:

- Well-formed XML with a single `<svg>` root and numeric 4-value `viewBox` (`width > 0`, `height > 0`)
- Zero duplicate `id` attributes within the file
- Zero active or dangerous tags: `<script>`, `<foreignObject>`, `<iframe>`, `<object>`, `<embed>`
- Zero inline event-handler attributes (`on*` such as `onload`, `onclick`, `onerror`)
- Zero `javascript:` or `data:text/html` URIs and zero external `http://`/`https://` resource loads inside static SVG assets

### 6. Multi-Size Light and Dark Visual Inspection

Run full Chromium contact-sheet rendering when authoring new logos, new icon sets, or major path/geometry changes. For minor attribute, `<defs>` ID, metadata, or color fixes on an already-verified SVG (especially on Android/mobile), the fast Python XML/security validator (`0` errors) plus diff review is sufficient.

Generate a contact sheet with the playbook's Python snippet and render it via headless Chromium (`--headless --no-sandbox --disable-gpu --disable-dev-shm-usage`). Inspect the rendered PNG directly:

- UI icons: `16px`, `24px`, `32px`, `48px` on `#FFFFFF`, `#F4F5F7`, `#0E0F16`, and `#181B28`
- App/plugin logos: `32px`, `64px`, `128px`, `256px` on light and dark backgrounds

Confirm zero clipped edges, even visual weight across sibling icons, sharp small-size silhouettes, and balanced contrast on both light and dark surfaces.

## Completion Checklist

- [ ] Geometry is original and matches project radii, stroke weights, and palette
- [ ] Explicit numeric `viewBox` and safe padding prevent clipping at small and large sizes
- [ ] Optical balance applied to circles, diamonds, and directional arrows
- [ ] All `<defs>` IDs are unique and prefixed to avoid inline DOM collisions
- [ ] UI icons use `currentColor` and proper `aria-hidden` / `aria-label` / `<title>` semantics
- [ ] Security validator reports 0 errors (no `<script>`, `on*`, `<foreignObject>`, unsafe URIs, or external loads)
- [ ] Visual verification matches scope (light/dark contact sheet rendered for new assets or geometry changes; XML/security validator and diff review for minor tweaks)

## Safety

- Treat untrusted SVGs as executable content if rendered directly in browsers; never skip the XML/security validator on external or user-supplied SVGs.
- Never inline external tracking pixels, remote fonts, or remote image URLs inside standalone SVG assets.
- Do not copy proprietary brand marks or unlicensed vector paths into reusable icon kits.

## Resources

- `resources/svg-craft-playbook.md` for grid/optical alignment tables, `currentColor` and framework wrapper patterns, a standalone Python 3 stdlib SVG security/quality validator, and a multi-size light/dark contact-sheet generator.
