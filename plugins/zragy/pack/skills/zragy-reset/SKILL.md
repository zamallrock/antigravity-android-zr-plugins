---
name: zragy-reset
description: Clear the bound Gemini Web conversation ID and start fresh.
---

# /zragy-reset

Handled instantaneously (0 local tokens) by `zragy-hook` (`PreInvocation`). Also works as `/zragy reset`.

## Do not use this skill when
- The user wants to keep the existing Gemini Web conversation context and only pause relay (use `/zragy-off`).
