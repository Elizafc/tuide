#!/usr/bin/env bash
set -euo pipefail

# ── Color helpers ──────────────────────────────────────────────────────────
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
RED='\033[0;31m'
NC='\033[0m'

log_info()  { echo -e "${GREEN}[INFO]${NC}  $1"; }
log_warn()  { echo -e "${YELLOW}[WARN]${NC} $1"; }
log_error() { echo -e "${RED}[ERROR]${NC} $1"; exit 1; }

# ── Variables ──────────────────────────────────────────────────────────────
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
HOME_DIR="$HOME"

log_info "Starting dev-environment deployment from: $SCRIPT_DIR"

# ── 1. Install dependencies from dependencies.txt ─────────────────────────
DEPS_FILE="dependencies.txt"
if [[ -f "$SCRIPT_DIR/$DEPS_FILE" ]]; then
    log_info "Installing packages from $DEPS_FILE..."

    # Detect package manager
    if command -v apt-get &>/dev/null; then
        PKG_CMD="sudo apt-get install -y"
    elif command -v pacman &>/dev/null; then
        PKG_CMD="sudo pacman -S --noconfirm"
    elif command -v dnf &>/dev/null; then
        PKG_CMD="sudo dnf install -y"
    elif command -v brew &>/dev/null; then
        PKG_CMD="brew install"
    else
        log_error "No supported package manager found (apt, pacman, dnf, brew)."
    fi

    while IFS= read -r line || [[ -n "$line" ]]; do
        [[ -z "$line" || "$line" =~ ^[[:space:]]*# ]] && continue
        dep="$(echo "$line" | xargs)"
        log_info "  → Installing: $dep"
        $PKG_CMD "$dep"
    done < "$SCRIPT_DIR/$DEPS_FILE"
    log_info "Dependencies installed successfully."
else
    log_warn "File '$DEPS_FILE' not found in root. Skipping dependency install."
fi

# ── 2. Install & configure Rust ──────────────────────────────────────────
log_info "Configuring Rust toolchain..."

rustup install stable
rustup default stable
log_info "Rust configured: $(rustup show active-toolchain)"

# ── 3. Deploy files ──────────────────────────────────────────────────────
log_info "Deploying repository contents..."

# Helper functions
copy_file() {
    local src="$1" dest="$2"
    [[ ! -f "$src" ]] && return

    mkdir -p "$(dirname "$dest")"
    if [[ -e "$dest" ]]; then
        local backup="${dest}.$(date +%Y%m%d%H%M%S).bak"
        mv "$dest" "$backup"
        log_info "  Backed up existing file -> $(basename $backup)"
    fi
    cp "$src" "$dest"
    log_info "  Copied $(basename "$src") -> $dest"
}

copy_dir() {
    local src="$1" dest="$2"
    [[ ! -d "$src" ]] && return

    mkdir -p "$dest"
    (cd "$src" && cp -a . "$dest/")
    log_info "  Deployed $(basename "$src") -> $dest"
}

# ── MAPPING SECTION ──────────────────────────────────────────────────────
# Update the lines below to map your repo's folders to system paths.
# Example: copy_file "repo_path/file" "/system/path"

# 1. Dotfiles (Files in repo root)
copy_file "$SCRIPT_DIR/bashrc" "$HOME_DIR/.bashrc"
# copy_file "$SCRIPT_DIR/zshrc" "$HOME_DIR/.zshrc"

# 2. Config Folders
copy_dir "$SCRIPT_DIR/config" "$HOME_DIR/.config"

# 3. Bin Folders (Executables)
copy_dir "$SCRIPT_DIR/bin" "$HOME_DIR/bin"

# 4. System Config (Requires sudo/root privileges)
if [[ -d "$SCRIPT_DIR/etc" ]]; then
    if [[ $EUID -ne 0 ]]; then
        log_warn "Skipping /etc deployment (requires root). Re-run with sudo."
    else
        copy_dir "$SCRIPT_DIR/etc" "/etc"
    fi
fi

log_info "✅ Setup complete. Restart your terminal or run: source ~/.bashrc"
