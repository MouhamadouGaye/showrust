#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

if [ ! -f .env ]; then
  echo "Fichier .env absent. Copie .env.example vers .env et complète-le."
  exit 1
fi
if ! command -v cargo >/dev/null 2>&1; then
  echo "Cargo introuvable. Lance d'abord ./install.sh"
  exit 1
fi

echo "Compilation en mode production..."
cargo build --release

# Charger les variables d'environnement depuis .env sans exposer leur valeur.
set -a
# shellcheck disable=SC1091
source .env
set +a

export APP_HOST="${APP_HOST:-127.0.0.1}"
export APP_PORT="${APP_PORT:-3001}"

echo "Rust Academy démarre sur http://${APP_HOST}:${APP_PORT}"
echo "Arrêt : Ctrl+C"
exec ./target/release/rust-academy
