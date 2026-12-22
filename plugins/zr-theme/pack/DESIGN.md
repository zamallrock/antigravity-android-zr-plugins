# ZR Theme Design Direction

Dial: `ENERGY 2 / RHYTHM 1 / MOTION 2`

## Brand & Palette Rationale
- **Dark-only (R-21):** Antigravity is a coding and agent IDE used in long low-light sessions; all three presets intentionally serve dark-mode ergonomics. Light mode remains available via the host app's built-in preset.
- **Purple signature accent (R-01, R-29, R-31):** `#9333EA` is the locked ZR brand accent shared with the Antigravity ZR Android launcher icon and Robot ZR hoodie emblem. Neutrals stay cool obsidian/slate/titanium (`#0E0F16`, `#12101C`, `#111319`) so the single accent marks primary actions cleanly.
- **One ambient glow (R-13):** Only `homeGlow` provides a soft radial tint behind the Home robot; cards and text surfaces remain flat without glassmorphism or box shadows.
- **Cyan in `assets/logo.svg` (R-29):** Used only inside the plugin icon illustration to represent cross-platform compatibility alongside the purple mascot; UI theme surfaces keep purple as the single accent.

## Contrast Contract (R-25)
- `foreground`, `codeForeground`, `link`, `success`, `warning`, `error`, and all 18 `syntax` tokens meet `>= 4.5:1` across `background`, `card`, `cardStrong`, and `sidebar` (verified via `contrast-check.py`).
- `primary` (`#9333EA`) is reserved strictly for solid button fills paired with `primaryForeground` (`#FFFFFF`, `5.38:1`). Because `#9333EA` measures `2.73:1` to `2.96:1` against `cardStrong`, interactive text links and focus borders on elevated dark cards use `link` (`#C084FC`/`#D8B4FE`/`#C4B5FD`) or `borderStrong` (`#A855F7`/`#A78BFA`).
- `border` and `cardBorder` alpha tokens (`1.43:1` to `1.92:1`) are decorative hairlines; interactive control boundaries rely on `borderStrong` (`>= 3.95:1`).
- `chat-zr-2b.webp` sits centered at `opacity: 0.42`. The brightest eye pixel composited over `#0E0F16` (`#737478`) drops overlapping `foreground` text to `4.25:1`, so chat message bubbles and code blocks should stay above or outside the centered mascot area.

## Motion & Accessibility (R-19, R-39)
- Android respects `prefers-reduced-motion: reduce` and exposes a toggle in **Settings > Application ZR** to disable the live chat canvas.
- Desktop plays `assets/chat-zr-2b.webp` natively as an animated WebP with zero JS injection; pause/reduced-motion control relies on the host Desktop client.
