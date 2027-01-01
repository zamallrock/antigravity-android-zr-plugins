---
name: zragy-banana
description: Generate or edit images via Gemini Web Nano Banana 3 (0 Antigravity tokens).
---

# /zragy-banana

Lock this conversation to **Gemini Web Nano Banana 3** (`FEATURE_MODE_IMAGE_GENERATION = 14`):

- Direct mode handles `/zragy-banana` prompts at 0 Antigravity tokens and shows inline previews (`![Gemini Preview](file:///...)`) cached in `~/.config/zragy/cache/previews/`.
- When delegated to MCP, use a `flash_lite` subagent with `ServerName: "zragy_zragy"` calling `zragy_generate_image` (`prompt`, optional `aspect_ratio`, optional `files`, `session_key`).
- Do NOT use local `image-generator`. Preserve inline preview markdown and tell users they can save to `Pictures/ZRagy/` via `/zragy save`.

## Do not use this skill when
- The user wants video generation (use `/zragy-veo`) or plain text coding/chat.
- ZRagy is explicitly turned OFF and local image tools were requested.
