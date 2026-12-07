# CLAUDE.md

This is the `rust-port` branch of a fork of Theta. The repository's conventions
for people and coding agents are in [AGENTS.md](AGENTS.md) and
[CONVENTIONS.md](CONVENTIONS.md); read them first. This file exists only on the
fork and adds what the Rust port needs on top. Upstream has no `CLAUDE.md`, so
nothing here conflicts with an upstream merge.

- The port, its architecture, gates and workflow: [rust/docs/rust-port.md](rust/docs/rust-port.md).
- What is ported and what proved it: [PARITY.md](PARITY.md).
- Where the last run stopped: the newest file in [rust/docs/handoffs/](rust/docs/handoffs/).
- Never push to, open a pull request against, or file an issue on
  `osogdata/theta`. Everything goes to `jonasbove/theta`.

## Agent skills

The skills are in `.claude/skills/` (from mattpocock/skills). How each one is
used in the port is in [rust/docs/rust-port.md](rust/docs/rust-port.md#working-method).

### Issue tracker

GitHub Issues on `jonasbove/theta`; always pass `--repo jonasbove/theta`. See `docs/agents/issue-tracker.md`.

### Triage labels

The five default labels: `needs-triage`, `needs-info`, `ready-for-agent`, `ready-for-human`, `wontfix`. See `docs/agents/triage-labels.md`.

### Domain docs

Single-context: `GLOSSARY.md` at the repository root, decisions in `rust/docs/adr/` (not `docs/adr/`: wherever a skill says `docs/adr/`, use `rust/docs/adr/`). See `docs/agents/domain.md`.
