---
name: zr-e2e-testing
description: End-to-end testing runbook covering user-journey scope, accessible locator hierarchy, deterministic waiting without fixed sleeps, responsive mobile/desktop layout assertions, headless Desktop and Android Chrome execution, and flake triage. Use when writing, running, or stabilizing browser, HTTP/UI, or full-stack E2E tests.
---

# ZR E2E Testing

Build deterministic, isolated end-to-end checks that verify real user journeys across desktop and mobile viewports without brittle selectors or timing hacks.

## Use this skill when

- Writing or updating browser/UI end-to-end tests (Playwright, Cypress, headless Chromium, or HTTP + DOM verification scripts)
- Testing critical multi-step user flows, forms, auth redirects, or real API error handling
- Verifying responsive layout (no horizontal overflow on mobile and desktop) and baseline accessibility roles/contrast
- Diagnosing flaky E2E tests or configuring CI E2E artifacts (traces, screenshots, videos)

## Do not use this skill when

- Testing pure function logic, parsing, or isolated modules (use `zr-tdd`)
- Investigating a single backend crash or non-UI bug before root cause is clear (use `zr-debugging`)
- Auditing authentication/OWASP architecture or mobile WebView/Manifest settings (use `zr-security-audit` or `zr-mobile-security`)

## Core Workflow

### 1. Define Critical Journeys Only

Keep E2E focused on high-value user flows (sign-in, core CRUD submit, checkout, error recovery, navigation). Push combinatorial edge cases down to fast unit/integration tests (`zr-tdd`).

### 2. Locator Priority Hierarchy

Pick resilient locators in this exact order:

1. Semantic ARIA role and accessible name (`getByRole('button', { name: 'Save' })`)
2. Form label association (`getByLabel('Email')`)
3. Explicit test contract attribute (`getByTestId('order-total')` / `data-testid`)

Avoid brittle styling classes (`.btn-primary.active`), auto-generated CSS hashes, or deep DOM paths (`div > ul > li:nth-child(3)`).

### 3. Deterministic Waiting (Zero Fixed Sleeps)

- Never use `waitForTimeout(3000)` or `sleep` to wait for UI transitions or network responses.
- Wait on explicit conditions: target URL, matching HTTP response promise, or auto-retrying visibility/enabled assertions (`expect(locator).toBeVisible()`).
- Ensure tests pass when run concurrently and in random order.

### 4. Isolation and Teardown

- Provision unique per-test data (unique IDs/emails, ephemeral port `0` or dedicated test DB).
- Clean up created servers, browser processes, temp directories, and test records inside `finally` / teardown hooks even when an assertion fails.
- Never depend on state left behind by an earlier test.

### 5. Cross-Platform Headless Execution & Responsive Gate

- **Desktop & CI (macOS, Linux, Windows):** capture `trace: 'on-first-retry'` and `screenshot: 'only-on-failure'`; forbid `.only` in CI (`forbidOnly: !!process.env.CI`).
- **Android / sandboxed Linux Chromium:** pass `--no-sandbox --disable-gpu --disable-dev-shm-usage` when launching headless Chrome/Chromium so containerized or unrooted sandboxes do not fail on shared memory or namespace limits.
- **Responsive Overflow Check:** assert `document.documentElement.scrollWidth <= document.documentElement.clientWidth` at both mobile (`375x812`) and desktop (`1280x720`) viewports, and confirm primary interactive controls are at least `44x44px` on mobile.
- **Local HTTP smoke checks (when Playwright/Cypress are absent):** bind a test server on `127.0.0.1` port `0`, assert HTTP status/headers/HTML accessibility attributes and CSS overflow rules, and always shut down the server in `try/finally`. Note that HTTP/HTML checks do not execute inline JS handlers or compute rendered layout boxes; pair with headless Chromium (`--headless --dump-dom` or CDP) when interactive DOM state or real `scrollWidth` / bounding-box checks are required.

### 6. Flake Triage Protocol

When an E2E test fails intermittently:

1. Reproduce by running the single test 3 to 5 times in a row (for example, `--repeat-each=5`).
2. Inspect the trace, network log, and DOM snapshot at failure time.
3. Classify the cause: unawaited network race, shared mutable state, brittle selector, viewport race, or animation timing.
4. Fix the root cause (proper wait, unique data, stable locator). Do not "fix" flakiness by raising retries or adding `sleep`.

## Safety

- Never point destructive E2E suites (deletes, payments, signups) at production systems or real user accounts.
- Scrub cookies, auth tokens, and PII from saved CI logs, traces, and screenshots.

## Resources

- `resources/implementation-playbook.md` for Playwright and Cypress templates, Page Object Model, network interception, sharding, and `@axe-core/playwright` snippets.
