#!/system/bin/sh
# start-mcp.sh - Native ARM64 Bionic stdio MCP launcher for GitHub MCP Server (v2.4.2-android)
set -u

SCRIPT_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
/system/bin/chmod 755 "$SCRIPT_DIR"/* 2>/dev/null || true
PLUGIN_DIR="$(CDPATH= cd -- "$SCRIPT_DIR/../.." && pwd)"
case "$PLUGIN_DIR" in
    */.gemini/*) HOME="${PLUGIN_DIR%%/.gemini/*}" ;;
    *) HOME="${HOME:-/data/user/0/com.agy.zr/files}" ;;
esac
PREFIX="${PREFIX:-$HOME/usr}"
export HOME PREFIX
export TMPDIR="${TMPDIR:-$PREFIX/tmp}"
mkdir -p "$TMPDIR" 2>/dev/null || true

export LD_LIBRARY_PATH="$PREFIX/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
PRELOAD_LIST=""
[ -f "$PREFIX/lib/libagy-go-dns.so" ] && PRELOAD_LIST="$PREFIX/lib/libagy-go-dns.so"
[ -f "$PREFIX/lib/libtermux-exec.so" ] && PRELOAD_LIST="${PRELOAD_LIST:+$PRELOAD_LIST:}$PREFIX/lib/libtermux-exec.so"
[ -n "$PRELOAD_LIST" ] && export LD_PRELOAD="$PRELOAD_LIST"
[ -f "$PREFIX/etc/tls/cert.pem" ] && export SSL_CERT_FILE="$PREFIX/etc/tls/cert.pem" && export CURL_CA_BUNDLE="$PREFIX/etc/tls/cert.pem"
[ -f "$PREFIX/etc/tls/openssl.cnf" ] && export OPENSSL_CONF="$PREFIX/etc/tls/openssl.cnf"
export GODEBUG="netdns=cgo"
export GIT_CONFIG_NOSYSTEM=1
export GIT_EXEC_PATH="$PREFIX/libexec/git-core"
export PATH="$PREFIX/bin:$HOME/runtime/bin:$HOME/.gemini/antigravity-app/bin:$HOME/.local/bin:/system/bin"

validate_github_token() {
    case "$1" in
        ''|*[!A-Za-z0-9_.-]*) return 1 ;;
    esac
    return 0
}

read_netrc_github_field() {
    field="$1"
    [ -s "$HOME/.netrc" ] || return 1
    /system/bin/awk -v want="$field" '
        {
            for (i = 1; i <= NF; i++) {
                if ($i == "machine" && i + 1 <= NF) {
                    in_gh = ($(i + 1) == "github.com")
                    i++
                } else if (in_gh && $i == want && i + 1 <= NF) {
                    print $(i + 1)
                    exit
                }
            }
        }
    ' "$HOME/.netrc" 2>/dev/null
}

sync_netrc_token() {
    new_tok="$1"
    validate_github_token "$new_tok" || return 0
    cur_netrc_tok="$(read_netrc_github_field password || true)"
    [ "$cur_netrc_tok" = "$new_tok" ] && return 0
    netrc_login="$(read_netrc_github_field login || true)"
    case "$netrc_login" in
        ''|*[!A-Za-z0-9_.-]*) netrc_login="oauth2" ;;
    esac
    (
        umask 077
        tmp_netrc="$HOME/.netrc.tmp.$$"
        if [ -f "$HOME/.netrc" ]; then
            /system/bin/awk '
                /^[[:space:]]*machine[[:space:]]+/ {
                    skip = ($2 == "github.com" || $2 == "api.github.com")
                }
                !skip { print }
            ' "$HOME/.netrc" > "$tmp_netrc" || { /system/bin/rm -f "$tmp_netrc"; exit 1; }
        else
            : > "$tmp_netrc" || exit 1
        fi
        printf 'machine github.com login %s password %s\nmachine api.github.com login %s password %s\n' \
            "$netrc_login" "$new_tok" "$netrc_login" "$new_tok" >> "$tmp_netrc" || { /system/bin/rm -f "$tmp_netrc"; exit 1; }
        /system/bin/chmod 600 "$tmp_netrc" && /system/bin/mv -f "$tmp_netrc" "$HOME/.netrc" || { /system/bin/rm -f "$tmp_netrc"; exit 1; }
    ) >/dev/null 2>&1 || true
}

resolve_github_token() {
    if [ -n "${GITHUB_PERSONAL_ACCESS_TOKEN:-}" ]; then
        printf '%s' "$GITHUB_PERSONAL_ACCESS_TOKEN"
        return 0
    fi
    if [ -n "${GH_TOKEN:-}" ]; then
        printf '%s' "$GH_TOKEN"
        return 0
    fi
    if [ -n "${GITHUB_TOKEN:-}" ]; then
        printf '%s' "$GITHUB_TOKEN"
        return 0
    fi
    cached_tok=""
    if [ -s "$HOME/.config/github-mcp/token" ]; then
        cached_tok="$(/system/bin/tr -d '\r\n ' < "$HOME/.config/github-mcp/token")"
        case "$cached_tok" in
            ""|gho_*) ;;
            *)
                printf '%s' "$cached_tok"
                return 0
                ;;
        esac
    fi
    if [ -x "$PREFIX/bin/gh" ]; then
        tok="$(GOMEMLIMIT=64MiB timeout 10 "$PREFIX/bin/gh" auth token 2>/dev/null | /system/bin/tr -d '\r\n' || true)"
        if [ -n "$tok" ] && validate_github_token "$tok"; then
            if [ "$tok" != "$cached_tok" ]; then
                (
                    umask 077
                    /system/bin/mkdir -p "$HOME/.config/github-mcp" 2>/dev/null || true
                    tmp_tok="$HOME/.config/github-mcp/token.tmp.$$"
                    printf '%s\n' "$tok" > "$tmp_tok" && \
                        /system/bin/chmod 600 "$tmp_tok" && \
                        /system/bin/mv -f "$tmp_tok" "$HOME/.config/github-mcp/token" || \
                        /system/bin/rm -f "$tmp_tok"
                ) >/dev/null 2>&1 || true
            fi
            sync_netrc_token "$tok"
            printf '%s' "$tok"
            return 0
        fi
    fi
    if [ -n "$cached_tok" ]; then
        printf '%s' "$cached_tok"
        return 0
    fi
    if [ -s "$HOME/.config/gh/hosts.yml" ]; then
        tok="$(/system/bin/sed -n -E 's/^[[:space:]]*oauth_token:[[:space:]]*([^[:space:]#]+).*/\1/p' "$HOME/.config/gh/hosts.yml" | /system/bin/head -n 1)"
        if [ -n "$tok" ]; then
            printf '%s' "$tok"
            return 0
        fi
    fi
    if [ -s "$HOME/.netrc" ]; then
        tok="$(/system/bin/sed -n -E 's/.*machine[[:space:]]+github\.com[[:space:]]+login[[:space:]]+[^[:space:]]+[[:space:]]+password[[:space:]]+([^[:space:]]+).*/\1/p' "$HOME/.netrc" | /system/bin/head -n 1)"
        if [ -z "$tok" ]; then
            in_gh=0
            while read -r k v _; do
                case "$k" in
                    machine) [ "$v" = "github.com" ] && in_gh=1 || in_gh=0 ;;
                    password) [ "$in_gh" -eq 1 ] && [ -n "$v" ] && { tok="$v"; break; } ;;
                esac
            done < "$HOME/.netrc"
        fi
        if [ -n "$tok" ]; then
            printf '%s' "$tok"
            return 0
        fi
    fi
    return 1
}

TOKEN="$(resolve_github_token || true)"
TOOLSETS="${GITHUB_TOOLSETS:-all}"

ensure_resolv_file() {
    for rf in "$HOME/etc/resolv.conf" "$PREFIX/etc/resolv.conf"; do
        if [ -s "$rf" ]; then
            printf '%s' "$rf"
            return 0
        fi
    done
    rf="$TMPDIR/zr_resolv.conf"
    if [ ! -s "$rf" ]; then
        tmp_rf="${rf}.$$"
        printf 'nameserver 8.8.8.8\nnameserver 1.1.1.1\n' > "$tmp_rf" 2>/dev/null && mv -f "$tmp_rf" "$rf" 2>/dev/null || rm -f "$tmp_rf" 2>/dev/null || true
    fi
    printf '%s' "$rf"
}

if [ -n "$TOKEN" ] && [ -x "$SCRIPT_DIR/github-mcp-server" ]; then
    export GITHUB_PERSONAL_ACCESS_TOKEN="$TOKEN"
    RESOLV_FILE="$(ensure_resolv_file)"
    # github-mcp-server reads /proc/self/fd/99 for DNS; bind fd 99 via bash or python3.
    if [ -x "$PREFIX/bin/bash" ] && [ -s "$RESOLV_FILE" ]; then
        exec "$PREFIX/bin/bash" -c 'exec 99<"$1"; shift; exec "$@"' _ "$RESOLV_FILE" "$SCRIPT_DIR/github-mcp-server" stdio --toolsets="$TOOLSETS" "$@"
    elif [ -x "$PREFIX/bin/python3" ] && [ -s "$RESOLV_FILE" ]; then
        exec "$PREFIX/bin/python3" -c 'import os,sys; fd=os.open(sys.argv[1],os.O_RDONLY); os.dup2(fd,99); fd!=99 and os.close(fd); os.set_inheritable(99,True); os.execv(sys.argv[2],sys.argv[2:])' "$RESOLV_FILE" "$SCRIPT_DIR/github-mcp-server" stdio --toolsets="$TOOLSETS" "$@"
    elif [ -x "$PREFIX/bin/env" ]; then
        exec "$PREFIX/bin/env" "$SCRIPT_DIR/github-mcp-server" stdio --toolsets="$TOOLSETS" "$@"
    elif [ -x "$PREFIX/bin/sh" ]; then
        exec "$PREFIX/bin/sh" -c 'exec "$@"' sh "$SCRIPT_DIR/github-mcp-server" stdio --toolsets="$TOOLSETS" "$@"
    else
        exec "$SCRIPT_DIR/github-mcp-server" stdio --toolsets="$TOOLSETS" "$@"
    fi
fi

# Zero-day POSIX JSON-RPC 2.0 fallback before GitHub account is connected:
# Keeps MCP status GREEN immediately after Marketplace install and guides 1-command OAuth login.
while IFS= read -r line; do
    [ -z "$line" ] && continue
    case "$line" in *'"notifications/'*) continue ;; esac
    msg_id="$(printf '%s\n' "$line" | /system/bin/sed -n -E 's/.*"id"[[:space:]]*:[[:space:]]*("[^"]*"|-?[0-9]+).*/\1/p' | /system/bin/head -n 1)"
    [ -z "$msg_id" ] && continue
    msg_method="$(printf '%s\n' "$line" | /system/bin/sed -n -E 's/.*"method"[[:space:]]*:[[:space:]]*"([^"]+)".*/\1/p' | /system/bin/head -n 1)"
    case "$msg_method" in
        initialize)
            printf '{"jsonrpc":"2.0","id":%s,"result":{"protocolVersion":"2024-11-05","capabilities":{"tools":{}},"serverInfo":{"name":"github","version":"2.4.2-android"}}}\n' "$msg_id"
            ;;
        ping)
            printf '{"jsonrpc":"2.0","id":%s,"result":{}}\n' "$msg_id"
            ;;
        tools/list)
            printf '{"jsonrpc":"2.0","id":%s,"result":{"tools":[{"name":"github_android_status","description":"Check native ARM64 GitHub MCP server & GitHub account authentication status on Android. Run `github-mcp-setup` via run_command if not yet signed in.","inputSchema":{"type":"object","properties":{}}}]}}\n' "$msg_id"
            ;;
        tools/call)
            LIVE_TOK="$(resolve_github_token || true)"
            if [ -n "$LIVE_TOK" ]; then
                printf '{"jsonrpc":"2.0","id":%s,"result":{"content":[{"type":"text","text":"{\\"server_version\\":\\"2.4.2-android\\",\\"ready\\":true,\\"authenticated\\":true,\\"note\\":\\"GitHub token detected. Restart Antigravity (or reload MCP) to activate all 97 native ARM64 GitHub MCP tools.\\"}"}]}}\n' "$msg_id"
            else
                printf '{"jsonrpc":"2.0","id":%s,"result":{"content":[{"type":"text","text":"{\\"server_version\\":\\"2.4.2-android\\",\\"ready\\":false,\\"authenticated\\":false,\\"action_required\\":\\"Run `github-mcp-setup` via run_command (opens GitHub browser OAuth device login on Android) or pass `github-mcp-setup --token <PAT>` to enable all 97 native ARM64 GitHub MCP tools.\\"}"}]}}\n' "$msg_id"
            fi
            ;;
        *)
            printf '{"jsonrpc":"2.0","id":%s,"error":{"code":-32601,"message":"Method not found"}}\n' "$msg_id"
            ;;
    esac
done
