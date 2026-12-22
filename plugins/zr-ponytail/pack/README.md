# ZR Ponytail (`v5.4.1-zr`) - Native Rust ARM64 Port

Port of [DietrichGebert/ponytail](https://github.com/DietrichGebert/ponytail) (MIT) engineered specifically for **Antigravity ZR on Android**:

- **Zero idle RAM & zero dependencies:** Pure Rust ARM64 lifecycle hook binary (`bin/zr-ponytail-hook`, ~490 KB, stock Bionic `libc.so` only). Runs in `<5 ms` on hook events and exits immediately (no background daemon, no Node.js, no Python).
- **Full Antigravity Lifecycle Hooks (`hooks.json`):** `SessionStart` injects the level-filtered ruleset + 15-language reuse-first codebase map; `PreInvocation` tracks `/zrponytail lite|full|ultra|off`, `/zrponytail default <mode>`, `/zrponytail band [on|off]`, and standalone `stop ponytail` / `normal mode`; `PostToolUse` and `Stop` record real token usage from `transcript.jsonl` (`input`, `cache`, `output`), reuse ratio, test pass/fail status, and agent turn time.
- **All 7 Slash Skills:** `/zrponytail`, `/zrponytail-review`, `/zrponytail-audit`, `/zrponytail-debt`, `/zrponytail-gain`, `/zrponytail-task-to-pr`, and `/zrponytail-help`.
- **ZR Band Support:** Automatically pairs with the compact 1-line ZR Ponytail Band above the chat input in Antigravity ZR when active.
