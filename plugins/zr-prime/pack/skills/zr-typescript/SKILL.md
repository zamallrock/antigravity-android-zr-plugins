---
name: zr-typescript
description: Strict TypeScript engineering runbook covering strict tsconfig baselines, runtime boundary validation without any or blind casts, discriminated unions with exhaustive checks, safe async error handling, and cross-platform ESM/CJS module compatibility. Use when designing, implementing, refactoring, or hardening TypeScript applications, libraries, or shared type contracts.
---

# ZR TypeScript

Write strict, self-documenting TypeScript that catches state and boundary bugs at compile time and validates untrusted input at runtime.

## Use this skill when

- Designing shared TypeScript types, API contracts, schemas, or module architectures
- Removing `any`, unsafe `as` casts, or fragile optional chaining across a codebase
- Fixing complex generic, conditional, mapped, or inference errors under strict mode
- Hardening Node.js, browser, React, or cross-platform TypeScript builds

## Do not use this skill when

- Investigating an unexplained runtime bug or crash before identifying root cause (use `zr-debugging` first)
- Writing browser user-journey E2E tests (use `zr-e2e-testing`)
- Reviewing an existing diff without changing code (use `zr-code-review`)
- Implementing pure JavaScript with no TypeScript compiler or type-checking step

## Strict Compiler Baseline

Enable these flags in `tsconfig.json` whenever starting a project or tightening an existing package:

```json
{
  "compilerOptions": {
    "strict": true,
    "noUncheckedIndexedAccess": true,
    "exactOptionalPropertyTypes": true,
    "noImplicitOverride": true,
    "noFallthroughCasesInSwitch": true,
    "verbatimModuleSyntax": true
  }
}
```

Apply the full strict baseline to new packages or opted-in modules. On existing repositories, adopt strict flags incrementally per package or override file and never enable disruptive flags (`exactOptionalPropertyTypes`, `noUncheckedIndexedAccess`) globally or rewrite working legacy files outside the requested task.

## Engineering Rules

### 1. Eliminate `any` and Blind `as` Assertions

- Treat all external data (`JSON.parse`, `fetch().json()`, `process.env`, IPC payloads, DOM/storage reads, `catch` errors) as `unknown`.
- Narrow `unknown` with explicit type guards (`function isRecord(v: unknown): v is Record<string, unknown>`) or a runtime schema validator before reading fields.
- Do not silence compiler errors with `as SomeType`, `as unknown as Target`, or `!` non-null assertions unless an invariant is checked immediately above (and documented if non-obvious).
- Prefer `satisfies` over type annotations or casts when you want to validate an object literal shape while preserving inferred literal types.

### 2. Discriminated Unions and Exhaustive Checks

Model finite states and command payloads with discriminated unions instead of bags of optional booleans:

```ts
type ParseResult<T> =
  | { ok: true; value: T }
  | { ok: false; error: string };

function assertNever(value: never): never {
  throw new Error(`Unhandled variant: ${String(value)}`);
}
```

Call `assertNever(state)` in the `default` branch of `switch` statements so adding a new union member breaks compilation until every handler covers it.

### 3. Safe Array Access, Async Calls, and Error Handling

- Under `noUncheckedIndexedAccess`, handle `undefined` from `arr[i]` and `record[key]` explicitly instead of assuming entries exist.
- Always check `response.ok` after `fetch()` before parsing the body, and verify HTTP status and content type before casting JSON.
- Catch errors as `unknown` (`catch (err: unknown)`), narrow with `err instanceof Error`, and preserve error cause (`new Error("context", { cause: err })`).
- Avoid floating promises (unawaited async calls without explicit `.catch(...)` or `void` intent) and attach abort timeouts (`AbortSignal.timeout(ms)`) to network calls.

### 4. Cross-Platform Module Compatibility (Desktop & Android)

- Use `import type { Foo } from "./types.ts"` for type-only imports (`verbatimModuleSyntax` compatibility and clean type-stripping execution in modern Node.js). When running `.ts` directly under Node type-stripping, avoid TypeScript-only runtime syntax such as `enum`, `namespace`, and constructor parameter properties.
- Use explicit relative extensions when targeting `moduleResolution: "NodeNext"` or native Node TypeScript execution.
- Wrap `JSON.parse` in a tiny helper returning `unknown` (for example `function parseJsonUnknown(raw: string): unknown { return JSON.parse(raw); }`) if strict ESLint flags direct `const x: unknown = JSON.parse(...)` under `no-unsafe-assignment`.
- Use `node:path` (`path.join`, `path.resolve`, `path.sep`) instead of hardcoded `/` or `\` string concatenation so code works on Windows, macOS, Linux, and Android.
- Use `node:crypto`, `node:fs/promises`, and `node:os` standard APIs rather than spawning shell commands for file or path manipulation.

### 5. Verification Ladder

Run the applicable checks fresh after the final edit:

```bash
# Type check (when tsc is installed)
npx tsc --noEmit

# Native Node.js test runner (Node 22+ supports type-stripped .ts directly)
node --test path/to/file.test.ts

# Project test and lint scripts (when configured in package.json)
npm test
npm run lint
```

Verify both valid inputs and malformed/missing/boundary inputs (null, empty array, wrong field type, HTTP non-2xx, out-of-bounds index). If `tsc` is not installed in a constrained environment (such as standalone Android Node), report that explicitly and still run `node --test` plus static checks for `any`, blind `as`, unchecked index access, and unhandled union cases.

## Safety

- Do not disable rules with broad `// @ts-nocheck`, `// @ts-ignore`, or `eslint-disable` comments; use targeted `// @ts-expect-error` with a brief explanation only inside negative type tests.
- Never trust unvalidated runtime JSON just because a TypeScript interface describes it. TypeScript types disappear at runtime.
