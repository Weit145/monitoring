#!/usr/bin/env bash
set -euo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
BIN="$ROOT/target/release/monitoring"
APP_ID="monitoring"
APPS_DIR="$HOME/.local/share/applications"
ICONS_DIR="$HOME/.local/share/icons/hicolor/scalable/apps"

if [[ ! -x "$BIN" ]]; then
  echo "Binary not found at $BIN — building release..."
  (cd "$ROOT" && cargo build --release)
fi

mkdir -p "$APPS_DIR" "$ICONS_DIR"
install -m 0644 "$ROOT/assets/monitoring.svg" "$ICONS_DIR/$APP_ID.svg"

exec_quoted=${BIN//\\/\\\\}
exec_quoted=${exec_quoted//\"/\\\"}
exec_quoted=${exec_quoted//\$/\\\$}
exec_quoted=${exec_quoted//\`/\\\`}

cat > "$APPS_DIR/$APP_ID.desktop" <<EOF
[Desktop Entry]
Type=Application
Name=Monitoring
Name[ru]=Мониторинг
Comment=Minimal system tray monitor: CPU, RAM, network and disk
Comment[ru]=Минималистичный монитор в трее: ЦП, ОЗУ, сеть и диск
Exec="$exec_quoted"
Icon=$APP_ID
Terminal=false
Categories=System;Monitor;
Keywords=monitor;system;cpu;ram;network;disk;tray;
StartupNotify=false
EOF

if command -v desktop-file-validate >/dev/null 2>&1; then
  desktop-file-validate "$APPS_DIR/$APP_ID.desktop"
fi
if command -v update-desktop-database >/dev/null 2>&1; then
  update-desktop-database "$APPS_DIR" >/dev/null 2>&1 || true
fi
if command -v gtk-update-icon-cache >/dev/null 2>&1; then
  gtk-update-icon-cache -f -t "$HOME/.local/share/icons/hicolor" >/dev/null 2>&1 || true
fi

if command -v gsettings >/dev/null 2>&1; then
  python3 - "$APP_ID.desktop" <<'PY'
import ast
import subprocess
import sys

desktop = sys.argv[1]
out = subprocess.check_output(
    ["gsettings", "get", "org.gnome.shell", "favorite-apps"], text=True
)
favorites = ast.literal_eval(out)
if desktop not in favorites:
    favorites.append(desktop)
    value = "[" + ", ".join("'" + item.replace("'", "\\'") + "'" for item in favorites) + "]"
    subprocess.check_call(
        ["gsettings", "set", "org.gnome.shell", "favorite-apps", value]
    )
PY
fi

echo "Installed $APP_ID.desktop and pinned it to the dock."
