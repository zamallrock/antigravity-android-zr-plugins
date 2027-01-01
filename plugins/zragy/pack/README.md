<p align="center">
  <img src="assets/logo.png" alt="ZRagy Logo" width="320" />
</p>

<h1 align="center">ZRagy (<code>v1.3.10-zr</code>)</h1>

<p align="center">
  <strong>English</strong> | <a href="https://github.com/zamallrock/zragy/blob/main/README.id.md">Bahasa Indonesia</a>
</p>

<p align="center">
  <strong>ZRagy</strong> is a clean-room Pure Rust ARM64 (<code>std</code>-only, zero external crates, Apache-2.0) plugin for <strong>Antigravity ZR (Android, no root)</strong>, connecting your separate Gemini Web quota (Free, Pro, or Ultra) while keeping each conversation bound and synced across both.
</p>

> Using **Antigravity Desktop** (macOS, Linux, Windows)? Install from [zamallrock/zragy](https://github.com/zamallrock/zragy): `agy plugin install https://github.com/zamallrock/zragy`.

## Why ZRagy?

- **Separate Gemini Web quota (`0` Antigravity tokens):** Gemini Web and Antigravity use completely separate quota pools. Daily chat, Q&A, web search grounding, and document/file discussions run directly on your Gemini Web quota via `zragy-hook` (`/agent` with `/app` fallback), preserving local Antigravity tokens for coding, builds, and tests.
- **1-to-1 bound & 2-way synced conversations (with Auto-Handoff):** Every Antigravity chat binds 1-to-1 to a single Gemini Web conversation (`c_xxx`) with watermarked delta sync (`last_synced_step_index`). Local coding tasks (`@local`, file paths, `git`, `cargo`, built-in slash commands, or casual edit requests) hand off to Antigravity Local without toggling `/zragy-off`, and the next normal message continues right back on the bound Gemini Web thread.
- **Dynamic account models, file analysis & multi-account failover:** Syncs `/zragy-<model>` commands dynamically from your active Google account, supports multimodal file uploads up to `25 MB` (images, PDFs, Word/Excel/PowerPoint/ODF/RTF, videos, code), and switches or fails over automatically on HTTP `429`.
- **Lightweight native ARM64 (`std`-only):** Three small stripped Pure Rust binaries (`zragy`, `zragy-hook`, `zragy-mcp`) linked only to `libc.so` and `libdl.so`.

<details>
<summary><strong>Proof from Antigravity engine log (0 Antigravity tokens on direct ZRagy turns)</strong></summary>

<p align="center">
  <img src="https://raw.githubusercontent.com/zamallrock/zragy/main/docs/images/zero-token-proof.png?v=1.3.10-zr" alt="Antigravity transcript.jsonl proof: 0 Antigravity tokens on direct ZRagy turns vs Local Auto-Handoff" width="100%" />
</p>

- **Direct ZRagy turns (`0` Antigravity tokens):** `zragy-hook` runs on `PreInvocation`, sends the prompt straight to Gemini Web, injects the reply via `metadata.user_markdown`, and returns `"terminationBehavior": "terminate"` before Antigravity invokes its LLM (`model: null`, no `PLANNER_RESPONSE`).
- **When local tokens are used:** Only on `@local` / Auto-Handoff turns (file edits, `git`, terminal) where `terminate` is `false`, or `/zragy-veo` (lightweight `flash_lite` MCP bridge). The next normal chat turn returns immediately to `0` Antigravity tokens.
</details>

## Install & Login (Antigravity ZR Android)

1. Open **Plugins > Marketplace > Built for Antigravity ZR** and tap **Add** on **ZRagy** (precompiled ARM64, no root, zero extra Termux downloads).
2. Open **Settings > Application ZR > ZRagy (Gemini Web)** and tap **+ Add Gemini Web Account** to sign in via the built-in WebView (`0600` credential storage and automatic model slash sync; **Advanced: Import cookies.txt** is available as fallback).
3. Tap any connected account row to switch instantly (green dot = active, automatic HTTP `429` failover). Optional: enable **Auto-enable on new chats** (`initialNumSteps <= 3`, respects `/zragy-off`).

## How Chat & Handoff Work

Turn ZRagy on once per chat with `/zragy` (auto-best) or `/zragy-<model>` (for example `/zragy-neon`).

<p align="center">
  <img src="https://raw.githubusercontent.com/zamallrock/antigravity-android-zr-plugins/main/plugins/zragy/docs/chat-handoff-android.png?v=1.3.10-zr" alt="ZRagy Android Chat: Without Handoff vs With Auto-Handoff" width="520" />
</p>

| Chat Reply Indicator | Who Executed | Quota Used | Relay State After |
| :--- | :--- | :--- | :--- |
| Ends with `> [ZRagy \| model \| /agent \| 0 Antigravity tokens]` | **Gemini Web** | Gemini Web quota (`0` Antigravity tokens) | Stays **ON** |
| Ends with `> [ZRagy \| banana \| mcp]` or `> [ZRagy \| veo \| mcp]` | **Gemini Web (MCP)** | Gemini Web media quota + lightweight `flash_lite` bridge | Stays **ON** |
| No footer + local tools (`@local` / file paths / Auto-Handoff) | **Antigravity Local** | Antigravity quota | Stays **ON** (next normal chat returns to Gemini Web) |
| No footer after `/zragy-off` | **Antigravity Local** | Antigravity quota | **OFF** (stays local until `/zragy` is turned on again) |

## Slash Commands & Storage

### Core Relay Commands

| Command | Action |
| :--- | :--- |
| `/zragy` | Enable Gemini Web relay using `auto-best` (highest available tier). |
| `/zragy-<slug>` | Dynamic model command synced from your active account (e.g. `auto`, `helium`, `neon`, `carbon`, `deep-think`, `ultra`). Stale commands are removed on switch. |
| `@local <prompt>` | Bypass ZRagy for a single turn and run straight on Antigravity Local while keeping relay ON. |
| `/zragy-status` | Show relay ON/OFF, `Direct 0-token`, model, active account, `/agent` support, last transport, daily count, binding, and unsynced delta (0 local tokens). |
| `/zragy-doctor` | Run local ZRagy diagnostics (manifest, hooks, MCP, binaries, permissions, context budget) at 0 local tokens. CLI also supports `zragy doctor --network --json`. |
| `/zragy-off` | Turn off relay immediately and return to local Antigravity (keeps the bound Gemini Web thread intact). |
| `/zragy-reset` | Clear bound Gemini Web thread ID and advance `last_synced_step_index` for a clean session (0 local tokens). |

### Optional Media Commands

- `/zragy-banana`: optional image generation/editing via Gemini Web (`FEATURE_MODE_IMAGE_GENERATION = 14`, direct 0-token inline preview).
- `/zragy-veo` (alias `/zragy-video`): optional `720p` MP4 video generation via Gemini Web (`FEATURE_MODE_VIDEO_GENERATION = 11`, inline poster + preview link).
- `/zragy save` (`1..N` or `all`): saves optional preview media from `$HOME/.config/zragy/cache/previews/` to `/storage/emulated/0/Pictures/ZRagy/` or `/storage/emulated/0/Movies/ZRagy/` (0 local tokens).

**Storage:** Config/accounts/bindings live in `$HOME/.config/zragy/` (`0700` dirs, `0600` files); optional preview cache lives in `$HOME/.config/zragy/cache/previews/` (max 40 files).

## MCP Tools (9)

- `zragy_relay_chat`: chat, web search grounding, and multimodal Vision/file uploads (`files: [...]`) with automatic HTTP `429` failover.
- `zragy_history`: list, read, or bind existing Gemini Web conversations (`c_xxx`).
- `zragy_model`: list, set default, or sync models and dynamic slash skills.
- `zragy_account`: list, switch active account (`use`), or remove an account (`remove`).
- `zragy_status`: return JSON status summary (pass `doctor: true` and optional `network: true` for diagnostics).
- `zragy_task_start` / `zragy_task_status`: standalone Gemini Web queries without toggling the active chat relay.
- `zragy_generate_image` / `zragy_generate_video`: optional **Nano Banana 3** image and **Google Veo** `720p` MP4 video tools.

## Security & License

- **Gemini Web history:** Prompts, uploaded files, and generated media sent while ZRagy is active appear in your Google account's Gemini Web history (`https://gemini.google.com/app`) and follow your Gemini Apps Activity settings. Avoid sending confidential secrets.
- **Local protections & session notice:** Credentials stay local with `0700`/`0600` permissions (never exposed to WebView JS or process `argv`, excluded from app backups), sensitive files and symlinks are blocked from upload, media downloads enforce verified `https://` Google domains with HTTPS-only redirects, generic HTTP 200 Gemini Web errors trigger one bounded auto-retry (to Nano Banana 3 for image prompts without overwriting your bound text thread, or to `/app` otherwise), and ZRagy uses your personal Gemini Web session (with `RotateCookies` refresh) rather than a paid API. Follow Google's Terms of Service.
- Source repository: [zamallrock/zragy](https://github.com/zamallrock/zragy). Licensed under [Apache License 2.0](LICENSE).
