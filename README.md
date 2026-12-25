<h1 align="center">Antigravity ZR Android Plugins</h1>

<p align="center">
  Native ARM64 plugin catalog for <a href="https://github.com/zamallrock/antigravity-android-zr">Antigravity ZR for Android (Unofficial)</a>.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/plugins-9-8B5CF6" alt="9 plugins">
  <img src="https://img.shields.io/badge/MCP%20tools-489-22D3EE" alt="489 MCP tools">
  <img src="https://img.shields.io/badge/Android-ARM64%20stock-64748B" alt="Android ARM64 stock">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-FBBF24" alt="Apache 2.0 License"></a>
</p>

---

All nine plugins run locally on stock Android ARM64 without root or extra helper apps. Each archive ships with `plugin.json`, `assets/logo.svg` (or `logo.png`), and native ARM64 assets (`mcp_config.json` + `skills/` + `rules/AGENTS.md` for MCP plugins, `themes/` + transparent RGBA artwork + native Rust `hooks.json` for `zr-theme`, or native Rust `hooks.json` + `skills/` for `zr-ponytail` and `zragy`).

## Catalog URL

Antigravity ZR loads the **Built for Antigravity ZR** shelf from:

```text
https://raw.githubusercontent.com/zamallrock/antigravity-android-zr-plugins/main/catalog.json
```

## Included plugins (9 plugins, 497 MCP tools + 7 Ponytail skills + 3 UI themes)

| Logo | Plugin | Version | Tools | What it does |
| :---: | :--- | :--- | :---: | :--- |
| <img src="plugins/zragy/pack/assets/logo.png" width="32" height="32" alt="ZRagy"> | **ZRagy** (`zragy`) | `1.3.2-zr` | 9 + hooks | Pure Rust ARM64 Gemini Web relay ([zamallrock/zragy](https://github.com/zamallrock/zragy)) using Gemini Web's separate token/quota pool to save Antigravity tokens: direct 0-token hook with 1-to-1 binding and two-way context sync, Hybrid AI Auto-Handoff (`@local` fast-path + automatic handoff), 6 core slash skills + 100% dynamic account model skills, locked Nano Banana 3 images, locked Google Veo 720p MP4 videos, multimodal Vision/file uploads, web search, chat history, multi-account 429 failover, and built-in Android WebView login |
| <img src="https://raw.githubusercontent.com/zamallrock/antigravity-zr-theme/main/assets/logo.svg?v=1.0.13" width="32" height="32" alt="ZR Theme"> | **ZR Theme** (`zr-theme`) | `1.0.13-zr` | 3 themes + hooks | ZR theme suite ([zamallrock/antigravity-zr-theme](https://github.com/zamallrock/antigravity-zr-theme)): three WCAG AA dark presets (`ZR Obsidian`, `ZR Slate Purple`, `ZR Titanium`), true transparent RGBA Home robot, Animated WebP Chat robot on Desktop PC, and real-time live-expressive dual-monitor Chat robot on Android powered by a pure-Rust ARM64 hook (`0 MB` idle RAM) |
| <img src="plugins/github/pack/assets/logo.svg" width="32" height="32" alt="ZR GitHub"> | **ZR GitHub** (`github`) | `2.4.2-android-zr` | 97 | Native ARM64 `github-mcp-server` with automatic token detection, fd-99 DNS support, and 1-command OAuth setup |
| <img src="plugins/zr-ponytail/pack/assets/logo.svg" width="32" height="32" alt="ZR Ponytail"> | **ZR Ponytail** (`zr-ponytail`) | `5.4.1-zr` | 7 skills + hooks | Lazy senior dev mode ([Ponytail](https://github.com/DietrichGebert/ponytail) port): smallest diff, 15-language reuse-first codebase map, `/zrponytail*` skills, native Rust ARM64 hooks (`0 MB` idle RAM, real `transcript.jsonl` token tracking), and ZR Band |
| <img src="plugins/zr-remotion/pack/assets/logo.svg" width="32" height="32" alt="ZR Remotion"> | **ZR Remotion** (`zr-remotion`) | `4.0.551-zr` | 10 | Shared Remotion `v4.0.551` engine, `musl` ARM64 Rust compositor, headless Chromium, GPU `h264_mediacodec` |
| <img src="plugins/zr-video-studio/pack/assets/logo.svg" width="32" height="32" alt="ZR Video 3D"> | **ZR Video 3D** (`zr-video-studio`) | `3.0.3-zr` | 12 | Headless Blender 5.0 (`Cycles` + `OpenImageDenoise`), 3D Director skill, 48 kHz Rust music/SFX DSP, GPU 2D/3D editing |
| <img src="plugins/peakcut/pack/assets/logo.svg" width="32" height="32" alt="ZR PeakCut"> | **ZR PeakCut** (`peakcut`) | `1.0.1-zr` | 12 | Live stream and VOD clipping (YouTube, Twitch, Kick), `auto_face` framing, karaoke captions, `sherpa-onnx` + Cloud Whisper |
| <img src="plugins/craft-anything/pack/assets/logo.svg" width="32" height="32" alt="ZR Craft Anything"> | **ZR Craft Anything** (`craft-anything`) | `0.7.0-zr` | 346 | Pure-Rust upstream `v0.7.0` + `craft-zr-plus` binary and firmware analysis (ELF, PE, Mach-O, APK, WASM, CUDA, ESP32, UF2, Godot, Unity), RL HAR mocks, optional Ghidra 12.1.4 capped to `512M` heap by default |
| <img src="plugins/zr-office/pack/assets/logo.svg" width="32" height="32" alt="ZR Office"> | **ZR Office** (`zr-office`) | `1.0.1-zr` | 12 | Pure-Rust `.docx` (APA 7, IEEE, Vancouver, Teacher, Corporate), live-formula `.xlsx`, `.pptx` template editing, PDF 1.4 |

## Installation

1. Open **Antigravity ZR** on Android.
2. Go to **Plugins -> Marketplace** and open the **Built for Antigravity ZR** shelf.
3. Tap **Add** on any plugin. It unpacks atomically into `$HOME/.gemini/config/plugins/<plugin>/` with executable bits already set.

## First-time setup

`zragy`, `zr-theme`, `zr-ponytail`, `zr-office`, and the 346 Rust tools in `craft-anything` work right away without extra downloads.

For the other plugins, install the base Termux packages once inside Antigravity ZR:

```sh
pkg update && pkg install -y python python-pip ffmpeg nodejs git gh python-pillow python-numpy
```

Then run only the setup commands you need:

```sh
github-mcp-setup          # or: github-mcp-setup --token <PAT>
zr-remotion-setup         # enables tur-repo for lighter Chromium + Remotion 4.0 + musl compositor
zr-video-setup            # 2D deps + Blender 5.0 Headless
craft-ghidra-setup        # optional: OpenJDK 21 + Ghidra 12.1.4 (override heap via ZR_GHIDRA_MAXMEM)
```

For `peakcut`, ask the agent to call `peakcut_setup`. After signing in with `github-mcp-setup`, restart Antigravity ZR or reload MCP so all 97 GitHub tools appear.

## Credits

- [github/github-mcp-server](https://github.com/github/github-mcp-server) (MIT): official GitHub MCP server powering **ZR GitHub**.
- [storytold/craft-anything](https://github.com/storytold/craft-anything) (Apache-2.0) and [NSA Ghidra](https://github.com/NationalSecurityAgency/ghidra) (Apache-2.0): upstream reverse-engineering CLI and decompiler powering **ZR Craft Anything**.
- [DietrichGebert/ponytail](https://github.com/DietrichGebert/ponytail) (MIT): original rules, seven slash skills, and methodology ported into **ZR Ponytail** with native ARM64 Rust hooks.
- [haziqahmedqasmi/PeakCut](https://github.com/haziqahmedqasmi/PeakCut) (MIT): original PeakCut clipper project adapted for Android ARM64 in **ZR PeakCut**.
- [Yhoanes/antigravity-android-plugins](https://github.com/Yhoanes/antigravity-android-plugins): original author of the Android ARM64 Rust MCP servers and Android Bionic adaptations.
- [Remotion](https://github.com/remotion-dev/remotion), [Blender](https://www.blender.org), [FFmpeg](https://ffmpeg.org), [yt-dlp](https://github.com/yt-dlp/yt-dlp), [sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx), and [Termux User Repository (TUR)](https://github.com/termux-user-repository/tur): upstream engines and tools integrated by individual plugins.

## License

Original packaging, scripts, logos, catalog metadata, and Rust source code authored in this repository use the [Apache License 2.0](LICENSE). Bundled upstream binaries, skills, and tools remain under their respective owners and terms; see [NOTICE](NOTICE).
