<p align="center">
  <img src="assets/logo.svg" width="96" height="96" alt="ZR Theme logo">
</p>

<h1 align="center">ZR Theme</h1>

<p align="center">
  <strong>English</strong> | <a href="README.id.md">Bahasa Indonesia</a>
</p>

<p align="center">
  Antigravity UI theme plugin by <strong>zamallrock</strong> for <strong>Antigravity Desktop</strong> (Windows, macOS, Linux) and <strong>Antigravity ZR (Android)</strong>.
</p>

<p align="center">
  <a href="https://github.com/zamallrock/antigravity-zr-theme/releases/latest"><img src="https://img.shields.io/github/v/release/zamallrock/antigravity-zr-theme?label=release&color=6D28D9" alt="Latest release"></a>
  <a href="rust-src/zr_theme_cli.rs"><img src="https://img.shields.io/badge/Rust-std--only-B7410E?logo=rust&logoColor=white" alt="Pure Rust (std-only)"></a>
  <img src="https://img.shields.io/badge/Desktop%20%2B%20Android-compatible-0E7490" alt="Desktop and Android">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-FBBF24" alt="Apache 2.0 License"></a>
</p>

---

ZR Theme installs three dark presets without patching `app.asar`. Body text, syntax tokens, semantic colors, and white-on-primary button fills pass WCAG AA (`>= 4.5:1`), paired with transparent RGBA Robot ZR artwork. Color and contrast boundaries live in [DESIGN.md](./DESIGN.md).

<p align="center">
  <img src="https://raw.githubusercontent.com/zamallrock/antigravity-zr-theme/main/docs/images/zr-theme-desktop.jpg" alt="ZR Theme Desktop preview mockup" width="100%" height="auto">
  <br><sub>Desktop preview mockup. The animated WebP chat background renders natively without JS.</sub>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/zamallrock/antigravity-zr-theme/main/docs/images/zr-theme-android.jpg" alt="ZR Theme live on Antigravity ZR Android screenshots" width="100%" height="auto">
  <br><sub>On-device Android captures running inside Antigravity ZR.</sub>
</p>

## Presets

`primary` (`#9333EA`) is reserved for solid button fills with white text (`5.38:1`). Links and focus outlines on elevated dark cards (`cardStrong`) use `link` or `borderStrong`.

| Preset | Mode | Background | Card | Primary (Fill) | Body Contrast | Button Contrast |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **ZR Obsidian** | Dark | `#0E0F16` | `#171824` | `#9333EA` | `17.4:1` | `5.4:1` |
| **ZR Slate Purple** | Dark | `#12101C` | `#1C182B` | `#9333EA` | `17.0:1` | `5.4:1` |
| **ZR Titanium** | Dark | `#111319` | `#1B1E28` | `#9333EA` | `16.7:1` | `5.4:1` |

## Artwork and Motion

- **Desktop (Windows, macOS, Linux):**
  - **Home (`assets/home-zr-0.webp`):** `1600x900` (`16:9`) transparent RGBA Robot ZR framed above the greeting pill.
  - **Chat (`assets/chat-zr-2b.webp`):** `1280x720` (`16:9`) transparent Animated WebP (`36` frames, `323 KB`, 4-second loop) with blinking eyes, scrolling code inside Monitor 2, keyboard taps, and a pulsing antenna LED. It plays natively in Antigravity Desktop with zero JS injection, so pause and reduced-motion controls follow the host Desktop client.
- **Android ([Antigravity ZR](https://github.com/zamallrock/antigravity-android-zr)):**
  - **Mobile Home (`assets/home-zr-0-mobile.webp`):** `960x1440` portrait transparent RGBA Robot ZR centered on Mobile Home.
  - **Live Chat Robot (`assets/live-zr-2b.webp` and `assets/live-zr-2b-think.webp`):** two static `640x480` transparent RGBA frames driven by the Android host canvas and synced to typing, UI state, and the short-lived ARM64 Rust hook (`bin/zr-theme-hook`, which exits after each event) across `Idle`, `Thinking`, `Typing / Tools`, and `Done`. You can turn off the chat canvas anytime in **Settings > Application ZR**.

## Install

### Antigravity Desktop (Windows, macOS, Linux)

Install directly through the CLI:

```bash
agy plugin install https://github.com/zamallrock/antigravity-zr-theme
```

Or download a prebuilt binary or plugin bundle from [GitHub Releases](https://github.com/zamallrock/antigravity-zr-theme/releases/latest), or compile the zero-dependency Rust CLI yourself:

```bash
rustc -O rust-src/zr_theme_cli.rs -o zr-theme
./zr-theme verify
./zr-theme install
./zr-theme status
```

Then open **Settings > Appearance > Preset** and pick **ZR Obsidian**, **ZR Slate Purple**, or **ZR Titanium**.

### Antigravity ZR (Android)

Open **Plugins > Marketplace > Built for Antigravity ZR**, install **ZR Theme**, then choose **ZR Obsidian**, **ZR Slate Purple**, or **ZR Titanium** under **Settings > Appearance > Preset**.

## Pure Rust Source (`rust-src/`)

Both tools use only the Rust standard library (`std`, zero external crates):

- `rust-src/zr_theme_cli.rs`: cross-platform installer, status checker, and WCAG 2.x contrast verifier for `themes/*.json`.
- `rust-src/zr_theme_hook.rs`: Antigravity lifecycle hook (`SessionStart`, `PreInvocation`, `PreToolUse`, `PostToolUse`, `Stop`) that atomically writes `robot-state.json` (shipped prebuilt as `bin/zr-theme-hook` with `hooks.json` in the Android package).

## License

Copyright 2026 zamallrock. Licensed under the [Apache License 2.0](./LICENSE). See [NOTICE](./NOTICE).
