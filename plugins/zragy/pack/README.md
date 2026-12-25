<p align="center">
  <img src="assets/logo.png" alt="ZRagy Logo" width="320" />
</p>

<h1 align="center">ZRagy (<code>v1.3.0-zr</code>)</h1>

<p align="center">
  Clean-room <strong>Pure Rust ARM64</strong> (<code>std</code>-only, zero external crates, Apache-2.0) plugin built for <strong>Antigravity ZR on stock Android (no root)</strong>. Connect your separate <strong>Gemini Web</strong> token/quota pool (Free, Pro, or Ultra) directly inside Antigravity ZR without paid API keys.
</p>

> Looking for **Antigravity Desktop** (macOS, Linux, Windows)? Use the 1-line CLI installer in [zamallrock/zragy](https://github.com/zamallrock/zragy): `agy plugin install https://github.com/zamallrock/zragy`.

## Why ZRagy?

- **Separate token and quota pools:** Gemini Web and Antigravity have completely separate token/quota pools. Offloading daily chat, web research, Vision/file analysis, Nano Banana 3 images, and Google Veo videos to Gemini Web preserves your local Antigravity tokens for file edits, builds, and tests without paid API keys.
- **Direct 0-token hook & two-way context sync:** Normal chat goes straight from `zragy-hook` to Gemini Web (0 Antigravity tokens) with 1-to-1 conversation binding and watermarked two-way context sync. Hybrid AI Auto-Handoff automatically hands casual local edit, build, or test requests to Antigravity Local in the same turn while keeping relay ON; prefix with `@local` to force Antigravity Local immediately.
- **Built-in WebView login and failover:** Sign in directly in Settings without manual cookie extraction, switch accounts in one tap (green active dot), and fail over automatically on HTTP `429`.
- **Lightweight native ARM64:** Three small stripped Pure Rust binaries linked only to `libc.so` and `libdl.so`.

## Installation (Android)

1. Open **Antigravity ZR** on Android.
2. Go to **Plugins > Marketplace > Built for Antigravity ZR**.
3. Tap **Add** on **ZRagy** (precompiled native ARM64 binaries, zero extra Termux downloads).

## Login & Multi-Account (Android)

1. Open **Settings > Application ZR > ZRagy (Gemini Web)**.
2. Tap **+ Add Gemini Web Account** and sign in via the built-in WebView (no manual cookie extraction needed).
3. ZRagy automatically detects your email, stores credentials with `0600` permissions, and syncs all available model slash commands.
4. The currently active account shows a **green dot**. Tap any connected account row to switch instantly (with automatic HTTP `429` failover).
5. Optional: enable **Auto-enable on new chats** to turn on safe Auto Mode for brand-new chats.

Advanced fallback: tap **Advanced: Import cookies.txt** in Settings.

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

**Fast-path bypass & chat indicators:** Prefix any message with `@local` (for example `@local fix this build error`) to send that single turn straight to Antigravity Local immediately while keeping ZRagy ON. Replies ending with `> [ZRagy | model | /agent | 0 Antigravity tokens]` were answered directly by **Gemini Web** (`0` Antigravity tokens); replies without that footer that run local tools were handled by **Antigravity Local** (via `@local` or Auto-Handoff, with relay still ON for the next normal chat).

<p align="center">
  <img src="https://raw.githubusercontent.com/zamallrock/antigravity-android-zr-plugins/main/plugins/zragy/docs/chat-handoff-android.png?v=1.3.0-zr" alt="ZRagy Android Chat: Without Handoff vs With Auto-Handoff" width="520" />
</p>

## MCP Tools (9)

- `zragy_relay_chat`: chat, web search grounding, and multimodal Vision/file uploads (`files: [...]`) with automatic HTTP `429` failover.
- `zragy_generate_image`: locked **Nano Banana 3** image generation and editing.
- `zragy_generate_video`: locked **Google Veo** text-to-video and image-to-video (`720p` H.264/AAC `.mp4`).
- `zragy_history`: list, read, or bind existing Gemini Web conversations (`c_xxx`).
- `zragy_model`: list, set default, or sync models and dynamic slash skills.
- `zragy_account`: list, switch active account (`use`), or remove an account (`remove`).
- `zragy_status`: return JSON status summary.
- `zragy_task_start` / `zragy_task_status`: standalone Gemini Web queries without toggling the active chat relay.

## Android Output Paths

- Config, accounts, relay bindings: `$HOME/.config/zragy/` (`0700` dirs, `0600` files)
- Generated images (Nano Banana 3): `/storage/emulated/0/Pictures/ZRagy/`
- Generated videos (Google Veo): `/storage/emulated/0/Movies/ZRagy/`

## Security & Privacy

- **Conversations are recorded in Gemini Web:** All chats, uploaded files, and generated images/videos sent through ZRagy appear in your Google account's **Gemini Web history** (`https://gemini.google.com/app`) and follow your Google **Gemini Apps Activity** settings. Avoid sending confidential secrets through Gemini Web.
- **Local security protections:** Credentials are stored locally with `0700`/`0600` permissions (never exposed to WebView JS or process `argv`, excluded from app backups), sensitive secret/key files and symlinks are automatically blocked from upload, and media downloads enforce strict `https://` Google host validation with HTTPS-only redirects.
- **Unofficial web session notice:** ZRagy operates through your Gemini Web session (with automatic `RotateCookies` refresh) rather than a paid official API. Use interactively at normal pace and respect Google's Terms of Service.

## Tags

`#ZRagy` `#Antigravity` `#AntigravityZR` `#GeminiWeb` `#NanoBanana` `#GoogleVeo` `#MCP` `#PureRust` `#Android`

## Source & License

Source repository: [zamallrock/zragy](https://github.com/zamallrock/zragy). Licensed under [Apache License 2.0](LICENSE).
