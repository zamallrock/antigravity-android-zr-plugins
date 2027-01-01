---
name: zragy
description: Route chat, web search, files, and history to Gemini Web quota with 1-to-1 binding.
---

# ZRagy Commands

- `/zragy`: Enable Gemini Web relay using `auto-best`.
- `/zragy-login`: Sign in on Desktop via isolated browser (or pass `cookies.txt`).
- `/zragy-banana`: Lock **Nano Banana 3** (`FEATURE_MODE_IMAGE_GENERATION = 14`) for direct 0-token image generation/editing (save via `/zragy save`).
- `/zragy-veo` (alias `/zragy-video`): Lock **Google Veo** (`FEATURE_MODE_VIDEO_GENERATION = 11`) via MCP `zragy_generate_video`.
- `/zragy save`: Save latest preview image(s) to `Pictures/ZRagy/` or video to `Movies/ZRagy/` (0 local tokens; supports `1..N` and `all`).
- `/zragy-<slug>`: Enable relay with a model synced from the active account (stale slugs are removed on switch).
- `/zragy-off`: Turn off relay and return to local Antigravity (keeps thread binding).
- `/zragy status`: Show relay state, active account, model, daily count, and binding.
- `/zragy doctor`: Run local ZRagy diagnostics (manifest, hooks, MCP, binaries, permissions, context budget) at 0 local tokens. CLI also supports `zragy doctor --network --json`.
- `/zragy reset`: Clear the bound Gemini Web conversation ID and start fresh.

Text turns use `/agent` (GraphQL) when supported and fall back transparently to `/app`. Generic HTTP 200 error replies trigger one bounded auto-retry (to Nano Banana 3 for image prompts without overwriting the bound text thread, or to `/app` otherwise).

When delegated to MCP, use a lightweight `flash_lite` subagent with `ServerName: "zragy_zragy"` (`zragy_generate_image`, `zragy_generate_video`, `zragy_relay_chat`, or `zragy_history`).

## Do not use this skill when
- Relay is OFF and the user only wants local Antigravity coding, builds, tests, or git commands.
- The user explicitly prefixes a message with `@local`.
