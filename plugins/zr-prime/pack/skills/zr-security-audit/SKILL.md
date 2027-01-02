---
name: zr-security-audit
description: Structured application and CI/CD security audit runbook covering trust-boundary mapping, STRIDE threat modeling, OWASP checks (access control, IDOR, injection, path traversal, SSRF, crypto), supply chain hardening, and severity-ranked reporting. Use when running security audits, threat models, vulnerability assessments, or verifying auth/authz controls.
---

# ZR Security Audit

Conduct focused, evidence-backed security audits across application code, APIs, and CI/CD pipelines.

## Use this skill when

- Performing a security audit or risk assessment of a codebase, API, or branch
- Threat-modeling trust boundaries, authentication flows, or privilege elevation paths
- Reviewing access control, injection, path traversal, SSRF, cryptography, or session handling
- Hardening CI/CD permissions, dependencies, or supply chain controls

## Do not use this skill when

- Scanning for leaked tokens, configuring secret rotation, or setting up pre-commit secret guards (use `zr-secrets-guard`)
- Hardening Android Manifest, WebView, Keystore, or iOS Keychain implementation details (use `zr-mobile-security`)
- Reviewing general PR readability, performance, or style without a security audit scope (use `zr-code-review`)
- Performing intrusive testing on systems without explicit authorization

## Five-Step Audit Workflow

### 1. Scope, Assets, and Trust Boundaries

List:
- Entry points (HTTP routes, RPCs, CLI arguments, webhooks, IPC, file parsers)
- Sensitive assets (credentials, session tokens, PII, signing keys, financial/state mutations)
- Trust boundaries (unauthenticated public -> authenticated user -> admin -> host OS -> external services)
- Privileged sinks (SQL queries, shell commands, filesystem reads/writes, outbound HTTP fetches, template/HTML renderers)

### 2. Lightweight STRIDE Threat Model

For each boundary crossing, ask:
- **Spoofing:** Can a caller impersonate another user or skip signature/token verification?
- **Tampering:** Can payloads, IDs, paths, headers, or artifacts be modified in transit or at rest?
- **Repudiation:** Are security-critical actions (auth changes, deletes, admin actions) logged without leaking secrets?
- **Information Disclosure:** Do errors, stack traces, logs, or unauthenticated endpoints expose internal paths, PII, or secrets?
- **Denial of Service:** Are request sizes, timeouts, regexes, loops, uploads, and rate limits bounded?
- **Elevation of Privilege:** Can a regular user access admin endpoints, another tenant's records, or host execution?

### 3. Concrete Code and Config Audit Checklist

#### Access Control and Authentication
- Enforce authorization checks server-side on **every** state-changing and data-returning handler (check record ownership `record.ownerId === caller.id`, not only authentication).
- Reject `alg: "none"`, enforce expected JWT algorithms, and validate `iss`, `aud`, and `exp`.
- Compare API keys, webhook HMACs, and reset tokens in constant time (`crypto.timingSafeEqual` in Node, `hmac.compare_digest` in Python, `subtle::ConstantTimeEq` in Rust), never with `===` or `==`.
- Enforce CSRF protection on cookie-authenticated state mutations and set `HttpOnly`, `Secure`, and `SameSite` flags.

#### Injection and Path Traversal
- Use parameterized queries or prepared statements for every database query; never interpolate user input into SQL strings.
- Invoke subprocesses with argument arrays (never `shell: true` / `os.system` / string-interpolated shell commands).
- Prevent path traversal by resolving canonical paths and checking symlink targets for containment:
  - Node: `const base = fs.realpathSync(baseDir); const full = path.resolve(base, userInput); if (!full.startsWith(base + path.sep)) throw new Error("forbidden"); const real = fs.realpathSync(full); if (!real.startsWith(base + path.sep)) throw new Error("forbidden");`
  - Reject null bytes (`\0`), unexpected symlinks, and absolute user-supplied paths.
- Escape/encode untrusted values for the exact output context (HTML, attribute, URL, JS) and enforce CSP headers where applicable.

#### SSRF and Outbound Network Boundaries
- Allowlist allowed schemes (`https:` only unless explicitly required) and expected destination hosts when fetching user-supplied URLs.
- Resolve DNS and block loopback (`127.0.0.0/8`, `::1`), RFC1918 private ranges (`10.0.0.0/8`, `172.16.0.0/12`, `192.168.0.0/16`), link-local/cloud metadata (`169.254.169.254`), and re-validate every HTTP redirect target.
- Apply explicit connect/read timeouts and maximum response size limits.

#### Cryptography and Error Handling
- Hash passwords with Argon2id or bcrypt (never MD5, SHA-1, or unsalted SHA-256).
- Generate tokens and nonces with CSPRNG (`crypto.randomBytes`, `secrets.token_urlsafe`, `OsRng`).
- Keep TLS certificate verification enabled; return generic client errors while logging details safely server-side without credentials or PII.

### 4. Supply Chain and CI/CD Hardening

- Run dependency vulnerability checks when available (`cargo audit`, `npm audit --omit=dev`, `pip-audit`).
- Pin third-party GitHub Actions to full commit SHAs where practical and declare least-privilege workflow `permissions:` (default `contents: read`).
- Never interpolate untrusted PR titles, branch names, or issue bodies directly inside CI `run:` shell commands; pass them via environment variables.

### 5. Structured Audit Report Format

Report each confirmed finding with:

| Field | Requirement |
| --- | --- |
| **ID** | Sequential tag (`SEC-01`, `SEC-02`, ...) |
| **Severity** | `Critical`, `High`, `Medium`, or `Low` (based on exploitability and impact) |
| **Location** | Exact `file:line` and handler/function name |
| **Exploit Scenario** | Concrete input or request showing how the defect is triggered |
| **Remediation** | Minimal, concrete code or config fix |
| **Verification Check** | Command or test proving the exploit fails after remediation |

Note residual risks and checks that could not be run in the current environment.

### Severity Calibration and Anti-Over-Hardening

- Rank findings as `Critical` or `High` (`[blocking]`) only when backed by a concrete, reproducible exploit scenario or a confirmed secret leak in tracked files or release artifacts.
- Rank defense-in-depth suggestions, theoretical gaps without an exploit path, and minor hygiene items as `Low` / `[advisory]` (non-blocking).
- Verify every recommended network, parser, or auth restriction against real user workflows (regional SSO/auth domains, 2FA/CAPTCHA sub-frames, valid query characters) so hardening never breaks production sign-in or core features.

## Safety

- Audit only authorized local code, repos, and test environments; do not run intrusive tests against production without written approval.
- Never print live secrets, tokens, or PII in audit findings; redact to short non-sensitive prefixes or placeholders.
