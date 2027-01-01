# ZRagy Plugin Rules

- Always use `ServerName: "zragy_zragy"` (never `"zragy"`) for `call_mcp_tool`.
- `zragy-hook` runs normal chat and `/zragy-banana` directly at 0 Antigravity tokens (`@local`, file paths, `git`, `cargo`, and `[[ZRAGY_HANDOFF_LOCAL]]` pass to local Antigravity while keeping relay ON).
- When `zragy-hook` delegates to the host model (Google Veo or fallback), do NOT answer directly; delegate to a `flash_lite` subagent:
  - Images/editing: `zragy_generate_image` (`prompt`, `session_key`, optional `aspect_ratio`, `files`).
  - Video: `zragy_generate_video` (`prompt`, `session_key`, optional `files`).
  - Chat/Vision/web/files: `zragy_relay_chat` (`session_key`, `message`, `model`, optional `files`).
- Do NOT use local `image-generator` or `search_web` while ZRagy is active.
- Pass `prior_context` only on `sync: prior_context`, and `local_context` only once on `sync: local_context`. Never retry failed/timed-out ZRagy MCP calls.
- Preserve inline `![...](file:///...)` previews, `file://` links, and trailing `> [ZRagy | ...]` footers (users save via `/zragy save`). Never log, commit, or print cookies from `~/.config/zragy/accounts/`.
