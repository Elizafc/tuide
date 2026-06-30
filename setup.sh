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

# ── Paths ──────────────────────────────────────────────────────────────────
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
DEPS_FILE="$SCRIPT_DIR/dependencies.txt"
HOME_DIR="$HOME"

log_info "Starting dev-environment deployment..."

# ── 1. Install dependencies from dependencies.txt ─────────────────────────
if [[ -f "$DEPS_FILE" ]]; then
    log_info "Found dependencies.txt. Installing packages..."

    # Detect package manager
    if command -v apt-get &>/dev/null; then
        PKG_MGR="apt"
        PKG_CMD="sudo apt-get install -y"
    elif command -v pacman &>/dev/null; then
        PKG_MGR="pacman"
        PKG_CMD="sudo pacman -S --noconfirm"
    elif command -v dnf &>/dev/null; then
        PKG_MGR="dnf"
        PKG_CMD="sudo dnf install -y"
    elif command -v brew &>/dev/null; then
        PKG_MGR="brew"
        PKG_CMD="brew install"
    else
        log_error "No supported package manager found."
    fi

    # ── Package Name Overrides ────────────────────────────────────────────
    # Mappings for packages with different names per distro
    declare -A PKG_OVERRIDES
    # Fonts: Arch uses ttf-..., Debian uses fonts-..., Fedora uses fonts-all
    PKG_OVERRIDES["jetbrains-mono-nerd"]="ttf-jetbrains-mono-nerd"

    # Build tools: Arch has base-devel, Debian build-essential
    PKG_OVERRIDES["build-tools"]="base-devel"

    # Helper to resolve names
    resolve_pkg_name() {
        local canonical="$1"

        # Special case for build-tools on DNF (Fedora/RHEL)
        if [[ "$canonical" == "build-tools" && "$PKG_MGR" == "dnf" ]]; then
            echo "gcc make autoconf automake"
            return
        fi

        if [[ -n "${PKG_OVERRIDES[$canonical]+_}" ]]; then
            # Map to distro-specific name
            local distro_name="${PKG_OVERRIDES[$canonical]}"

            # Special case: DNF tree-sitter is just 'tree-sitter'
            if [[ "$canonical" == "tree-sitter-cli" && "$PKG_MGR" == "dnf" ]]; then
                distro_name="tree-sitter"
            fi

            echo "$distro_name"
        else
            # No override, use canonical name
            echo "$canonical"
        fi
    }

    # Install Loop
    while IFS= read -r line || [[ -n "$line" ]]; do
        [[ -z "$line" || "$line" =~ ^[[:space:]]*# ]] && continue

        canonical_dep="$(echo "$line" | xargs)"
        resolved_dep="$(resolve_pkg_name "$canonical_dep")"

        log_info "  → Installing: $canonical_dep -> $resolved_dep ($PKG_MGR)"
        $PKG_CMD "$resolved_dep"
    done < "$DEPS_FILE"
    log_info "Dependencies installed successfully."
else
    log_warn "dependencies.txt not found. Skipping package install."
fi

# ── 2. Install & configure Rustup ─────────────────────────────────────────
log_info "Setting up Rust toolchain..."
if command -v rustup &>/dev/null; then
    log_info "rustup is already installed."
else
    log_info "Installing rustup..."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y
    export PATH="$HOME/.cargo/bin:$PATH"
fi

# Ensure 'stable' is installed and set as default
rustup install stable
rustup default stable
log_info "Rust toolchain configured: $(rustup show active-toolchain)"

# ── 3. Deploy repository contents ─────────────────────────────────────────
log_info "Deploying files to home directories..."

deploy_file() {
    local src="$1" dest="$2"
    [[ -f "$src" ]] || return

    mkdir -p "$(dirname "$dest")"

    if [[ -e "$dest" ]]; then
        local backup="${dest}.$(date +%s).bak"
        cp "$dest" "$backup"
        log_info "  Backed up $(basename $dest) → $backup"
    fi
    cp "$src" "$dest"
    log_info "  → $(basename $src) to $dest"
}

deploy_dir() {
    local src="$1" dest="$2"
    [[ -d "$src" ]] || return

    mkdir -p "$dest"
    cp -r "$src/." "$dest/"
    log_info "  → $(basename $src) to $dest"
}

# ── Directory Mapping ─────────────────────────────────────────────────────
deploy_dir "$SCRIPT_DIR/bin"              "$HOME_DIR/bin"
deploy_dir "$SCRIPT_DIR/dotfiles/config"  "$HOME_DIR/.config"
sudo cp  -r  "$SCRIPT_DIR/etc/."          "/etc"
log_info "  → $(basename $SCRIPT_DIR/etc/.) to /etc"
cp ".bashrc" "$HOME_DIR/"
log_info "  → $(basename .bashrc) to $HOME_DIR"

# /etc requires root privileges
if [[ $EUID -ne 0 && -d "$SCRIPT_DIR/etc" ]]; then
    log_warn "Skipping /etc deployment (requires sudo)."
fi

log_info "✅ Setup complete! You may need to restart your terminal or run: source ~/.bashrc"
