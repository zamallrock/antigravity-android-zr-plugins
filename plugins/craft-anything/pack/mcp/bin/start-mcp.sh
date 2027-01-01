#!/system/bin/sh
# start-mcp.sh - Hardened Bionic ARM64 silent stdio launcher for Craft Anything v0.7.0 + craft-zr-plus + Ghidra (346 Rust MCP tools).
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
export TMPDIR="$PREFIX/tmp"
export XDG_RUNTIME_DIR="$PREFIX/tmp/run"
export XDG_CONFIG_HOME="$HOME/.config"

/system/bin/mkdir -p "$TMPDIR" "$XDG_RUNTIME_DIR" "$PREFIX/bin" 2>/dev/null || true
/system/bin/chmod 0700 "$XDG_RUNTIME_DIR" 2>/dev/null || true

PLUS_BIN="$SCRIPT_DIR/craft-zr-plus"
CORE_BIN="$SCRIPT_DIR/craft-anything-cli"
[ -x "$PLUS_BIN" ] || /system/bin/chmod 0755 "$PLUS_BIN" 2>/dev/null || true
[ -x "$CORE_BIN" ] || /system/bin/chmod 0755 "$CORE_BIN" "$SCRIPT_DIR/craft-ghidra-setup" "$PLUGIN_DIR/install-plugin.sh" 2>/dev/null || true

# Inject native ARM64 decompile & sleigh into Ghidra 12.1.4 if freshly unpacked
GHIDRA_ROOT="$PREFIX/opt/ghidra/ghidra_12.1.4_PUBLIC"
GHIDRA_NATIVE="$GHIDRA_ROOT/Ghidra/Features/Decompiler/os/linux_arm_64"
if [ -d "$GHIDRA_ROOT" ] && [ ! -f "$GHIDRA_NATIVE/decompile" ]; then
    {
        /system/bin/mkdir -p "$GHIDRA_NATIVE" 2>/dev/null || true
        for bin in decompile sleigh; do
            if [ -f "$SCRIPT_DIR/ghidra-arm64/$bin" ]; then
                /system/bin/cp -f "$SCRIPT_DIR/ghidra-arm64/$bin" "$GHIDRA_NATIVE/$bin" 2>/dev/null || true
                /system/bin/chmod 0755 "$GHIDRA_NATIVE/$bin" 2>/dev/null || true
            fi
        done
    } >/dev/null 2>&1
fi

[ -f "$PREFIX/etc/tls/cert.pem" ] && export SSL_CERT_FILE="$PREFIX/etc/tls/cert.pem" && export CURL_CA_BUNDLE="$PREFIX/etc/tls/cert.pem"
[ -f "$PREFIX/etc/tls/openssl.cnf" ] && export OPENSSL_CONF="$PREFIX/etc/tls/openssl.cnf"
export MAXMEM="${ZR_GHIDRA_MAXMEM:-512M}"
export JDK_JAVA_OPTIONS="-XX:+UseSerialGC -Xmx${MAXMEM} -Duser.home=$HOME -Djava.io.tmpdir=$PREFIX/tmp"

if [ -d "$PREFIX/lib/jvm/java-21-openjdk" ]; then
    export JAVA_HOME="$PREFIX/lib/jvm/java-21-openjdk"
fi
if [ -d "$GHIDRA_ROOT" ]; then
    export GHIDRA_INSTALL_DIR="$GHIDRA_ROOT"
fi
EXTRA_JAVA="${JAVA_HOME:+$JAVA_HOME/bin:}"

# Only set LD_LIBRARY_PATH / LD_PRELOAD when $PREFIX bootstrap is present; never modify $HOME/runtime/bin.
if [ -f "$PREFIX/lib/libandroid-support.so" ]; then
    export LD_LIBRARY_PATH="$PREFIX/lib${LD_LIBRARY_PATH:+:$LD_LIBRARY_PATH}"
    PRELOAD_LIST=""
    [ -f "$PREFIX/lib/libagy-go-dns.so" ] && PRELOAD_LIST="$PREFIX/lib/libagy-go-dns.so"
    [ -f "$PREFIX/lib/libtermux-exec.so" ] && PRELOAD_LIST="${PRELOAD_LIST:+$PRELOAD_LIST:}$PREFIX/lib/libtermux-exec.so"
    [ -n "$PRELOAD_LIST" ] && export LD_PRELOAD="$PRELOAD_LIST"
    export PATH="$PREFIX/bin:${EXTRA_JAVA}$HOME/runtime/bin:/system/bin"
else
    unset LD_PRELOAD 2>/dev/null || true
    unset LD_LIBRARY_PATH 2>/dev/null || true
    export PATH="/system/bin:${EXTRA_JAVA}$HOME/runtime/bin:$PREFIX/bin"
fi

if [ -x "$PLUS_BIN" ]; then
    exec "$PLUS_BIN" mcp "$CORE_BIN"
fi
exec "$CORE_BIN" --deep mcp --all-tools
