# ZRagy (`v1.2.0-zr`) - Native Rust ARM64 Gemini Web Relay

Clean-room **Pure Rust** (`std`-only, zero external crates, Apache-2.0) plugin built for **Antigravity ZR on stock Android (no root)**. Connect your **Gemini Web** account quota (Free, Pro, or Ultra) directly inside Antigravity ZR without paid API keys.

> Looking for **Antigravity Desktop** (macOS, Linux, Windows)? Use the 1-line CLI installer in [zamallrock/zragy](https://github.com/zamallrock/zragy): `agy plugin install https://github.com/zamallrock/zragy`.

## Installation & Login (Android)

1. Install **ZRagy** from **Plugins > Marketplace > Built for Antigravity ZR**.
2. Open **Settings > Application ZR > Gemini Web (ZRagy)**.
3. Tap **+ Tambah Akun Gemini Web** and sign in via the built-in WebView (no manual cookie extraction needed).
4. The active account shows a **green dot**. Tap any connected account row to switch instantly and sync its dynamic model slash commands.
5. Optional: enable **Aktif otomatis di chat baru** to turn on Auto Mode for brand-new chats.

For advanced users, **Opsi lanjutan: Impor cookies.txt** is also available in Settings.

## Core Slash Commands (6) + Dynamic Account Models

| Command | Action |
| :--- | :--- |
| `/zragy` | Enable Gemini Web relay using `auto-best` (highest available tier). |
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
- `zragy_account`: list, switch active account, or remove an account.
- `zragy_status`: return JSON status summary.
- `zragy_task_start` / `zragy_task_status`: standalone Gemini Web queries without toggling the active chat relay.

## Android Output Paths

- Config, accounts, relay bindings: `$HOME/.config/zragy/` (`0700` dirs, `0600` files)
- Generated images (Nano Banana 3): `/storage/emulated/0/Pictures/ZRagy/`
- Generated videos (Google Veo): `/storage/emulated/0/Movies/ZRagy/`

## Source & License

Source repository: [zamallrock/zragy](https://github.com/zamallrock/zragy). Licensed under [Apache License 2.0](LICENSE).
