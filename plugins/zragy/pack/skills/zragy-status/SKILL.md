---
name: zragy-status
description: Show ZRagy relay status, active account, model, daily count, and binding.
---

# /zragy-status

Handled instantaneously (0 local tokens) by `zragy-hook` (`PreInvocation`). Also works as `/zragy status`. Run `/zragy doctor` (or `zragy_status` with `{"doctor": true}`) for full environment diagnostics.

## Do not use this skill when
- The user asks to switch accounts, sync models, or change relay mode.
