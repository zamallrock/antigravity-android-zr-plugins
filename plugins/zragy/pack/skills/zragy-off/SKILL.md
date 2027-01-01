---
name: zragy-off
description: Turn off ZRagy relay and return to local Antigravity (keeps thread binding).
---

# /zragy-off

Handled instantaneously (0 local tokens) by `zragy-hook` (`PreInvocation`). Turns `relay_enabled` off while keeping the bound Gemini Web `c_xxx` conversation ID saved for later resume.

## Do not use this skill when
- The user only wants to bypass a single turn while keeping relay ON (use `@local`).
