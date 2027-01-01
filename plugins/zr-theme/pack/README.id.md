<p align="center">
  <img src="assets/logo.svg" width="96" height="96" alt="Logo ZR Theme">
</p>

<h1 align="center">ZR Theme</h1>

<p align="center">
  <a href="README.md">English</a> | <strong>Bahasa Indonesia</strong>
</p>

<p align="center">
  Plugin tema UI Antigravity buatan <strong>zamallrock</strong> untuk <strong>Antigravity Desktop</strong> (Windows, macOS, Linux) dan <strong>Antigravity ZR (Android)</strong>.
</p>

<p align="center">
  <a href="https://github.com/zamallrock/antigravity-zr-theme/releases/latest"><img src="https://img.shields.io/github/v/release/zamallrock/antigravity-zr-theme?label=release&color=6D28D9" alt="Rilis terbaru"></a>
  <a href="rust-src/zr_theme_cli.rs"><img src="https://img.shields.io/badge/Rust-std--only-B7410E?logo=rust&logoColor=white" alt="Pure Rust (std-only)"></a>
  <img src="https://img.shields.io/badge/Desktop%20%2B%20Android-compatible-0E7490" alt="Desktop dan Android">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-FBBF24" alt="Lisensi Apache 2.0"></a>
</p>

---

ZR Theme memasang tiga preset gelap tanpa memodifikasi `app.asar`. Teks isi, token sintaks, warna status, dan teks putih di atas tombol utama memenuhi kontras WCAG AA (`>= 4.5:1`), dilengkapi artwork Robot ZR RGBA transparan. Batasan warna dan kontras tercatat di [DESIGN.md](./DESIGN.md).

<p align="center">
  <img src="https://raw.githubusercontent.com/zamallrock/antigravity-zr-theme/main/docs/images/zr-theme-desktop.jpg" alt="Mockup pratinjau ZR Theme Desktop" width="100%" height="auto">
  <br><sub>Mockup pratinjau Desktop. Latar chat WebP animasi berjalan native tanpa JS.</sub>
</p>

<p align="center">
  <img src="https://raw.githubusercontent.com/zamallrock/antigravity-zr-theme/main/docs/images/zr-theme-android.jpg" alt="Tangkapan layar ZR Theme di Antigravity ZR Android" width="100%" height="auto">
  <br><sub>Tangkapan layar langsung di perangkat Android di dalam Antigravity ZR.</sub>
</p>

## Preset

Warna `primary` (`#9333EA`) dipakai khusus untuk latar tombol solid dengan teks putih (`5.38:1`). Tautan dan garis fokus di atas kartu gelap (`cardStrong`) memakai `link` atau `borderStrong`.

| Preset | Mode | Background | Card | Primary (Fill) | Kontras Teks | Kontras Tombol |
| :--- | :---: | :---: | :---: | :---: | :---: | :---: |
| **ZR Obsidian** | Gelap | `#0E0F16` | `#171824` | `#9333EA` | `17.4:1` | `5.4:1` |
| **ZR Slate Purple** | Gelap | `#12101C` | `#1C182B` | `#9333EA` | `17.0:1` | `5.4:1` |
| **ZR Titanium** | Gelap | `#111319` | `#1B1E28` | `#9333EA` | `16.7:1` | `5.4:1` |

## Artwork dan Animasi

- **Desktop (Windows, macOS, Linux):**
  - **Home (`assets/home-zr-0.webp`):** Robot ZR RGBA transparan `1600x900` (`16:9`) di atas kotak sapaan.
  - **Chat (`assets/chat-zr-2b.webp`):** Animated WebP transparan `1280x720` (`16:9`, `36` frame, `323 KB`, loop 4 detik) dengan kedipan mata, guliran kode di Monitor 2, ketukan keyboard, dan LED antena. File ini diputar native di Antigravity Desktop tanpa injeksi JS, jadi kontrol jeda dan reduced-motion mengikuti aplikasi Desktop.
- **Android ([Antigravity ZR](https://github.com/zamallrock/antigravity-android-zr)):**
  - **Mobile Home (`assets/home-zr-0-mobile.webp`):** Robot ZR RGBA transparan potret `960x1440` di tengah layar Mobile Home.
  - **Live Chat Robot (`assets/live-zr-2b.webp` dan `assets/live-zr-2b-think.webp`):** dua frame statis RGBA transparan `640x480` yang digerakkan canvas host Android dan disinkronkan ke status mengetik, UI, serta hook Rust ARM64 singkat (`bin/zr-theme-hook`, keluar setelah tiap event) untuk fase `Idle`, `Thinking`, `Typing / Tools`, dan `Done`. Canvas chat dapat dimatikan kapan saja lewat **Settings > Application ZR**.

## Instalasi

### Antigravity Desktop (Windows, macOS, Linux)

Pasang langsung lewat CLI:

```bash
agy plugin install https://github.com/zamallrock/antigravity-zr-theme
```

Atau unduh binary siap pakai maupun paket plugin dari [GitHub Releases](https://github.com/zamallrock/antigravity-zr-theme/releases/latest), atau kompilasi sendiri CLI Rust tanpa dependensi eksternal:

```bash
rustc -O rust-src/zr_theme_cli.rs -o zr-theme
./zr-theme verify
./zr-theme install
./zr-theme status
```

Setelah itu buka **Settings > Appearance > Preset**, lalu pilih **ZR Obsidian**, **ZR Slate Purple**, atau **ZR Titanium**.

### Antigravity ZR (Android)

Buka **Plugins > Marketplace > Built for Antigravity ZR**, pasang **ZR Theme**, lalu pilih **ZR Obsidian**, **ZR Slate Purple**, atau **ZR Titanium** di **Settings > Appearance > Preset**.

## Sumber Pure Rust (`rust-src/`)

Kedua tool hanya memakai standard library Rust (`std`, tanpa crate luar):

- `rust-src/zr_theme_cli.rs`: installer lintas-platform, pemeriksa status, dan verifier kontras WCAG 2.x untuk `themes/*.json`.
- `rust-src/zr_theme_hook.rs`: lifecycle hook Antigravity (`SessionStart`, `PreInvocation`, `PreToolUse`, `PostToolUse`, `Stop`) yang menulis `robot-state.json` secara atomik (disertakan dalam paket Android sebagai `bin/zr-theme-hook` bersama `hooks.json`).

## Lisensi

Hak cipta 2026 zamallrock. Berlisensi [Apache License 2.0](./LICENSE). Lihat [NOTICE](./NOTICE).
