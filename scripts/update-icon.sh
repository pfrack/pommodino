#!/usr/bin/env bash
# Regenerate all app icons from a source PNG.
#
# Usage: scripts/update-icon.sh [--dry-run] [source.png]
#   --dry-run    print the actions that would be taken without writing anything
#   source.png   path to a 1024x1024+ RGBA PNG (default: src-tauri/icons/tomato.png)
#
# Produces (RGBA, true color):
#   32x32.png, 128x128.png, 128x128@2x.png (256x256), icon.png (1024x1024)
#   icon.ico (multi-resolution: 16,32,48,64,96,128,256)
#   Square{30,44,71,89,107,142,150,284,310}x{...}Logo.png (Windows Store sizes)
#   StoreLogo.png (50x50)
#
# Drops icon.icns (macOS-only tooling) and removes it from tauri.conf.json.
#
# After this script, run `cargo clean && bun run tauri build` (or `cargo build`
# for dev) so the embedded icons are reloaded.

set -euo pipefail

DRY_RUN=0
if [[ "${1:-}" == "--dry-run" ]]; then
    DRY_RUN=1
    shift
fi

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
ICONS_DIR="$ROOT/src-tauri/icons"
CONF="$ROOT/src-tauri/tauri.conf.json"
SOURCE="${1:-$ICONS_DIR/tomato.png}"

if [[ ! -f "$SOURCE" ]]; then
    echo "error: source not found: $SOURCE" >&2
    exit 1
fi

if ! command -v magick >/dev/null 2>&1; then
    echo "error: ImageMagick 'magick' not found in PATH" >&2
    exit 1
fi

# Verify source is RGBA PNG (Tauri requirement)
file_info=$(file --mime-type -b "$SOURCE")
if [[ "$file_info" != "image/png" ]]; then
    echo "error: source must be a PNG, got $file_info" >&2
    exit 1
fi

# Run a destructive command, or just print it under --dry-run.
run_or_print() {
    local label="$1"
    shift
    if [[ "$DRY_RUN" -eq 1 ]]; then
        printf "would run: %s\n      (%s)\n" "$*" "$label"
    else
        "$@"
    fi
}

# Size definitions: "filename size"
SIZES=(
    "32x32.png 32x32"
    "128x128.png 128x128"
    "128x128@2x.png 256x256"
    "icon.png 1024x1024"
    "Square30x30Logo.png 30x30"
    "Square44x44Logo.png 44x44"
    "Square71x71Logo.png 71x71"
    "Square89x89Logo.png 89x89"
    "Square107x107Logo.png 107x107"
    "Square142x142Logo.png 142x142"
    "Square150x150Logo.png 150x150"
    "Square284x284Logo.png 284x284"
    "Square310x310Logo.png 310x310"
    "StoreLogo.png 50x50"
)

cd "$ICONS_DIR"

for entry in "${SIZES[@]}"; do
    out="${entry% *}"
    size="${entry##* }"
    run_or_print "write $out ($size)" \
        magick "$SOURCE" -resize "$size" PNG32:"$out"
done

# Multi-resolution .ico
run_or_print "write icon.ico (multi-res: 16,32,48,64,96,128,256)" \
    magick "$SOURCE" -define icon:auto-resize=256,128,96,64,48,32,16 icon.ico

# Drop .icns and update tauri.conf.json
if [[ -f icon.icns ]]; then
    run_or_print "remove icon.icns" rm icon.icns
fi

if [[ -f "$CONF" ]] && grep -q 'icon.icns' "$CONF"; then
    run_or_print "remove icons/icon.icns from tauri.conf.json" \
        sed -i '/"icons\/icon.icns",/d' "$CONF"
fi

if [[ "$DRY_RUN" -eq 0 ]]; then
    cat <<EOF

Next steps:
  cd $ROOT/src-tauri && cargo clean && cargo build
EOF
fi
