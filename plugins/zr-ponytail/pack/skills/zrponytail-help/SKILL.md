---
name: zrponytail-help
description: >
  Quick reference for ZR Ponytail levels, skills, band, and commands. One-shot display.
  Use for /zrponytail-help, /ponytail-help, "ponytail help", "how do I use zrponytail".
---

# ZR Ponytail Help

Display this reference card when invoked. One-shot, do NOT change mode,
write flag files, or persist anything.

## Levels

| Level | Trigger | Behavior |
|-------|---------|----------|
| **Lite** | `/zrponytail lite` | Build what was asked, name the smaller option in one line. |
| **Full** | `/zrponytail` or `/zrponytail full` | The smallest complete change, a check where logic needs one, and a reply naming skipped work and any risk. Default. |
| **Ultra** | `/zrponytail ultra` | Also questions the request and pushes back before building. |

Level sticks until changed or session end. Alias `/ponytail ...` also works.

## Skills

| Skill | Trigger | What it does |
|-------|---------|--------------|
| **zrponytail** | `/zrponytail` | Lazy senior dev mode: least new code, reuse-first codebase map, clear replies naming skipped work and risks. |
| **zrponytail-review** | `/zrponytail-review` | Quality review of a diff: bugs, security, load, missing tests, speed, what to cut. |
| **zrponytail-audit** | `/zrponytail-audit` | Ranked quality audit for the whole repo. |
| **zrponytail-debt** | `/zrponytail-debt` | Harvest `shortcut:` comments into a tracked ledger. |
| **zrponytail-gain** | `/zrponytail-gain` | Measured-impact benchmark scoreboard. |
| **zrponytail-task-to-pr** | `/zrponytail-task-to-pr` | Turn a task into a reviewed GitHub PR with fresh review rounds until clean. |
| **zrponytail-help** | `/zrponytail-help` | This card. |

## Deactivate

Say `"stop ponytail"`, `"stop zrponytail"`, or `"normal mode"`, or run `/zrponytail off`. Resume anytime with `/zrponytail`.

## ZR Band (Above Chat Input)

- `/zrponytail band` toggles the compact Band above the chat input box (level stays unchanged).
- `/zrponytail band on` / `/zrponytail band off` sets Band visibility explicitly.
- Tap the Band strip to expand quick buttons (`Lite`, `Full`, `Ultra`, `Off`, `Review`, `Audit`, `Debt`, `Hide`).

## Configure Default Mode

Default mode is `full` (auto-active on session start). To persist a different default across new sessions:

```
/zrponytail default lite
/zrponytail default full
/zrponytail default ultra
/zrponytail default off
```

Environment variable override (`ZR_PONYTAIL_DEFAULT_MODE` or `PONYTAIL_DEFAULT_MODE`) takes highest precedence.

## Credits

Ported for Antigravity ZR (native ARM64 Rust hooks, 0 MB idle RAM) from https://github.com/DietrichGebert/ponytail (MIT).
