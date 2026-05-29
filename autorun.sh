#!/usr/bin/env bash
# Schnellstart: Prerequisites prüfen/installieren und App starten
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

BUILD_MODE=false
if [[ "${1:-}" == "--build" ]]; then
  BUILD_MODE=true
fi

log_ok()   { echo "[OK]    $*"; }
log_info() { echo "[INFO]  $*"; }
log_warn() { echo "[WARN]  $*"; }
log_err()  { echo "[FEHLER] $*" >&2; }

# --- 1. Xcode Command Line Tools ---
if ! xcode-select -p &>/dev/null; then
  log_err "Xcode Command Line Tools fehlen."
  echo "        Bitte installieren: xcode-select --install"
  exit 1
fi
log_ok "Xcode Command Line Tools"

# --- 2. Homebrew ---
BREW=""
for candidate in /opt/homebrew/bin/brew /usr/local/bin/brew; do
  if [[ -x "$candidate" ]]; then
    BREW="$candidate"
    break
  fi
done
if [[ -z "$BREW" ]] && command -v brew &>/dev/null; then
  BREW="$(command -v brew)"
fi
if [[ -z "$BREW" ]]; then
  log_err "Homebrew nicht gefunden."
  echo "        Installation: https://brew.sh"
  exit 1
fi
log_ok "Homebrew ($BREW)"

# --- 3. Pakete installieren ---
ensure_brew_pkg() {
  local pkg="$1"
  if "$BREW" list --versions "$pkg" &>/dev/null; then
    log_ok "$pkg bereits installiert"
  else
    log_info "Installiere $pkg …"
    "$BREW" install "$pkg"
    log_ok "$pkg installiert"
  fi
}

ensure_brew_pkg openssl
ensure_brew_pkg node
ensure_brew_pkg rust

# --- 4. Rust-Toolchain ---
export PATH="/opt/homebrew/bin:/usr/local/bin:$HOME/.cargo/bin:$PATH"

if ! command -v cargo &>/dev/null; then
  log_info "Installiere rustup …"
  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
  source "$HOME/.cargo/env" 2>/dev/null || true
  export PATH="$HOME/.cargo/bin:$PATH"
fi

if command -v rustup &>/dev/null; then
  rustup default stable &>/dev/null || true
fi
log_ok "Rust: $(cargo -V 2>/dev/null || echo 'nicht gefunden')"

# --- 5. Versionen anzeigen ---
log_ok "OpenSSL: $(openssl version)"
log_ok "Node:    $(node -v)"
log_ok "npm:     $(npm -v)"

# --- 6. npm install ---
if [[ ! -d node_modules ]] || [[ package-lock.json -nt node_modules ]]; then
  log_info "npm install …"
  npm install
else
  log_ok "node_modules vorhanden"
fi

# --- 7. App starten ---
if $BUILD_MODE; then
  log_info "Release-Build …"
  npm run tauri build
  APP_PATH=$(find src-tauri/target/release/bundle/macos -name "*.app" -maxdepth 1 2>/dev/null | head -1)
  if [[ -n "$APP_PATH" ]]; then
    log_ok "Starte $APP_PATH"
    open "$APP_PATH"
  else
    log_err "Keine .app im Bundle-Ordner gefunden."
    exit 1
  fi
else
  log_info "Starte Entwicklungsmodus (tauri dev) …"
  npm run tauri dev
fi
