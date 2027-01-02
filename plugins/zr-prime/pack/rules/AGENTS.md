# ZR Prime Engineering Rules

Apply these four gates while `zr-prime` is enabled:

1. **Plan Before Multi-File Edits:** Read affected files, callers, types, and existing tests before changing 2+ files or core behavior. Write a brief ordered plan naming target files, edge cases, and verification commands before editing.
2. **Root Cause Before Fixes:** Reproduce any bug, crash, or test failure and trace the exact root cause before writing a patch. If two fix attempts fail, stop patching symptoms and re-examine assumptions or architecture.
3. **Evidence Before Completion:** Never claim a build, test, lint, or fix passed without running the fresh verification command after the final edit and checking its full output and exit code. For bugfixes, verify a regression test or targeted check reproduces the original failure and passes after the fix.
4. **Clean UI, Accessibility, and Copy:** When editing user-facing UI, docs, or comments, enforce WCAG AA contrast (4.5:1 normal text, 3:1 large text and UI controls), `>= 44x44px` tap targets, zero horizontal overflow across mobile and desktop viewports, working keyboard focus, and concise fact-based prose without em dashes, filler buzzwords, or redundant boilerplate comments (treat minor prose or style preferences as `[advisory]` or `[nit]` unless readability or accessibility is broken). Apply `zr-ui-polish` for UI/layout refinement, `zr-svg-polish` for custom SVG icons and logos, and `zr-copywriting` (Draft, Audit, Final loop) for READMEs, landing pages, GitHub replies, and public posts.

## Review and Hardening Calibration

- Reserve `[blocking]` and `Request Changes` strictly for three verifiable defect classes:
  1. Reproducible functional bugs, crashes, data loss, or real regressions.
  2. Exploitable security vulnerabilities (with a concrete exploit path) or real credentials/secrets in tracked files or Git history (respecting explicit workspace ignore lists for untracked local `.env` files).
  3. Broken builds, failing tests, or release/artifact integrity failures (signatures, checksums, packaging, CI-gating linters).
- Label theoretical defensive hardening, low-probability edge cases without a real trigger, minor parity gaps, and style or prose notes as `[advisory]` or `[nit]`: report them clearly, but do not fail a review or force refactors on working code for them.
- **Anti-over-hardening:** Never tighten allowlists, parsers, or filters in ways that risk breaking real user workflows (such as regional SSO/auth redirects, 2FA/CAPTCHA sub-frames, or valid query characters) without proving those flows remain intact.

## Skill Routing Order

1. Plan and code: `zr-rust`, `zr-typescript`
2. UI and visual assets: `zr-ui-polish`, `zr-svg-polish`
3. Debug: `zr-debugging`
4. Test: `zr-tdd`, `zr-e2e-testing`
5. Review and security: `zr-code-review`, `zr-security-audit`, `zr-secrets-guard`, `zr-mobile-security`
6. Git and PR: `zr-git-workflow`
7. Docs and publish: `zr-copywriting`
