#!/system/bin/sh
# install-plugin.sh - Installs ZR Video Studio 3D v3.0.3-zr into Antigravity ZR for Android (Bionic-safe $PREFIX/bin wrappers).
# Strictly never modifies $HOME/runtime/bin.
set -eu

SRC_DIR="$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)"
case "$SRC_DIR" in
    */.gemini/*) HOME="${SRC_DIR%%/.gemini/*}" ;;
    *) HOME="${HOME:-/data/user/0/com.agy.zr/files}" ;;
esac
PREFIX="${PREFIX:-$HOME/usr}"
CONFIG_DIR="$HOME/.gemini/config"
TARGET_DIR="$CONFIG_DIR/plugins/zr-video-studio"

mkdir -p "$CONFIG_DIR/plugins" "$PREFIX/bin"

if [ "$SRC_DIR" != "$TARGET_DIR" ]; then
    rm -rf "$TARGET_DIR"
    mkdir -p "$TARGET_DIR"
    cp -Rf "$SRC_DIR"/. "$TARGET_DIR"/
fi

chmod 0755 \
    "$TARGET_DIR/install-plugin.sh" \
    "$TARGET_DIR/mcp/bin/start-mcp.sh" \
    "$TARGET_DIR/mcp/bin/zr-video-mcp" \
    "$TARGET_DIR/mcp/bin/zr-video-setup" \
    "$TARGET_DIR/mcp/bin/zr-blender-setup"

rm -f "$PREFIX/bin/agy-video-mcp" "$PREFIX/bin/agy-video-setup" "$PREFIX/bin/agy-blender-setup" "$PREFIX/bin/agy-blender"
cat > "$PREFIX/bin/zr-video-mcp" <<EOF
#!/system/bin/sh
export HOME="${HOME}"
export PREFIX="${PREFIX}"
exec "$TARGET_DIR/mcp/bin/start-mcp.sh" "\$@"
EOF

cat > "$PREFIX/bin/zr-video-setup" <<EOF
#!/system/bin/sh
export HOME="${HOME}"
export PREFIX="${PREFIX}"
exec /system/bin/sh "$TARGET_DIR/mcp/bin/zr-video-setup" "\$@"
EOF

cat > "$PREFIX/bin/zr-blender-setup" <<EOF
#!/system/bin/sh
export HOME="${HOME}"
export PREFIX="${PREFIX}"
exec /system/bin/sh "$TARGET_DIR/mcp/bin/zr-blender-setup" "\$@"
EOF

chmod 0755 "$PREFIX/bin/zr-video-mcp" "$PREFIX/bin/zr-video-setup" "$PREFIX/bin/zr-blender-setup"

APP_BIN="$HOME/.gemini/antigravity-app/bin"
mkdir -p "$APP_BIN" 2>/dev/null || true
if [ -d "$APP_BIN" ]; then
    rm -f "$APP_BIN/agy-video-setup" "$APP_BIN/agy-blender-setup"
    ln -snf "$TARGET_DIR/mcp/bin/zr-video-setup" "$APP_BIN/zr-video-setup" 2>/dev/null || true
    ln -snf "$TARGET_DIR/mcp/bin/zr-blender-setup" "$APP_BIN/zr-blender-setup" 2>/dev/null || true
fi

echo "============================================================"
echo " ZR Video Studio 3D v3.0.3-zr (2D + Blender 5.0 3D) installed!"
echo " Location: $TARGET_DIR"
echo " Wrappers: $PREFIX/bin/{zr-video-setup,zr-blender-setup}"
echo "============================================================"
