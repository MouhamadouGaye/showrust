#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")"

echo "== Vérification des outils =="
if ! command -v xcode-select >/dev/null 2>&1 || ! xcode-select -p >/dev/null 2>&1; then
  echo "Installation des outils de ligne de commande Apple..."
  xcode-select --install || true
  echo "Termine l'installation proposée par macOS, puis relance ./install.sh"
  exit 1
fi

if ! command -v rustc >/dev/null 2>&1 || ! command -v cargo >/dev/null 2>&1; then
  echo "Rust n'est pas installé. Installation via rustup..."
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  # shellcheck disable=SC1091
  source "$HOME/.cargo/env"
fi

if [ ! -f .env ]; then
  cp .env.example .env
  echo "Fichier .env créé depuis .env.example. Pense à le compléter."
fi

echo "Compilation de Rust Academy..."
cargo build --release
echo "Installation terminée. Lance ./deploy.sh pour démarrer."
