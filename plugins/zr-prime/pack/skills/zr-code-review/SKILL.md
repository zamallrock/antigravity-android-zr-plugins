---
name: zr-code-review
description: Structured four-pass pull request and git diff review protocol covering context, correctness, edge cases, security escalation, performance, and test quality with clear severity labels and actionable verdict output. Use when reviewing PRs, diffs, branches, or code quality before merge without editing the code yourself.
---

# ZR Code Review

Review code changes systematically so real bugs, edge-case regressions, security gaps, and missing tests are caught with clear severity and actionable fixes.

## Use this skill when

- Reviewing pull requests, staged diffs, commit ranges, or branch changes before merge
- Establishing team review standards or checking architectural fit of a proposed patch
- Auditing a diff for correctness, boundary bugs, performance traps, or test quality

## Do not use this skill when

- Implementing features or modifying the reviewed code directly (use `zr-rust`, `zr-typescript`, or `zr-tdd`)
- Running a deep OWASP threat model across an entire system (use `zr-security-audit`)
- Performing dedicated credential leak scanning or rotation (use `zr-secrets-guard`)
- Hardening Android Manifest, WebView, or mobile storage code (use `zr-mobile-security`)
- Debugging a failing runtime trace before a diff exists (use `zr-debugging`)

## Four-Pass Review Protocol

1. **Pass 1: Context and Scope**
   - Read the PR description, linked requirement/issue, and test/CI status.
   - Check diff scope and Scope Lock: flag unrelated refactors, unrequested edits to stable working code, or oversized diffs (>400 lines) that hide risk (tag as `[blocking]` if unrequested edits alter locked behavior or risk regressions; `[advisory]` for harmless drift).
   - Confirm files live in the expected directories with no leftover debug files or scratch artifacts.

2. **Pass 2: Correctness and Edge Cases**
   - Trace control flow for empty inputs, `null`/`undefined`, zero/negative values, off-by-one bounds, duplicate entries, and partial failures.
   - Verify error handling propagates context rather than silently swallowing failures.
   - Check concurrency safety: shared mutable state, lock ordering, unawaited promises, race conditions, and resource cleanup (`defer` / `finally` / `Drop`).

3. **Pass 3: Security, Performance, and Maintainability**
   - Security quick-check: parameterized SQL, no shell interpolation, canonical path checks, authz on state changes, no hardcoded secrets. Escalate full findings to `zr-security-audit`, `zr-secrets-guard`, or `zr-mobile-security`.
   - Performance: N+1 queries, unbounded loops/allocations, blocking I/O in async paths, unnecessary clones/re-renders.
   - Maintainability: skip formatting bikeshedding already enforced by linters; flag misleading names, duplicated business logic, or dead code.
   - Anti-over-hardening: before requesting a stricter filter, parser, or allowlist, verify it will not break real user workflows (such as regional auth/SSO redirects, 2FA sub-frames, or valid query characters), and do not ask to refactor stable passing code for theoretical hardening or style preference.

4. **Pass 4: Test Quality and Evidence**
   - Confirm tests assert observable behavior rather than private implementation details.
   - Verify bugfixes include a regression test covering the failing case.
   - Check determinism (no fixed sleeps, no external network coupling, isolated fixtures).

## Severity Rubric

Tag every finding with exactly one bracketed label:

- `[blocking]` Must fix before merge (`Request Changes`), strictly limited to three verifiable categories: (1) reproducible functional bug, crash, data loss, or broken contract/regression; (2) exploitable security vulnerability with a concrete exploit path, or real secret/credential in tracked files or history; (3) failing build, failing test/CI check, missing regression test for a confirmed bugfix, or broken release/artifact integrity (signatures, checksums, packaging).
- `[advisory]` Non-blocking improvement worth applying or tracking at the author's discretion (defensive hardening without an exploit path, rare theoretical edge cases, performance tweaks, minor parity gaps, error-message clarity). Never triggers `Request Changes`.
- `[nit]` Optional naming, formatting, or prose polish; never blocks merge.
- `[question]` Clarification needed on intent, assumptions, or tradeoff.

## Required Output Format

```markdown
## Summary
One to three sentences stating what the change does and the overall risk.

## Findings

### [blocking]
- `file:line`: Defect description, failure/exploit impact, and concrete fix.

### [advisory]
- `file:line`: Non-blocking suggestion, rationale, and optional fix.

### [nit]
- `file:line`: Brief optional suggestion.

### [question]
- `file:line`: Specific clarification needed.

## Test and Verification Notes
- What tests/checks are present, missing, or unverified.

## Verdict
Approve | Comment | Request Changes
```

Omit empty severity subsections only when there are zero findings in that tier, and explicitly write "None found." under `[blocking]` when approving.

## Safety

- Do not approve a diff with unresolved `[blocking]` defects or unverified claims about passing checks.
- Never return `Request Changes` when `[blocking]` is empty ("None found."); return `Approve` (or `Comment` only when an unresolved `[question]` prevents sign-off).
- Focus feedback on code behavior, evidence, and concrete fixes rather than personal criticism.

## Resources

- `resources/implementation-playbook.md` for language-specific review patterns (Rust, TypeScript, Python), feedback framing, and PR review templates.
