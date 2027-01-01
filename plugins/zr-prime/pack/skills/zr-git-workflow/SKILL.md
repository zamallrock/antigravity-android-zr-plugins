---
name: zr-git-workflow
description: Safe advanced Git workflows covering interactive rebase, autosquash, cherry-pick, automated git bisect, worktrees, reflog recovery, and cross-platform Desktop/Android Bionic Git hygiene. Use when reorganizing local commit history, locating regression commits, managing parallel worktrees, or recovering deleted commits/branches.
---

# ZR Git Workflow

Execute complex Git history operations, regression searches, parallel worktrees, and recovery safely across Desktop (macOS, Linux, Windows) and Android Bionic.

## Use this skill when

- Finding the exact commit that introduced a bug with `git bisect run`
- Managing parallel branches simultaneously with `git worktree`
- Recovering accidentally reset commits or deleted branches via `git reflog`
- Cleaning up local unpushed commits (interactive rebase, squash, autosquash, split commit)
- Cherry-picking targeted fixes across release branches

## Do not use this skill when

- Investigating the internal code cause of a bug after locating the bad commit (use `zr-debugging`)
- Auditing diffs for code quality or bugs without performing Git history operations (use `zr-code-review`)
- Scanning tracked files for leaked secrets or purging history after a real secret leak (use `zr-secrets-guard`)

## Safety Gate

- **Require explicit confirmation** before running `git push`, `git push --force-with-lease`, `git reset --hard`, `git rebase` on pushed/shared branches, or deleting branches/tags.
- **Record a recovery point first:** run `git status` and create a backup branch (`git branch backup/<name> HEAD`) or note `git rev-parse HEAD` before rewriting history.
- **Never stage blindly with `git add .`** during conflict resolution or partial commits. Stage explicit file paths (`git add path/to/file`) and inspect `git diff --cached` before committing or continuing.
- **Use `--force-with-lease`**, never raw `--force`, only when rewriting an unshared branch after confirmation.

## Core Workflows

### 1. Automated Regression Search (`git bisect`)

Find the exact commit that broke behavior in O(log n) runs:

```bash
# Ensure working tree is clean first (commit or stash changes)
git status --short

# Automated bisect: test script lives outside repo; exits 0 for good, 1-127 (except 125) for bad, 125 to skip
git bisect start HEAD <known-good-ref>
git bisect run "$TMPDIR/verify-bug.sh"

# Always reset back to the original HEAD when done
git bisect reset
```

Keep the test script outside tracked files (for example in `$TMPDIR/verify-bug.sh`, falling back to `/tmp/verify-bug.sh` only on desktop POSIX where `/tmp` exists) so bisect checkouts never delete or conflict with it.

### 2. Parallel Development (`git worktree`)

Work on multiple branches concurrently without stashing or switching:

```bash
# List existing worktrees
git worktree list

# Add a new worktree on a new branch from main
git worktree add -b hotfix/issue ../project-hotfix main

# Add a worktree for an existing branch
git worktree add ../project-review feature/review-target

# Remove worktree cleanly when finished and prune stale metadata
git worktree remove ../project-hotfix
git worktree prune
```

Do not check out the same branch in two worktrees at once.

### 3. Reflog Recovery (Lost Commits & Deleted Branches)

Recover from accidental `git reset --hard`, bad rebase, or `git branch -D`:

```bash
# Inspect HEAD and branch movement history
git reflog -n 20

# Create a new branch pointing at the recovered commit hash (safe, non-destructive)
git branch recovered/<name> <commit-hash>

# Verify recovered content before switching or merging
git log --oneline -n 5 recovered/<name>
```

Creating a recovery branch first preserves your current state if you picked the wrong hash.

### 4. Interactive Rebase & Autosquash (Local Unpushed Commits Only)

```bash
# Create safety backup branch first
git branch backup/pre-rebase HEAD

# Create fixup commits tied to an earlier commit
git commit --fixup <target-hash>

# Replay cleanly with autosquash (only before pushing/sharing; prefix GIT_SEQUENCE_EDITOR=: in non-interactive shells)
GIT_SEQUENCE_EDITOR=: git rebase -i --autosquash $(git merge-base HEAD main)

# If resolving conflicts, stage explicit files ONLY (never `git add .`)
git status
git add path/to/resolved-file
git rebase --continue
# Or abort cleanly:
git rebase --abort
```

### 5. Targeted Cherry-Pick & Split Commit

```bash
# Apply a single commit onto current branch
git cherry-pick <commit-hash>

# Stage changes without committing (for inspection or editing)
git cherry-pick -n <commit-hash>

# Abort on unexpected conflicts
git cherry-pick --abort

# Apply only specific files from another commit
git checkout <commit-hash> -- path/to/file1 path/to/file2
git diff --cached
```

### 6. Rebase vs Merge Choice

- **Rebase** local, unpushed feature commits to keep history linear and easy to review.
- **Merge** completed features into shared branches (`main`, release branches) to preserve true integration history.
- Never rebase commits that collaborators already pulled or built upon.

## Cross-Platform Git Hygiene

### Desktop (macOS, Linux, Windows)

- Normalize line endings in `.gitattributes` (`* text=auto eol=lf` for shell scripts/source) rather than relying on personal `core.autocrlf`.
- On shared or cross-owner directories, pass `git -c safe.directory="<repo>"` instead of disabling ownership checks globally.
- Verify credential helper works natively for your OS (macOS Keychain, Linux libsecret, Windows Git Credential Manager) or SSH keys.

### Android Bionic (`com.agy.zr`)

Export these variables before running `git` or `gh` inside Android Bionic shells:

```bash
export PREFIX="/data/user/0/com.agy.zr/files/usr"
export PATH="$PREFIX/bin:/data/user/0/com.agy.zr/files/runtime/bin:$PATH"
export GODEBUG="netdns=cgo"
export GIT_CONFIG_NOSYSTEM=1
export GIT_EXEC_PATH="$PREFIX/libexec/git-core"
export SSL_CERT_FILE="$PREFIX/etc/tls/cert.pem"
```

- Pass `git -c safe.directory="$REPO"` for repositories on Android shared storage (`/storage/emulated/0/...`).
- Do **not** configure `!gh auth git-credential` in `.gitconfig` on unrooted Android (`/bin/sh` does not exist). Use `~/.netrc` (`0600`) for native `libcurl` HTTPS authentication.

## Recovery Quick Reference

```bash
git rebase --abort
git merge --abort
git cherry-pick --abort
git bisect reset
git restore --source=<commit-hash> path/to/file
git reset --soft HEAD^   # Undo last commit, keep staged changes
```

## Safety

- Run a secret scan (`zr-secrets-guard`) before committing or pushing.
- Always confirm `git status` is clean or changes are explicitly accounted for after finishing any rebase, bisect, cherry-pick, or worktree cleanup.
