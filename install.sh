#!/bin/bash

# NASA Wallpaper - Script di installazione automatica
# Questo script installa nasa-wallpaper nel sistema

set -e

PROJECT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
BINARY_PATH="$PROJECT_DIR/target/release/nasa-wallpaper"
INSTALL_DIR="/usr/local/bin"

echo "🚀 NASA Wallpaper - Installatore"
echo "=================================="

# Controlla se il binario esiste
if [ ! -f "$BINARY_PATH" ]; then
    echo "❌ Errore: Binario non trovato in $BINARY_PATH"
    echo "Compila prima con: cargo build --release"
    exit 1
fi

# Controlla i permessi di root
if [ "$EUID" -ne 0 ]; then
    echo "⚠️  Questo script richiede permessi di root (sudo)"
    exit 1
fi

echo "✅ Binario trovato: $BINARY_PATH"

# Installa il binario
echo "📦 Installazione del binario in $INSTALL_DIR..."
cp "$BINARY_PATH" "$INSTALL_DIR/nasa-wallpaper"
chmod +x "$INSTALL_DIR/nasa-wallpaper"

# Installa il servizio systemd
echo "⚙️  Installazione del servizio systemd..."
cp "$PROJECT_DIR/nasa-wallpaper.service" /etc/systemd/user/
systemctl --user daemon-reload

echo ""
echo "✨ Installazione completata!"
echo ""
echo "Prossimi step:"
echo "1. Abilita il servizio: systemctl --user enable nasa-wallpaper.service"
echo "2. Avvia manualmente: nasa-wallpaper once"
echo "3. Verifica: systemctl --user status nasa-wallpaper.service"
echo ""
