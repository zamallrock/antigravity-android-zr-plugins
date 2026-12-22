<p align="center">
  <img src="assets/logo.svg" width="96" height="96" alt="ZR Theme logo">
</p>

<h1 align="center">ZR Theme</h1>

<p align="center">
  Official Antigravity UI Theme Plugin by <strong>zamallrock</strong> for <strong>Antigravity Desktop (Windows, macOS, Linux)</strong> and <strong>Antigravity ZR (Android)</strong>.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/version-1.0.13-6D28D9" alt="v1.0.13">
  <img src="https://img.shields.io/badge/Desktop%20%2B%20Android-compatible-0E7490" alt="Desktop and Android">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-FBBF24" alt="Apache 2.0 License"></a>
</p>

---

Zero `app.asar` patching. Three dark themes built for coding sessions, with WCAG AA body, syntax, and primary button-fill contrast (see [DESIGN.md](./DESIGN.md) for color and contrast boundaries) and transparent RGBA Robot ZR artwork.

<p align="center">
  <img src="docs/images/zr-theme-desktop.jpg" alt="ZR Theme Desktop preview mockup" width="100%" height="auto">
  <br><sub>Desktop preview mockup (animated WebP chat background renders natively without JS).</sub>
</p>

<p align="center">
  <img src="docs/images/zr-theme-android.jpg" alt="ZR Theme live on Antigravity ZR Android screenshots" width="100%" height="auto">
  <br><sub>On-device Android captures running inside Antigravity ZR.</sub>
</p>

## Presets Included

Body text, syntax tokens, semantic status colors, and white-on-primary button fills pass WCAG AA (`>= 4.5:1`). `primary` (`#9333EA`) is reserved for solid button fills with white text (`5.38:1`); use `link` / `borderStrong` for text and outlines on elevated dark cards (`cardStrong`).

| Preset | Mode | Background | Card | Primary (Fill) | Body Contrast | Button Contrast |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **ZR Obsidian** | Dark | `#0E0F16` | `#171824` | `#9333EA` | `17.4:1` | `5.4:1` |
| **ZR Slate Purple** | Dark | `#12101C` | `#1C182B` | `#9333EA` | `17.0:1` | `5.4:1` |
| **ZR Titanium** | Dark | `#111319` | `#1B1E28` | `#9333EA` | `16.7:1` | `5.4:1` |

## Cross-Platform Artwork & Motion

- **Desktop PC (Windows, macOS, Linux)**:
  - **Home (`assets/home-zr-0.webp`)**: `1600x900` (`16:9`) transparent RGBA Robot ZR framed above the greeting pill.
  - **Chat (`assets/chat-zr-2b.webp`)**: `1280x720` (`16:9`) transparent Animated WebP (`36` frames, `323 KB`, continuous 4-second loop) with blinking eyes, scrolling code inside Monitor 2, keyboard taps, and pulsing antenna LED. Plays natively in Antigravity Desktop with zero JS injection; because Desktop displays a raw WebP without host JS controls, pause/reduced-motion toggling is managed by the host client rather than this plugin.
- **Android ([Antigravity ZR](https://github.com/zamallrock/antigravity-android-zr))**:
  - **Mobile Home (`assets/home-zr-0-mobile.webp`)**: dedicated `960x1440` portrait transparent RGBA Robot ZR centered on Mobile Home.
  - **Live Chat Robot (`assets/live-zr-2b.webp` + `assets/live-zr-2b-think.webp`)**: two static `640x480` transparent RGBA frames animated by the Android host canvas and synced to typing, UI state, and the short-lived pure-Rust ARM64 lifecycle hook (`bin/zr-theme-hook`, exits after each event) across `Idle`, `Thinking`, `Typing / Tools`, and `Done`. Enabled by default when ZR Theme is active; toggle off anytime in **Settings > Application ZR** to stop the chat canvas and animation loop.

## Install

### Antigravity Desktop (Windows, macOS, Linux)

```bash
agy plugin install https://github.com/zamallrock/antigravity-zr-theme
```

Or compile and run the zero-dependency Rust CLI (`rust-src/zr_theme_cli.rs`):

```bash
rustc -O rust-src/zr_theme_cli.rs -o zr-theme
./zr-theme verify
./zr-theme install
./zr-theme status
```

Then open **Settings > Appearance > Preset** and choose **ZR Obsidian**, **ZR Slate Purple**, or **ZR Titanium**.

### Antigravity ZR (Android)

Install **ZR Theme** directly from **Plugins > Marketplace > Built for Antigravity ZR**, then select **ZR Obsidian**, **ZR Slate Purple**, or **ZR Titanium** under **Settings > Appearance > Preset**.

## Pure Rust Source (`rust-src/`)

Both tools depend strictly on the Rust standard library (`std`, zero external crates):

- `rust-src/zr_theme_cli.rs`: cross-platform installer, status inspector, and WCAG 2.x contrast verifier for `themes/*.json`.
- `rust-src/zr_theme_hook.rs`: native Antigravity lifecycle hook (`SessionStart`, `PreInvocation`, `PreToolUse`, `PostToolUse`, `Stop`) that atomically updates `robot-state.json` (pre-compiled as `bin/zr-theme-hook` with `hooks.json` inside the Android Marketplace package).

## License

Copyright 2026 zamallrock. Licensed under the [Apache License 2.0](./LICENSE). See [NOTICE](./NOTICE).
