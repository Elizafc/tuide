# 🖥️ Dev Environment

> A distraction-free, terminal-focused Linux setup inspired by the [WriterDeck philosophy](https://www.youtube.com/watch?v=E7vFdy4BEAY).

---

## 📖 Overview

Tired of bloated desktop environments, endless browser tabs, and notification fatigue pulling you away from actual work? This repository automates the creation of a **dedicated coding workstation**: a clean, terminal-native environment focused purely on development.

Borrowing from the *WriterDeck* concept, this setup strips away the unnecessary and leaves you with exactly what you need to code: a lightweight OS, a powerful terminal, a fast editor, and your essential tools. No fluff. Just focus.

---

## ✨ Features

- 🎯 **Distraction-Free TTY Workflow**: No GUI, no background services, no distractions.
- 🐧 **Distro-Agnostic Dependency Mapping**: Automatically detects `apt`, `pacman`, `dnf`, or `brew` and translates generic package names to their correct distribution equivalents.
- ⚙️ **Automated Deployment**: Installs dependencies, configures `rustup`, and deploys dotfiles/configs to standard locations.
- 🖋️ **Editor-First Configuration**: Pre-configured for Neovim + Tmux, with VimWiki support and a clean terminal multiplexer layout.
- 🔄 **Sync-Ready Design**: Intended to work alongside `syncthing` or git for seamless dotfile synchronization across machines.

> ⚠️ **Note**: Running it on Debian might need you to use the experimental repository and need you to set it up.

---

## 📦 Installation

### Prerequisites

- A fresh Linux installation (Debian/Ubuntu, Arch/Manjaro, Fedora/RHEL, or macOS)
- `sudo` access
- Active internet connection
- Bash shell (v4.0+)

### Quick Setup

```bash
# 1. Clone this repository
git clone https://codeberg.org/cotheus/dev-environment.git
cd dev-environment

# 2. Run the installation
./setup.sh
```

> ⚠️ **Note**: If `./setup.sh` is doesn't execute run `chmod +x setup.sh` and then try `.setup.sh` again.

### Post-Installation

```bash
# Reboot you machine
sudo reboot

# Verify Rust toolchain
rustc --version
cargo --version
```

---

## 🎨 Inspiration & Philosophy

This project is inspired by the [**WriterDeck** video by Veronica Explains](https://www.youtube.com/watch?v=E7vFdy4BEAY), which explores the idea of dedicating a machine solely to distraction-free work. The core belief is simple: **fewer tools = deeper focus**.

By removing graphical overhead, browser distractions, and configuration bloat, you reclaim your attention for what actually matters: writing code, solving problems, and shipping work.

---

## 🙏 Acknowledgments

- [WriterDeck Concept & Video](https://www.youtube.com/watch?v=E7vFdy4BEAY) — For the focus-first philosophy
- [awesome-readme](https://github.com/matiassingers/awesome-readme) — For README structure inspiration
- The open-source community for `kmscon`, `tmux` and `neovim`.

---
*Made with focus in mind. 🚀*
