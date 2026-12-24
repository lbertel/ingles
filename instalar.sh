#!/bin/sh
# Compila la aplicación y la añade al menú (fuzzel). Solo toca ~/.local; no necesita sudo.
# Para quitarla: rm ~/.local/bin/ingles ~/.local/share/applications/ingles.desktop
set -eu
cd "$(dirname "$0")"
cargo build --release --bin ingles
install -Dm755 target/release/ingles "$HOME/.local/bin/ingles"
mkdir -p "$HOME/.local/share/applications"
cat > "$HOME/.local/share/applications/ingles.desktop" <<FIN
[Desktop Entry]
Type=Application
Name=Inglés
Comment=Practicar inglés hablando
Exec=$HOME/.local/bin/ingles
Icon=accessories-dictionary
Categories=Education;Languages;
Terminal=false
FIN
echo "Listo: búscala como «Inglés» en fuzzel."
