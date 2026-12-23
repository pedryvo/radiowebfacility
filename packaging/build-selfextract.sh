#!/usr/bin/env bash
set -euo pipefail

VERSION="${1:-1.0.0}"
OUT_DIR="target"
STAGE_DIR="$OUT_DIR/selfextract-stage"
TARBALL="$OUT_DIR/selfextract-payload.tar.gz"
RUN_FILE="$OUT_DIR/radiowebfacility-v${VERSION}-linux-x86_64.run"

rm -rf "$STAGE_DIR"
mkdir -p "$STAGE_DIR"

cp target/release/radiowebfacility "$STAGE_DIR/radiowebfacility"
cp packaging/radiowebfacility.desktop "$STAGE_DIR/radiowebfacility.desktop"
cp docs/assets/logo.svg "$STAGE_DIR/logo.svg"
cp LICENSE "$STAGE_DIR/LICENSE"

tar -czf "$TARBALL" -C "$STAGE_DIR" .

cat > "$RUN_FILE" << 'EOF'
#!/usr/bin/env bash
set -euo pipefail

VERSION="__VERSION__"
CACHE_DIR="${XDG_CACHE_HOME:-$HOME/.cache}/radiowebfacility/v${VERSION}"
ARCHIVE_LINE=$(awk '/^__ARCHIVE_BELOW__$/{print NR + 1; exit 0;}' "$0")

if [ "${1:-}" = "--install" ]; then
    TMP_DIR="$(mktemp -d)"
    trap 'rm -rf "$TMP_DIR"' EXIT
    tail -n +"$ARCHIVE_LINE" "$0" | tar -xzf - -C "$TMP_DIR"
    install -Dm755 "$TMP_DIR/radiowebfacility" "$HOME/.local/bin/radiowebfacility"
    install -Dm644 "$TMP_DIR/logo.svg" "$HOME/.local/share/icons/hicolor/scalable/apps/radiowebfacility.svg"
    install -Dm644 "$TMP_DIR/radiowebfacility.desktop" "$HOME/.local/share/applications/radiowebfacility.desktop"
    echo "Web Rádio Studio v${VERSION} instalado em ~/.local/bin/radiowebfacility e adicionado ao launcher."
    exit 0
fi

if [ ! -x "$CACHE_DIR/radiowebfacility" ]; then
    mkdir -p "$CACHE_DIR"
    tail -n +"$ARCHIVE_LINE" "$0" | tar -xzf - -C "$CACHE_DIR"
    chmod +x "$CACHE_DIR/radiowebfacility"
fi

exec "$CACHE_DIR/radiowebfacility" "$@"
__ARCHIVE_BELOW__
EOF

sed -i "s/__VERSION__/${VERSION}/g" "$RUN_FILE"
cat "$TARBALL" >> "$RUN_FILE"
chmod +x "$RUN_FILE"
rm -f "$TARBALL"

echo "Pacote autoexecutável gerado: $RUN_FILE"
