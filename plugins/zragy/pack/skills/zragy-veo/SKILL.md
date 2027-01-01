---
name: zragy-veo
description: Generate text-to-video or image-to-video via Gemini Web Google Veo.
---

# /zragy-veo

Lock this conversation to **Google Veo** (`FEATURE_MODE_VIDEO_GENERATION = 11`) via MCP `zragy_generate_video` (alias `/zragy-video`):

- Delegate via a `flash_lite` subagent using `ServerName: "zragy_zragy"`: `zragy_generate_video` with `prompt`, optional `files` (image-to-video), optional `conversation_id` (poll/download existing job), optional `wait_secs` (default `180`), and `session_key`.
- Preserve the inline poster preview (`![Veo Video Preview](file:///...)`) and clickable preview `.mp4` link; users save to `Movies/ZRagy/` via `/zragy save`.

## Do not use this skill when
- The user wants still images (use `/zragy-banana`) or plain text chat/coding.
