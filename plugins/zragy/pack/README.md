<p align="center">
  <img src="assets/logo.png" alt="ZRagy Logo" width="320" />
</p>

<h1 align="center">ZRagy (<code>v1.2.0-zr</code>)</h1>

<p align="center">
  Clean-room <strong>Pure Rust ARM64</strong> (<code>std</code>-only, zero external crates, Apache-2.0) plugin built for <strong>Antigravity ZR on stock Android (no root)</strong>. Connect your <strong>Gemini Web</strong> account quota (Free, Pro, or Ultra) directly inside Antigravity ZR without paid API keys.
</p>

> Looking for **Antigravity Desktop** (macOS, Linux, Windows)? Use the 1-line CLI installer in [zamallrock/zragy](https://github.com/zamallrock/zragy): `agy plugin install https://github.com/zamallrock/zragy`.

## Installation (Android)

1. Open **Antigravity ZR** on Android.
2. Go to **Plugins > Marketplace > Built for Antigravity ZR**.
3. Tap **Add** on **ZRagy** (precompiled native ARM64 binaries, zero extra Termux downloads).

## Login & Multi-Account (Android)

1. Open **Settings > Application ZR > Gemini Web (ZRagy)**.
2. Tap **+ Tambah Akun Gemini Web** and sign in via the built-in WebView (no manual cookie extraction needed).
3. ZRagy automatically detects your email, stores credentials with `0600` permissions, and syncs all available model slash commands.
4. The currently active account shows a **green dot**. Tap any connected account row to switch instantly (with automatic HTTP `429` failover).
5. Optional: enable **Aktif otomatis di chat baru** to turn on safe Auto Mode for brand-new chats.

Advanced fallback: tap **Opsi lanjutan: Impor cookies.txt** in Settings, or type `/zragy-login /path/to/cookies.txt` in chat.

## Core Slash Commands (7) + Dynamic Account Models

| Command | Action |
| :--- | :--- |
| `/zragy` | Enable Gemini Web relay using `auto-best` (highest available tier). |
| `/zragy-login` | On Android, directs to **Settings > Application ZR > Gemini Web (ZRagy)** or imports `cookies.txt` when a path is given. On Desktop, opens an isolated browser window to sign in automatically. |
| `/zragy-banana` | Lock the conversation to **Nano Banana 3** (`FEATURE_MODE_IMAGE_GENERATION = 14`) for image generation and editing. |
| `/zragy-veo` | Lock the conversation to **Google Veo** (`FEATURE_MODE_VIDEO_GENERATION = 11`) for text-to-video and image-to-video (alias `/zragy-video`). |
| `/zragy-off` | Turn off relay immediately and return to the local Antigravity model (keeps conversation binding intact). |
| `/zragy-status` | Show relay ON/OFF state, active account email, model, daily request count, and binding state (0 local tokens). |
| `/zragy-reset` | Clear the bound Gemini Web conversation ID and start fresh (0 local tokens). |

All model slash commands (`/zragy-<slug>`) are synced **100% dynamically** from the currently active account (including Pro/Ultra models such as `carbon`, `deep-think`, and `ultra`).

## MCP Tools (9)

- `zragy_relay_chat`: chat, web search grounding, and multimodal Vision/file uploads (`files: [...]`) with automatic HTTP `429` failover.
- `zragy_generate_image`: locked **Nano Banana 3** image generation and editing.
- `zragy_generate_video`: locked **Google Veo** text-to-video and image-to-video (`720p` H.264/AAC `.mp4`).
- `zragy_history`: list, read, or bind existing Gemini Web conversations (`c_xxx`).
- `zragy_model`: list, set default, or sync models and dynamic slash skills.
- `zragy_account`: list, switch active account (`use`), remove (`remove`), or sign in (`login`, Desktop browser or `cookies_path`).
- `zragy_status`: return JSON status summary.
- `zragy_task_start` / `zragy_task_status`: standalone Gemini Web queries without toggling the active chat relay.

## Android Output Paths

- Config, accounts, relay bindings: `$HOME/.config/zragy/` (`0700` dirs, `0600` files)
- Generated images (Nano Banana 3): `/storage/emulated/0/Pictures/ZRagy/`
- Generated videos (Google Veo): `/storage/emulated/0/Movies/ZRagy/`

## Source & License

Source repository: [zamallrock/zragy](https://github.com/zamallrock/zragy). Licensed under [Apache License 2.0](LICENSE).
