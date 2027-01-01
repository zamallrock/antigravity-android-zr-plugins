#!/system/bin/sh
# install-plugin.sh - Installs and configures ZR Office (v1.0.1-zr, Native Rust ARM64 Bionic)
set -eu

SRC_DIR="$(CDPATH= cd -- "$(/system/bin/dirname -- "$0")" && pwd)"
case "$SRC_DIR" in
    */.gemini/*) HOME="${SRC_DIR%%/.gemini/*}" ;;
    *) HOME="${HOME:-/data/user/0/com.agy.zr/files}" ;;
esac
PREFIX="${PREFIX:-$HOME/usr}"
CONFIG_DIR="$HOME/.gemini/config"
TARGET_DIR="$CONFIG_DIR/plugins/zr-office"

/system/bin/mkdir -p "$CONFIG_DIR/plugins" "$PREFIX/tmp" "$PREFIX/bin"

if [ "$SRC_DIR" != "$TARGET_DIR" ]; then
    /system/bin/rm -rf "$TARGET_DIR"
    /system/bin/mkdir -p "$TARGET_DIR"
    /system/bin/cp -Rf "$SRC_DIR"/. "$TARGET_DIR"/
fi

/system/bin/chmod 0755 \
    "$TARGET_DIR/install-plugin.sh" \
    "$TARGET_DIR/mcp/bin/start-mcp.sh" \
    "$TARGET_DIR/mcp/bin/zr-office-mcp"

/system/bin/rm -f "$PREFIX/bin/agy-office" "$PREFIX/bin/zr-office"
cat > "$PREFIX/bin/zr-office" <<EOF
#!/system/bin/sh
export HOME="$HOME"
export PREFIX="$PREFIX"
exec "$TARGET_DIR/mcp/bin/zr-office-mcp" "\$@"
EOF
/system/bin/chmod 0755 "$PREFIX/bin/zr-office"

echo "================================================================="
echo " ZR Office v1.0.1-zr (Native Rust ARM64) installed"
echo " Path: $TARGET_DIR"
echo " CLI:  $PREFIX/bin/zr-office"
echo "================================================================="
