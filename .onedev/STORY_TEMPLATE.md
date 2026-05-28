## Goal
<!-- A clear, one‑sentence goal of this story. Example:
     "Write a step-by-step installation guide for Arch Linux covering both minimal TTY and DE setups." -->

## Priority
<!-- Use the OneDev Priority field – this is just a reminder.
     Critical / High / Medium / Low -->

## Labels
<!-- Suggested labels: `distro:xyz`, `docs`, `config`, `core` -->

## Distro (if applicable)
- **Distro name:**
- **Target versions:**
- **Package manager:**

---

## Sections to include in the guide
<!-- For distro guides, use this checklist. For config stories, replace with your own tasks. -->

- [ ] Package dependencies (exact command)
- [ ] Minimal TTY path (kmscon, cage, auto‑login)
- [ ] DE/WM terminal path (just tmux + nvim)
- [ ] Link configs with `scripts/link-configs.sh`
- [ ] Verification steps (expected screen, commands)
- [ ] Troubleshooting (common pitfalls)

## Related configs
- All configs live in `configs/` and are applied via `scripts/link-configs.sh`.
- Any special per‑distro notes should be inline in the guide.
