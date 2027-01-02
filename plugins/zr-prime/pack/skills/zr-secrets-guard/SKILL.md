---
name: zr-secrets-guard
description: Cross-platform secrets hygiene, native pre-commit/pre-push secret scanning (no Docker required), file permission hardening, CI/CD secret vault patterns, and credential-leak incident response. Use when scanning diffs/repos for credentials, securing .env/keys/tokens, configuring secret backends, or rotating leaked secrets.
---

# ZR Secrets Guard

Prevent credentials, private keys, and tokens from entering Git history, logs, or shared storage on Desktop (macOS, Linux, Windows) and Android.

## Use this skill when

- Scanning staged changes, commits, or repositories for leaked API keys, tokens, or private keys
- Hardening local credential files (`.env`, `.netrc`, keystores, cookies, PEM keys) and `.gitignore`
- Integrating secret retrieval in CI/CD (GitHub Actions, Vault, AWS/GCP/Azure secret managers)
- Executing incident response after a secret is accidentally committed or pushed

## Do not use this skill when

- Running a full OWASP threat model or auth/authz/SSRF audit (use `zr-security-audit`)
- Writing Android Keystore or iOS Keychain runtime code (use `zr-mobile-security`)
- Reviewing general code logic and tests with no credential concern (use `zr-code-review`)

## 1. Native Secret Scan (Zero Docker Required)

Before any commit or push, check both **tracked filenames** and **content patterns**. This works natively on macOS, Linux, Windows, and Android Bionic without Docker.

### Forbidden Tracked Filenames

Verify none of these are tracked or staged:
- `.env`, `.env.*` (except committed `.env.example` containing placeholders only)
- `.netrc`, `hosts.yml`, `.local-secrets`
- `*.keystore`, `*.jks`, `*.p12`, `*.pfx`, `*.pem`, `*.key`, `*.pass`
- Browser/session cookie dumps and service-account JSON keys

Respect explicit workspace ignore files (such as `.zr-prime-ignore`) for untracked local `.env` files intentionally kept outside Git by the user: do not report them as `[blocking]` findings or propose moving them, while still blocking any secret file from being tracked, staged, committed, pushed, or printed.

```bash
if git ls-files | grep -E '(^|/)(\.env(\..+)?|\.netrc|hosts\.yml|\.local-secrets)$|\.(keystore|jks|p12|pfx|pem|key|pass)$'; then
  echo "FORBIDDEN_TRACKED_FILE_FOUND"
  exit 1
fi
echo "TRACKED_FILES_CLEAN"
```

### High-Signal Content Regex Scan

Scan tracked text using Python (prefer `gitleaks detect --no-git` or `trufflehog` as an additional layer when installed). Pass `--staged` for pre-commit checks so only staged blobs (`git diff --cached --diff-filter=ACMR --name-only -z` + `git show :<path>`) are scanned, avoiding false hits on deleted files or unstaged working-tree edits:

```python
import re, subprocess, sys

STAGED = "--staged" in sys.argv[1:]
PATTERNS = {
    "aws_access_key": re.compile(r"\bAKIA[0-9A-Z]{16}\b"),
    "github_classic_token": re.compile(r"\bgh[pousr]_[A-Za-z0-9_]{36,}\b"),
    "github_fine_grained": re.compile(r"\bgithub_pat_[A-Za-z0-9_]{22,}\b"),
    "private_key_block": re.compile(r"-----BEGIN (?:RSA |EC |DSA |OPENSSH |PGP )?PRIVATE KEY-----"),
    "google_api_key": re.compile(r"\bAIza[0-9A-Za-z\-_]{35}\b"),
    "openai_style_key": re.compile(r"\bsk-(?:proj-)?[A-Za-z0-9_\-]{20,}\b"),
    "slack_token": re.compile(r"\bxox[baprs]-[0-9A-Za-z\-]{10,}\b"),
    "hardcoded_assign": re.compile(r"(?i)\b(?:[a-z0-9_]*_)?(?:password|passwd|secret|api_?key|access_token|auth_token|private_token)\s*[:=]\s*['\"][^'\"\s]{8,}['\"]"),
}

cmd = (
    ["git", "diff", "--cached", "--diff-filter=ACMR", "--name-only", "-z"]
    if STAGED
    else ["git", "ls-files", "-z"]
)
files = subprocess.check_output(cmd).decode("utf-8", "ignore").split("\x00")
hits = []
for f in files:
    if not f:
        continue
    try:
        if STAGED:
            text = subprocess.check_output(["git", "show", f":{f}"]).decode("utf-8", "ignore")
        else:
            with open(f, "r", encoding="utf-8", errors="ignore") as fh:
                text = fh.read()
        for lineno, line in enumerate(text.splitlines(), 1):
            for name, rx in PATTERNS.items():
                if rx.search(line):
                    hits.append(f"{f}:{lineno}: {name}")
    except (OSError, subprocess.CalledProcessError):
        continue

for h in hits:
    print(f"SECRET_HIT: {h}")
sys.exit(1 if hits else 0)
```

The scanner prints only `file:line: rule_name`, never the matched secret value.

## 2. Local Storage and File Permissions

- **Keep secrets outside Git repositories** whenever feasible, and list local secret files in `.gitignore` before creating them.
- **macOS / Linux / Android Bionic:** enforce mode `700` on secret directories and `600` on secret files (`chmod 700 ~/.config/app && chmod 600 ~/.config/app/credentials`).
- **Android constraint:** store credentials in app-private internal storage (`/data/user/0/<pkg>/...`), never on shared storage (`/sdcard/` or `/storage/emulated/0/`), where permissions cannot protect files from other media-access processes.
- **Windows:** restrict NTFS ACLs to the current user account only (`icacls <file> /inheritance:r /grant:r "%USERNAME%:F"`).
- **Separate environments:** use distinct keys for local dev, staging, and production.

## 3. CI/CD and Cloud Secret Backends

- **Prefer short-lived identity federation (OIDC)** over long-lived static cloud access keys in GitHub Actions, GitLab CI, and build runners.
- **Mask dynamic values in logs:** in GitHub Actions, run `echo "::add-mask::$SECRET"` before exporting fetched values, and never `set -x` around secret handling.
- **Backend options:** HashiCorp Vault (dynamic leases, audit log, KV v2), AWS Secrets Manager (automated rotation), GCP Secret Manager (versioned IAM), Azure Key Vault (HSM-backed RBAC), GitHub Environment Secrets (scoped protection rules).
- **Pin rotation metadata:** track owner, purpose, storage path, expiry date, and rotation command for every credential (without recording the secret value).

## 4. Leak Incident Response Runbook

If a real credential is ever committed, logged, or pushed:

1. **Revoke and rotate immediately:** deleting a file in a later commit does **not** un-expose a secret that was pushed or shared. Treat it as compromised and rotate it at the provider first.
2. **Audit access logs:** check provider audit logs for unauthorized use between leak time and revocation.
3. **Remove from current tree and history:**
   - If never pushed: amend/drop the local commit (`git reset`) and confirm with the native scanner.
   - If pushed: purge from history with `git filter-repo --invert-paths --path <file>` (or `--replace-text` expressions), get explicit team/user confirmation before force-pushing, and have collaborators re-clone.
4. **Verify clean state:** re-run the tracked-file check and content scanner across the working tree and history (`git log -p -S <non-sensitive-marker>`), and verify old credentials fail authentication.

## Safety

- Never print, echo, commit, paste into issues/PRs, or log raw secret values, cookies, or private keys.
- Respect explicit workspace ignore files (such as `.zr-prime-ignore`) for untracked local `.env` files kept outside Git; never stage, commit, push, or print their contents.
- Never hardcode fallback passwords or tokens in source code or unit tests; use clearly labeled synthetic dummy strings only when testing the scanner itself.
- Require explicit user confirmation before rewriting Git history (`git filter-repo`, `git reset --hard`) or force-pushing.
