---
name: zr-debugging
description: Four-phase systematic root-cause debugging, failure isolation, and cross-stack diagnostics (Rust, Node/TypeScript, Python, shell on Desktop and Android Bionic). Use when investigating reproducible bugs, crashes, panics, failing tests, or performance regressions before proposing fixes.
---

# ZR Debugging

Trace the exact root cause with repeatable evidence before changing production code.

## Use this skill when

- Tracking down reproducible bugs, crashes, panics, or failing tests
- Investigating flaky timing issues, performance regressions, or unexpected runtime behavior
- Debugging stack traces, exit codes, permission errors, or environment mismatches
- Diagnosing why a previous patch failed to resolve a symptom

## Do not use this skill when

- Building a new feature with no existing defect (use `zr-tdd`, `zr-rust`, or `zr-typescript`)
- Performing a static diff or PR review without a failing runtime symptom (use `zr-code-review`)
- Searching Git history alone or recovering deleted commits/branches (use `zr-git-workflow`)
- There is no observable symptom, log, exit code, or reproducible input to examine

## Four-Phase Protocol

Follow all four phases in order. Do not edit source code to fix a bug until Phase 2 confirms the root cause.

### Phase 1: Reproduce and Gather Evidence

- Read the complete error message, stack trace, and exit code (do not truncate the bottom or top frames).
- Capture exact reproduction command, inputs, runtime versions, environment variables, and recent `git diff` changes.
- Confirm the failure reproduces reliably. Reduce inputs to the smallest failing case.

### Phase 2: Trace and Isolate Root Cause

- Trace the bad value backward from the crash/assertion site to where it originated across function, config, I/O, or async boundaries.
- Narrow down with binary search (commenting/bisecting or `git bisect`), targeted temporary logs, or a debugger rather than speculative multi-file edits.
- Compare the failing path against a working counterpart in the same codebase to locate the exact divergence.

### Phase 3: Single Hypothesis and Minimal Fix

- State one falsifiable hypothesis explaining the root cause and why it produces the observed symptom.
- Change one variable at a time and apply the smallest fix at the source of the defect (not a defensive band-aid at the crash site).
- **Stop-and-rethink rule:** if two fix attempts fail, stop patching symptoms, revert speculative edits, and re-examine your assumptions or architecture before trying a third approach.

### Phase 4: Verify Fix and Add Regression Check

- Re-run the exact Phase 1 reproduction command and confirm exit code `0` and expected output.
- Add or update a regression test that fails without the fix and passes with it.
- Remove all temporary debug logs, `dbg!()` calls, breakpoints, or scratch files before finishing.

## Cross-Stack Diagnostic Commands

| Stack | Quick diagnostic command |
| --- | --- |
| Rust | `RUST_BACKTRACE=1 cargo test <name> -- --nocapture` (or `dbg!(&val)` temporarily) |
| Node / TypeScript | `node --trace-warnings --inspect-brk script.mjs` or `console.trace("label")` |
| Python | `python3 -X faulthandler script.py` or `python3 -m pdb script.py` |
| Desktop / Android shell | Check `env`, exact binary path (`command -v`), file mode (`ls -la`), and exit code (`echo $?`); on Android Bionic verify `PREFIX`, `TMPDIR`, `SSL_CERT_FILE`, and no `/bin/sh` dependency |

## Output Format (Root-Cause Report)

Report findings concisely using these five fields:

1. **Symptom:** Exact observed error message, wrong output, or exit code.
2. **Repro Command:** Minimal command that reproduced the failure.
3. **Root Cause:** Specific `file:line` and mechanism explaining why it failed.
4. **Minimal Fix:** Exact source change made (and why it targets the cause, not the symptom).
5. **Regression Verification:** Repro command output after fix plus regression test command/result (exit code and counts).

## Safety

- Do not mask failures with empty `catch`/`except` blocks, weakened assertions, or skipped tests.
- Never run destructive debug commands against production databases, live user data, or shared config files.
- Scrub tokens, cookies, and private keys before printing diagnostic logs or environment dumps.

## Resources

- `resources/implementation-playbook.md` for differential debugging tables, Rust/TS/Python/Go debugger snippets, and intermittent/performance debugging checklists.
