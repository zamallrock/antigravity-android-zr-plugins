#!/system/bin/sh
# start-mcp.sh  -  Silent Bionic-safe stdio MCP launcher for ZR Video Studio 3D v3.0.3 (Native Rust ARM64)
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
/system/bin/mkdir -p "$TMPDIR" "$PREFIX/bin" 2>/dev/null || true

MCP_BIN="$SCRIPT_DIR/zr-video-mcp"
[ -x "$MCP_BIN" ] || /system/bin/chmod 0755 "$MCP_BIN" "$SCRIPT_DIR/zr-video-setup" "$SCRIPT_DIR/zr-blender-setup" "$PLUGIN_DIR/install-plugin.sh" 2>/dev/null || true

[ -f "$PREFIX/etc/tls/cert.pem" ] && export SSL_CERT_FILE="$PREFIX/etc/tls/cert.pem" && export CURL_CA_BUNDLE="$PREFIX/etc/tls/cert.pem"
[ -f "$PREFIX/etc/tls/openssl.cnf" ] && export OPENSSL_CONF="$PREFIX/etc/tls/openssl.cnf"
[ -d "$PREFIX/etc/fonts" ] && export FONTCONFIG_PATH="$PREFIX/etc/fonts"

if [ -f "$PREFIX/lib/libandroid-support.so" ]; then
    export LD_LIBRARY_PATH="$PREFIX/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    PRELOAD_LIST=""
    [ -f "$PREFIX/lib/libagy-go-dns.so" ] && PRELOAD_LIST="$PREFIX/lib/libagy-go-dns.so"
    [ -f "$PREFIX/lib/libtermux-exec.so" ] && PRELOAD_LIST="${PRELOAD_LIST:+$PRELOAD_LIST:}$PREFIX/lib/libtermux-exec.so"
    [ -n "$PRELOAD_LIST" ] && export LD_PRELOAD="$PRELOAD_LIST"
    export PATH="$PREFIX/bin:$HOME/runtime/bin:/system/bin"
else
    unset LD_PRELOAD 2>/dev/null || true
    unset LD_LIBRARY_PATH 2>/dev/null || true
    export PATH="/system/bin:$HOME/runtime/bin:$PREFIX/bin"
fi

exec "$MCP_BIN" "$@"
