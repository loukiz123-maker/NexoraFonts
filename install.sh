#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
BIN=${1:-"$ROOT/target/release/nexorafonts"}
[ -x "$BIN" ] || { echo "Сначала выполните cargo build --release" >&2; exit 1; }
mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/scalable/apps"
install -m 755 "$BIN" "$HOME/.local/bin/nexorafonts"
install -m 644 "$ROOT/NexoraFonts.desktop" "$HOME/.local/share/applications/nexorafonts.desktop"
install -m 644 "$ROOT/icons/nexorafonts.svg" "$HOME/.local/share/icons/hicolor/scalable/apps/nexorafonts.svg"
echo "NexoraFonts установлен для пользователя. Системные шрифты не изменяются."
