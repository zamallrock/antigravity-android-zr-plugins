<h1 align="center">Antigravity ZR Android Plugins</h1>

<p align="center">
  Native ARM64 plugin catalog for <a href="https://github.com/zamallrock/antigravity-android-zr">Antigravity ZR for Android (Unofficial)</a> (<a href="https://zamallrock.github.io/antigravity-android-zr/">Website</a>).
</p>

<p align="center">
  <img src="https://img.shields.io/badge/dynamic/json?url=https%3A%2F%2Fraw.githubusercontent.com%2Fzamallrock%2Fantigravity-android-zr-plugins%2Fmain%2Fcatalog.json&amp;query=%24.search.customizations.length&amp;label=plugins&amp;color=8B5CF6" alt="Plugins">
  <img src="https://img.shields.io/badge/MCP%20tools-474-22D3EE" alt="474 MCP tools">
  <img src="https://img.shields.io/badge/Android-ARM64%20stock-64748B" alt="Android ARM64 stock">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-FBBF24" alt="Apache 2.0 License"></a>
</p>

---

Every plugin in this catalog runs locally on stock Android ARM64 without root or extra helper apps. Each archive ships with `plugin.json`, `assets/logo.svg` (or `logo.png`), and native ARM64 assets (`mcp_config.json` + `skills/` + `rules/AGENTS.md` for MCP plugins, `themes/` + transparent RGBA artwork + native Rust `hooks.json` for `zr-theme`, native Rust `hooks.json` + `skills/` for `zragy`, or `rules/AGENTS.md` + `skills/` for `zr-prime`).

## Catalog URL

Antigravity ZR loads the **Built for Antigravity ZR** shelf from:

```text
https://raw.githubusercontent.com/zamallrock/antigravity-android-zr-plugins/main/catalog.json
```

## Included plugins

| Logo | Plugin | Version | Tools | What it does |
| :---: | :--- | :--- | :---: | :--- |
| <img src="plugins/zragy/pack/assets/logo.png" width="32" height="32" alt="ZRagy"> | **ZRagy** (`zragy`) | `1.3.10-zr` | 9 + hooks | Clean-room Pure Rust ARM64 plugin for Antigravity ZR (Android) ([zamallrock/zragy](https://github.com/zamallrock/zragy) / [docs](https://zamallrock.github.io/zragy/)) connecting your separate Gemini Web quota at 0 Antigravity tokens with 1-to-1 bound, 2-way synced conversations, Hybrid Auto-Handoff (`@local`), dynamic account model skills, `/zragy-doctor` diagnostics, multimodal file uploads, chat history, multi-account 429 failover, and built-in WebView login (plus optional media commands) |
| <img src="plugins/zr-prime/pack/assets/logo.svg" width="32" height="32" alt="ZR Prime"> | **ZR Prime** (`zr-prime`) | `1.1.2-zr` | 13 skills + rules | Four always-on engineering rules and 13 `zr-*` skills ([zamallrock/zr-prime](https://github.com/zamallrock/zr-prime)) for Desktop and Android: Rust, TypeScript, UI polish, SVG icons and logos, debugging, TDD, E2E testing, code review, security audits, zero-Docker secret scanning, mobile security, Git workflows, and human copywriting (no hooks or binaries) |
| <img src="plugins/zr-theme/pack/assets/logo.svg" width="32" height="32" alt="ZR Theme"> | **ZR Theme** (`zr-theme`) | `1.0.14-zr` | 3 themes + hooks | ZR theme suite ([zamallrock/antigravity-zr-theme](https://github.com/zamallrock/antigravity-zr-theme)): three WCAG AA dark presets (`ZR Obsidian`, `ZR Slate Purple`, `ZR Titanium`), true transparent RGBA Home robot, Animated WebP Chat robot on Desktop PC, and real-time live-expressive dual-monitor Chat robot on Android powered by a pure-Rust ARM64 hook (`0 MB` idle RAM) |
| <img src="plugins/github/pack/assets/logo.svg" width="32" height="32" alt="ZR GitHub"> | **ZR GitHub** (`github`) | `2.4.2-android-zr` | 97 | Native ARM64 `github-mcp-server` with automatic token detection, fd-99 DNS support, and 1-command OAuth setup |
| <img src="plugins/zr-remotion/pack/assets/logo.svg" width="32" height="32" alt="ZR Remotion"> | **ZR Remotion** (`zr-remotion`) | `4.0.553-zr` | 10 | Shared Remotion `v4.0.553` engine, `musl` ARM64 Rust compositor, headless Chromium, GPU `h264_mediacodec` |
| <img src="plugins/craft-anything/pack/assets/logo.svg" width="32" height="32" alt="ZR Craft Anything"> | **ZR Craft Anything** (`craft-anything`) | `0.7.0-zr` | 346 | Pure-Rust upstream `v0.7.0` + `craft-zr-plus` binary and firmware analysis (ELF, PE, Mach-O, APK, WASM, CUDA, ESP32, UF2, Godot, Unity), RL HAR mocks, optional Ghidra 12.1.4 capped to `512M` heap by default |
| <img src="plugins/zr-office/pack/assets/logo.svg" width="32" height="32" alt="ZR Office"> | **ZR Office** (`zr-office`) | `1.0.1-zr` | 12 | Pure-Rust `.docx` (APA 7, IEEE, Vancouver, Teacher, Corporate), live-formula `.xlsx`, `.pptx` template editing, PDF 1.4 |

## Installation

1. Open **Antigravity ZR** on Android.
2. Go to **Plugins -> Marketplace** and open the **Built for Antigravity ZR** shelf.
3. Tap **Add** on any plugin. It unpacks atomically into `$HOME/.gemini/config/plugins/<plugin>/` with executable bits already set.

## First-time setup

`zragy`, `zr-prime`, `zr-theme`, `zr-office`, and the 346 Rust tools in `craft-anything` work right away without extra downloads.

For the other plugins, install the base Termux packages once inside Antigravity ZR:

```sh
pkg update && pkg install -y git gh nodejs ffmpeg python
```

Then run only the setup commands you need:

```sh
github-mcp-setup          # or: github-mcp-setup --token <PAT>
zr-remotion-setup         # enables tur-repo for lighter Chromium + Remotion 4.0 + musl compositor
craft-ghidra-setup        # optional: OpenJDK 21 + Ghidra 12.1.4 (override heap via ZR_GHIDRA_MAXMEM)
```

After signing in with `github-mcp-setup`, restart Antigravity ZR or reload MCP so all 97 GitHub tools appear.

<details>
<summary><strong>Credits</strong></summary>

- [github/github-mcp-server](https://github.com/github/github-mcp-server) (MIT): official GitHub MCP server powering **ZR GitHub**.
- [storytold/craft-anything](https://github.com/storytold/craft-anything) (Apache-2.0) and [NSA Ghidra](https://github.com/NationalSecurityAgency/ghidra) (Apache-2.0): upstream reverse-engineering CLI and decompiler powering **ZR Craft Anything**.
- [Remotion](https://github.com/remotion-dev/remotion), [FFmpeg](https://ffmpeg.org), and [Termux User Repository (TUR)](https://github.com/termux-user-repository/tur): upstream engines and tools integrated by individual plugins.

</details>

## License

Original packaging, scripts, logos, catalog metadata, and Rust source code authored in this repository use the [Apache License 2.0](LICENSE). Bundled upstream binaries, skills, and tools remain under their respective owners and terms; see [NOTICE](NOTICE).
