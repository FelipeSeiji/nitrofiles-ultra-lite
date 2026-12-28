#!/bin/sh
set -eu
cd "$(dirname "$0")"
apps="${XDG_DATA_HOME:-$HOME/.local/share}/applications"
install -Dm755 nitrofiles "$HOME/.local/bin/nitrofiles"
mkdir -p "$apps"
cat > "$apps/nitrofiles.desktop" <<ENTRY
[Desktop Entry]
Type=Application
Name=NitroFiles Ultra Lite
Exec="$HOME/.local/bin/nitrofiles" %f
Icon=system-file-manager
Categories=System;FileTools;FileManager;
MimeType=inode/directory;
Terminal=false
ENTRY
