---
name: zr-tdd
description: Enforce test-driven development (RED-GREEN-REFACTOR), anti-rationalization guardrails, and fresh command-output verification before claiming work complete. Use when implementing new features, fixing bugs with regression tests, or validating commit readiness across Rust, TypeScript, Python, or shell projects.
---

# ZR TDD and Verification

Write one failing test first, implement the minimal passing code, refactor while green, and run fresh verification commands after the final edit before making any completion claim.

## Use this skill when

- Implementing new features or changing executable behavior
- Adding a regression test to prevent a diagnosed bug from returning
- Refactoring logic where external behavior must stay identical
- Verifying build, typecheck, lint, and test readiness before committing

## Do not use this skill when

- Investigating an unknown bug before the root cause is identified (use `zr-debugging` first)
- Writing browser or multi-page user-journey end-to-end suites (use `zr-e2e-testing`)
- Making pure prose or documentation edits with no executable code or validation scripts (use `zr-copywriting`)
- Making trivial 1-to-5 line config, metadata, version-sync, or obvious single-site fixes where a direct targeted check or smoke command already proves correctness
- Running read-only questions or one-line inspections with no edits

## Four-Step Loop

### 1. RED: Write One Failing Test First

- Write a minimal test specifying a single real behavior or the exact bug condition.
- Test real code paths through public interfaces; mock only true external boundaries (network, clock, payment APIs).
- Run the targeted test command and confirm it **fails for the expected missing behavior or assertion** (including `NotImplementedError` / `todo!()` on an intentional stub, but never a syntax error, missing import, or typo).

### 2. GREEN: Write the Minimal Code to Pass

- Write only enough code to make the failing test pass and satisfy the stated requirement.
- Avoid speculative options, extra abstractions, or unrelated edits (strict Scope Lock: never modify or reformat stable working code outside the task).
- Re-run the targeted test and verify exit code `0`.

### 3. REFACTOR: Clean Up While Green

- Remove duplication, clarify naming, and simplify branching only inside touched code after tests pass; do not refactor untouched stable modules.
- Preserve behavior strictly; re-run the relevant test suite after every refactor edit.

### 4. VERIFY: Fresh Evidence Gate

- Run the full relevant verification command(s) **fresh after the final edit** (earlier runs do not count).
- Read the complete output, exit code, and pass/fail/skip counts.
- Report exact observed command results before claiming anything is fixed, passing, or ready.

## Verification Evidence Table

| Claim | Required fresh evidence | Insufficient shortcut |
| --- | --- | --- |
| Bug fixed | Repro check or regression test failed before fix and passes after | Code looks correct on inspection |
| Tests pass | Fresh test command exit `0` with exact pass/fail count | Run executed before the last edit |
| Build succeeds | Fresh build command exit `0` | Typecheck or linter passed alone |
| Regression prevented | Test verified to fail when fix is absent and pass when present | Test written after fix and never seen red |
| Requirements met | Every requirement checked against code and runtime output | Partial spot-check only |
| Ready for commit | Tests, lint/typecheck, and `git diff` reviewed clean | Unverified assumption |

## Anti-Rationalization Guardrails

| Shortcut to reject | Required action |
| --- | --- |
| "Logic fix is too small to test" | Add one focused test or targeted repro assertion for executable behavior changes (docs, metadata, and trivial config edits only need a direct parse/smoke check) |
| "I will write tests after implementing" | For new business logic and non-trivial bugfixes, write the failing test first so failure behavior is actually proven |
| "Tests passed before my final cleanup" | Re-run fresh after the final edit before reporting green |
| "Looks green because it did not crash" | Assert exact expected values, error paths, and edge cases |

## Cross-Stack Test Commands

| Stack | Targeted run | Full suite |
| --- | --- | --- |
| Rust | `cargo test <test_name>` | `cargo test` |
| Node / TypeScript | `node --test path/to/file.test.ts` (or `npx vitest run <file>`) | `npm test` |
| Python | `python3 -m unittest tests.test_mod.TestCls.test_case` | `python3 -m unittest discover` (or `pytest`) |
| Shell / CLI | `bash tests/test_case.sh` checking exit code & stdout/stderr | Run full test script with `set -euo pipefail` |

## Safety

- Never fabricate, omit, or assume passing verification output.
- Never weaken assertions, skip failing tests, or delete checks just to produce exit code `0`.
- Isolate test data inside temporary directories (`mktemp -d`, `tempfile.TemporaryDirectory`, `std::env::temp_dir()`) instead of touching user configs or production data.
