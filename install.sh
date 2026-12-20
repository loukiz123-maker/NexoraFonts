#!/bin/sh
set -eu
ROOT=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
BIN=${1:-"$ROOT/target/release/nexoraconvert"}
[ -x "$BIN" ] || { echo "Сначала выполните cargo build --release" >&2; exit 1; }
mkdir -p "$HOME/.local/bin" "$HOME/.local/share/applications" "$HOME/.local/share/icons/hicolor/scalable/apps"
install -m 755 "$BIN" "$HOME/.local/bin/nexoraconvert"
install -m 644 "$ROOT/nexoraconvert.desktop" "$HOME/.local/share/applications/nexoraconvert.desktop"
install -m 644 "$ROOT/icons/nexoraconvert.svg" "$HOME/.local/share/icons/hicolor/scalable/apps/nexoraconvert.svg"
echo "Установлено. Убедитесь, что ~/.local/bin входит в PATH; перезапустите меню приложений при необходимости."
