# ZR GitHub (`v2.4.1-android-zr`) - Native ARM64 MCP Server & Git/OAuth Bridge for Android

Native **ARM64 (`aarch64`)** plugin for **Antigravity ZR for Android** that runs GitHub's official **`github-mcp-server` (`v2.4.1`) with all 96 MCP tools** locally without Docker, combining automatic credential discovery (`gh`, `.netrc`, PAT) with Android Bionic fixes for `git` and `gh`.

## Why Native ARM64 on Android?

On desktop, running GitHub's local MCP server usually requires **Docker** (`ghcr.io/github/github-mcp-server`), which cannot run on stock Android devices. This **Built for Antigravity ZR** edition includes:

| Component | Description |
| :--- | :--- |
| **`github-mcp-server` (`v2.4.1` ARM64)** | Native `aarch64` binary with all **21 toolsets enabled (96 MCP tools)**: Repositories, Branches, Commits, Pull Requests, Code Review, Issues, GitHub Actions CI/CD, Dependabot, Code Security, Discussions, Gists, and Projects. |
| **Auto-Credential Discovery (`<2 ms`)** | `start-mcp.sh` automatically detects existing tokens from `~/.config/gh/hosts.yml`, `~/.netrc`, `~/.config/github-mcp/token`, or `GITHUB_PERSONAL_ACCESS_TOKEN` / `GH_TOKEN`. |
| **`github-mcp-setup` (1 Command)** | Installs `git` and `gh` if missing, launches GitHub OAuth device flow (`https://github.com/login/device`) directly in your Android browser via `xdg-open`, and configures `GODEBUG=netdns=cgo`, `GIT_EXEC_PATH`, and `~/.netrc` (`0600`) so `git push` works reliably without `/bin/sh` or DNS failures. |
| **Always-Green Zero-Day Mode** | On a fresh phone before signing in, the MCP server starts in `<1 s` with green status and exposes `github_android_status` to guide 1-command OAuth login. |

## Quick Activation

1. Install with one tap from **Plugins / Marketplace -> Built for Antigravity ZR -> GitHub ZR (ARM64)**.
2. If you already signed in with `gh` on this device, **all 96 tools activate immediately**.
3. If you have not linked your GitHub account yet, run once in terminal:

```bash
github-mcp-setup
```
