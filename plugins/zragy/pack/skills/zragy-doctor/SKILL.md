---
name: zragy-doctor
description: Run ZRagy plugin, hook, MCP, account, and context diagnostics.
---

# /zragy-doctor

Handled instantaneously (0 local tokens) by `zragy-hook` (`PreInvocation`). Pass `--network` (`/zragy-doctor --network` or `/zragy doctor --network`) to probe live Gemini Web session auth. If called via MCP, pass `{"doctor": true}` (and optional `"network": true`) to `zragy_status`.

## Do not use this skill when
- The user only wants a brief relay ON/OFF summary without full diagnostics (use `/zragy-status`).
