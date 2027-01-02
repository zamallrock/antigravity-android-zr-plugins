---
name: zr-ui-polish
description: Audit and refine web pages, dashboards, landing pages, and mobile WebView UIs to remove generic visual clutter, enforce 4px spacing discipline, WCAG AA contrast, and >= 44x44px touch targets, and verify fixes visually across desktop and mobile viewports. Use when designing, reviewing, or polishing user-facing interfaces without breaking working logic.
---

# ZR UI Polish

Refine user-facing layouts so hierarchy, contrast, spacing, and mobile ergonomics hold up on real screens without disturbing working logic.

## Use this skill when

- Building, reviewing, or polishing landing pages, web apps, dashboards, HTML/CSS/Tailwind/React/Vue/Svelte views, or Android/iOS WebView screens
- Cleaning up cluttered containers, low-contrast text, weak heading hierarchy, uneven spacing, or cramped mobile controls
- Fixing horizontal overflow, touch-target defects, missing focus indicators, or localization/RTL wrapping bugs

## Do not use this skill when

- Drawing custom SVG icon sets or standalone plugin/app logos (use `zr-svg-polish`)
- Editing READMEs, marketing prose, GitHub replies, or public posts (use `zr-copywriting`)
- Writing automated user-journey test suites or flake triage (use `zr-e2e-testing`)
- Tracing backend crashes, API errors, or TypeScript/Rust runtime defects (use `zr-debugging`, `zr-rust`, or `zr-typescript`)

## Core Principles

1. **Inspect the rendered UI proportionally:** render desktop (`1280px`) and mobile (`360px` to `390px`) previews for **Full Pass** redesigns, new pages/components, or layout geometry changes when Chromium/browser tooling is available. For minor **Surgical Polish** tweaks (copy, colors, single-token fixes) or constrained Android/mobile shells, run fast static checks (WCAG contrast script, CSS/HTML validation) instead of spawning headless Chromium unnecessarily.
2. **Three-tier triage before editing:**
   - **Full Pass:** widespread container clutter, broken hierarchy, contrast failures, or mobile overflow. Run all 7 ordered passes below.
   - **Surgical Polish:** solid base layout with localized defects. Fix only the audited findings and preserve the existing palette, typography, and structure.
   - **Keep As-Is:** clear hierarchy, passing WCAG AA contrast, and solid mobile ergonomics. State honestly that the screen works well, share at most 2 to 3 minor optional notes, and stop.
3. **Audit and 5-line Direction before major edits:** list each defect (`file:line`, category, user impact) and write a brief Direction covering:
   - Neutral surface ramp and elevation rules
   - Single primary accent reserved for key actions
   - Display, heading, body, and caption roles
   - Primary focal point per viewport
   - Explicit untouched boundary (components, brand colors, and behavior preserved)
   Pause for user confirmation on heavy rewrites unless the user already asked for direct execution.
4. **Preserve working behavior and scope:** never break JS event handlers, form `name` attributes, ARIA roles, routes, data bindings, or locked brand tokens, and never refactor unrelated screens or stable sections outside the audited target.
5. **Accessibility and mobile floor:** enforce WCAG AA contrast (`>= 4.5:1` for normal text, `>= 3:1` for large text and interactive control borders or icons), `>= 44x44px` touch targets on mobile, `scrollWidth <= clientWidth` at `360px`, `390px`, and `1280px`, clear `:focus-visible` outlines, and `prefers-reduced-motion` support.

## Ordered 7-Pass Polish Sequence

Apply changes in this exact order so later tweaks do not undo earlier layout fixes:

1. **Spacing and 4px Grid:** align margins, padding, gaps, and control heights to a `4px` scale (`4, 8, 12, 16, 24, 32, 48, 64px`). Line up icons, labels, and numeric values across rows and columns. Remove card-inside-card wrappers that add borders without grouping meaning.
2. **Color and Contrast:** use one neutral surface ramp, three readable text tiers (primary, secondary, muted), one reserved primary accent for main CTAs, and restrained semantic tones for status feedback. Remove decorative gradients placed behind body copy.
3. **Typography and Reading Rhythm:** create clear size and weight separation across display headings, section titles, body text (`15px` to `16px`, `1.45` to `1.6` line-height), and captions. Cap long prose at `55ch` to `72ch`. Enable `font-variant-numeric: tabular-nums` on counters, prices, and table columns.
4. **Layout and Responsive Geometry:** establish one clear focal point per section. Break up identical repetitive card walls with varied rhythm (lists, split panels, comparison rows). Stack and wrap cleanly down to `360px` with zero horizontal overflow, and honor mobile WebView `safe-area-inset-*` padding.
5. **Controls, States, and Ergonomics:** enforce `>= 44x44px` mobile hit areas (padding counts toward clickable area). Implement distinct hover, active, disabled, and `:focus-visible` states. Design real empty, loading, and error states instead of blank gaps.
6. **Copy and Icon Alignment:** keep button verbs, nav items, and status labels concise and action-specific (pair with `zr-copywriting` for longer prose). Size icons consistently and align them optically with adjacent text baselines (pair with `zr-svg-polish` for custom SVG work).
7. **Details, Motion, and Localization:** keep CSS transitions brief (`150ms` to `250ms` ease-out on `transform` and `opacity` only), remove idle pulsing distractions, and honor `@media (prefers-reduced-motion: reduce)`. Check wrapping with longer translated strings (for example Indonesian vs English) and support RTL layouts with CSS logical properties (`margin-inline`, `padding-inline`, `text-align: start`).

## Visual Verification Gate

Match verification weight to change scope: run full desktop/mobile Chromium captures for Full Pass redesigns or layout/responsive changes; for minor Surgical Polish tweaks (especially on Android/mobile), static WCAG contrast + HTML/CSS checks suffice.

After editing, verify rendered output before reporting completion:

- **Desktop preview:** capture at `1280x900` (inspect spacing, focal hierarchy, line lengths, alignment).
- **Mobile preview:** capture at `360x800` or `390x844` (inspect wrapping, zero horizontal clipping, comfortable tap areas).
- **DOM assertions:** confirm `document.documentElement.scrollWidth <= document.documentElement.clientWidth`, verify zero unexpected console/JS errors, and run the WCAG contrast checker in `resources/ui-audit-playbook.md` on modified color pairs.
- **Sandboxed Linux / Android Chromium flags:** pass `--headless --no-sandbox --disable-gpu --disable-dev-shm-usage`.

## Completion Checklist

- [ ] Verification matches scope (rendered desktop/mobile previews for Full Pass or layout changes; WCAG contrast and static checks for minor Surgical Polish)
- [ ] Triage level (Full Pass, Surgical Polish, or Keep As-Is) matches actual defect severity
- [ ] Working handlers, ARIA semantics, routes, and locked brand tokens remained intact
- [ ] Spacing follows a consistent `4px` scale without redundant nested cards
- [ ] Normal text meets `>= 4.5:1` contrast; large text and UI controls meet `>= 3:1`
- [ ] Mobile interactive targets meet `>= 44x44px` with zero horizontal overflow at `360px` and `390px`
- [ ] `:focus-visible` and `prefers-reduced-motion` are implemented cleanly
- [ ] Long localized strings and logical RTL properties wrap without breaking layout

## Safety

- Never remove focus rings (`outline: none`) without supplying a higher-contrast `:focus-visible` replacement.
- Never lower font contrast below WCAG AA to chase a muted dark-mode look.
- Never disable pinch-to-zoom (`user-scalable=no` or `maximum-scale=1`) in mobile viewport tags.
- Keep temporary screenshots and local preview servers outside project source trees and shut down preview servers in `try/finally`.

## Resources

- `resources/ui-audit-playbook.md` for the 18-pattern visual defect catalog with Before/After CSS fixes, 4px token blueprint, standalone Python 3 stdlib WCAG contrast checker, localization/RTL logical property guide, and headless Chromium verification harness.
