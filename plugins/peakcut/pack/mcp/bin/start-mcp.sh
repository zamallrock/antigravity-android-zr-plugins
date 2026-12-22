#!/system/bin/sh
# start-mcp.sh  -  Silent Bionic-safe stdio MCP launcher for PeakCut Pro (Native Rust ARM64)
set -eu

SCRIPT_DIR="$(CDPATH= cd -- "$(/system/bin/dirname -- "$0")" && pwd)"
/system/bin/chmod 755 "$SCRIPT_DIR"/* 2>/dev/null || true
PLUGIN_DIR="$(CDPATH= cd -- "$SCRIPT_DIR/../.." && pwd)"

if [ -z "${HOME:-}" ]; then
    case "$PLUGIN_DIR" in
        */.gemini/*) HOME="${PLUGIN_DIR%%/.gemini/*}" ;;
        *) HOME="/data/user/0/com.agy.zr/files" ;;
    esac
fi
PREFIX="${PREFIX:-$HOME/usr}"

export HOME PREFIX
export TMPDIR="${TMPDIR:-$PREFIX/tmp}"
/system/bin/mkdir -p "$TMPDIR" "$PREFIX/bin" "$HOME/.gemini/peakcut" 2>/dev/null || true

MCP_BIN="$SCRIPT_DIR/peakcut-mcp"
[ -x "$MCP_BIN" ] || /system/bin/chmod 0755 "$MCP_BIN" "$PLUGIN_DIR/install-plugin.sh" 2>/dev/null || true

[ -f "$PREFIX/etc/tls/cert.pem" ] && export SSL_CERT_FILE="$PREFIX/etc/tls/cert.pem" && export CURL_CA_BUNDLE="$PREFIX/etc/tls/cert.pem"
export GIT_CONFIG_NOSYSTEM=1
export GODEBUG="netdns=cgo"

LD_EXTRA=""
[ -d "$PREFIX/opt/sherpa-onnx/lib" ] && LD_EXTRA="$PREFIX/opt/sherpa-onnx/lib"
[ -d "$PREFIX/lib" ] && LD_EXTRA="${LD_EXTRA:+$LD_EXTRA:}$PREFIX/lib"
[ -n "$LD_EXTRA" ] && export LD_LIBRARY_PATH="$LD_EXTRA${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"

export PATH="$PREFIX/bin:$PREFIX/opt/sherpa-onnx/bin:$HOME/runtime/bin:/system/bin"
exec "$MCP_BIN" "$@"
