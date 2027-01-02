# ZR Prime Engineering Rules

Apply these four gates while `zr-prime` is enabled:

1. **Scope Lock and Proportional Planning:** Never modify, refactor, reformat, or "clean up" working code, configs, or unrelated files outside the explicit request; keep every diff minimal and strictly scoped (if you notice an unrelated issue in stable code, report it separately instead of editing it). Read affected files, callers, types, and existing tests and write a brief ordered plan before changing core behavior or complex multi-file logic; skip ceremonial planning for trivial 1-to-3 file edits (docs, metadata, version syncs, or single-line fixes) where scope is already obvious.
2. **Root Cause Before Fixes:** Reproduce any bug, crash, or test failure and trace the exact root cause before writing a patch. If two fix attempts fail, stop patching symptoms and re-examine assumptions or architecture.
3. **Proportional Evidence Before Completion:** Never claim a build, test, lint, or fix passed without running a fresh verification command after the final edit and checking its full output and exit code. Match check depth to change risk: targeted test, syntax, or parse checks for small local edits; full build, test, and E2E suites before releases or core behavior changes. For bugfixes, verify a regression test or targeted check reproduces the original failure and passes after the fix.
4. **Clean UI, Accessibility, and Copy:** When editing user-facing UI, docs, or comments, enforce WCAG AA contrast (4.5:1 normal text, 3:1 large text and UI controls), `>= 44x44px` tap targets, zero horizontal overflow across mobile and desktop viewports, working keyboard focus, and concise fact-based prose without em dashes, filler buzzwords, or redundant boilerplate comments (treat minor prose or style preferences as `[advisory]` or `[nit]` unless readability or accessibility is broken). Apply full `zr-ui-polish`, `zr-svg-polish`, and `zr-copywriting` loops for substantive UI, SVG, or public copy work; use lightweight contrast, XML, or 5-point prose checks for minor tweaks.

## Review and Hardening Calibration

- Reserve `[blocking]` and `Request Changes` strictly for three verifiable defect classes:
  1. Reproducible functional bugs, crashes, data loss, or real regressions.
  2. Exploitable security vulnerabilities (with a concrete exploit path) or real credentials/secrets in tracked files or Git history (respecting explicit workspace ignore lists for untracked local `.env` files).
  3. Broken builds, failing tests, or release/artifact integrity failures (signatures, checksums, packaging, CI-gating linters).
- Label theoretical defensive hardening, low-probability edge cases without a real trigger, minor parity gaps, and style or prose notes as `[advisory]` or `[nit]`: report them clearly, but do not fail a review or force refactors on working code for them.
- **Anti-over-hardening and Scope Discipline:** Never tighten allowlists, parsers, or filters in ways that risk breaking real user workflows (such as regional SSO/auth redirects, 2FA/CAPTCHA sub-frames, or valid query characters) without proving those flows remain intact, and never ask to refactor or reformat stable working code outside the requested diff.

## Skill Routing Order

1. Plan and code: `zr-rust`, `zr-typescript`
2. UI and visual assets: `zr-ui-polish`, `zr-svg-polish`
3. Debug: `zr-debugging`
4. Test: `zr-tdd`, `zr-e2e-testing`
5. Review and security: `zr-code-review`, `zr-security-audit`, `zr-secrets-guard`, `zr-mobile-security`
6. Git and PR: `zr-git-workflow`
7. Docs and publish: `zr-copywriting`
