<p align="center">
  <img src="assets/logo.svg" width="96" height="96" alt="ZR Prime logo">
</p>

<h1 align="center">ZR Prime</h1>

<p align="center">
  <strong>English</strong> | <a href="README.id.md">Bahasa Indonesia</a>
</p>

<p align="center">
  Four always-on engineering rules and 13 <code>zr-*</code> skills for <strong>Antigravity Desktop</strong> (macOS, Linux, Windows) and <strong>Antigravity ZR (Android)</strong>.
</p>

<p align="center">
  <img src="https://img.shields.io/badge/skills-13%20zr--*-6D28D9" alt="13 zr-* skills">
  <img src="https://img.shields.io/badge/Desktop%20%2B%20Android-compatible-0E7490" alt="Desktop and Android compatible">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-Apache%202.0-FBBF24" alt="Apache 2.0 License"></a>
</p>

---

ZR Prime ships as a plain bundle of Markdown rules, skill runbooks, JSON metadata, and an SVG logo. There are no compiled binaries, no shell hooks, and no runtime setup scripts, so the exact same folder installs on Desktop and Android.

I built it because I wanted the agent to stop patching symptoms and claiming tests passed without running them. Every skill focuses on steps that actually hold up during real coding, UI cleanup, review, and release work.

## Install

### Antigravity Desktop (macOS, Linux, Windows)

Install from GitHub with the CLI:

```bash
agy plugin install https://github.com/zamallrock/zr-prime
```

If you prefer copying the folder by hand, place `plugin.json` directly inside the target directory (not nested under `zr-prime/zr-prime/`), then restart Antigravity Desktop:

| Platform | Target path |
| :--- | :--- |
| macOS / Linux | `~/.gemini/config/plugins/zr-prime/` |
| Windows | `%USERPROFILE%\.gemini\config\plugins\zr-prime\` |

On macOS and Linux, keep directory permissions at `0700` and file permissions at `0600`.

### Antigravity ZR (Android)

Open **Plugins > Marketplace > Built for Antigravity ZR** and tap **Add** on **ZR Prime**. It activates right away with no extra downloads or setup commands.

If copying manually on Android, place the folder at `$HOME/.gemini/config/plugins/zr-prime/` with modes `0700` for directories and `0600` for files.

## Always-on rules (`rules/AGENTS.md`)

These four rules stay active whenever ZR Prime is enabled:

1. **Scope lock and proportional planning:** never touch or refactor working code outside the request; read affected files and write a short ordered plan before complex multi-file or core behavior changes, skipping ceremonial planning for trivial 1-to-3 file edits.
2. Reproduce a bug or failing test and trace its root cause before editing code. Stop and rethink assumptions after two failed fix attempts.
3. Run fresh verification commands after the final edit and report the real output and exit code before saying anything is done, matching depth to risk (targeted checks for small edits; full build, test, and E2E suites before releases or core changes).
4. Keep user-facing UI readable and accessible (WCAG AA contrast, `>= 44x44px` tap targets, zero horizontal overflow across mobile and desktop, working keyboard focus). Use full `zr-ui-polish`, `zr-svg-polish`, and `zr-copywriting` passes for substantive changes, and lightweight contrast, XML, or 5-point prose checks for minor tweaks.

Severity and scope stay calibrated: `[blocking]` and `Request Changes` apply only to reproducible functional bugs/regressions, exploitable security flaws or tracked secret leaks, and broken builds/tests/release integrity. Theoretical hardening, rare edge cases, and style notes stay `[advisory]` or `[nit]`, and reviews avoid over-hardening filters or unrequested refactors on stable code.

## Workflow order and skills (13)

The Antigravity UI lists skill folders alphabetically. In daily work, follow this seven-stage order from implementation through release:

1. **Plan and code:** `rules/AGENTS.md`, `zr-rust`, `zr-typescript`
2. **UI and visual assets:** `zr-ui-polish`, `zr-svg-polish`
3. **Debug:** `zr-debugging`
4. **Test:** `zr-tdd`, `zr-e2e-testing`
5. **Review and security:** `zr-code-review`, `zr-security-audit`, `zr-secrets-guard`, `zr-mobile-security`
6. **Git and PR:** `zr-git-workflow`
7. **Docs and publish:** `zr-copywriting`

| Stage | Skill | Scope |
| :---: | :--- | :--- |
| 1 | `zr-rust` | Typed error handling (`thiserror` or std `Display + Error`), ownership and `unsafe` invariants, Tokio async pitfalls, Desktop and Android ARM64 builds, and Cargo checks |
| 1 | `zr-typescript` | Strict `tsconfig` flags, `unknown` boundary narrowing without `any` or blind casts, discriminated unions with `assertNever`, safe async error handling, and ESM/CJS compatibility |
| 2 | `zr-ui-polish` | Three-tier UI triage, `4px` spacing rhythm, neutral surfaces, WCAG AA contrast checker (Python stdlib), `>= 44x44px` mobile targets, localization/RTL logical CSS, and desktop/mobile Chromium verification |
| 2 | `zr-svg-polish` | Original `24x24` UI icons and `512x512` logos, optical balance, `currentColor` theming, unique `<defs>` IDs, Python stdlib XML/security validator, and light/dark multi-size contact sheets |
| 3 | `zr-debugging` | Four-phase root-cause debugging across Rust, Node/TypeScript, Python, and shell on Desktop and Android Bionic, with a five-field root-cause report |
| 4 | `zr-tdd` | RED-GREEN-REFACTOR loop, anti-rationalization checks, and fresh command-output verification before claiming work passes |
| 4 | `zr-e2e-testing` | Critical user journeys, locator priority (`getByRole`, `getByLabel`, `getByTestId`), deterministic waits without fixed sleeps, mobile/desktop overflow checks, and headless Desktop/Android execution |
| 5 | `zr-code-review` | Four-pass PR and git diff review with `[blocking]`, `[advisory]`, `[nit]`, and `[question]` severity labels (`[blocking]` reserved for reproducible bugs, exploitable security/secret leaks, and build/test/release-integrity failures) and a clear verdict |
| 5 | `zr-security-audit` | Trust-boundary mapping, STRIDE threat modeling, OWASP checks (IDOR, injection, path traversal with `realpath`, SSRF, crypto), and CI/CD hardening |
| 5 | `zr-secrets-guard` | Zero-Docker secret scanning (including `--staged` blob checks via `git show`), `0700`/`0600` and Windows ACL hygiene, CI secret backends, and leak rotation steps |
| 5 | `zr-mobile-security` | OWASP MASVS hardening for Android Manifest/IPC, WebView settings, Keystore/Keychain storage, App Links, OAuth PKCE, and APK checks |
| 6 | `zr-git-workflow` | Automated `git bisect run`, `git worktree`, `git reflog` recovery, local interactive rebase with autosquash, cherry-pick, and Android Bionic Git setup |
| 7 | `zr-copywriting` | 53 prose pattern checks, voice calibration, Draft-Audit-Final loop, 11 inline rules, and an 18-item human-writing checklist |

## License

Copyright 2026 zamallrock. Licensed under the [Apache License 2.0](./LICENSE).
