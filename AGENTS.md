# AGENTS.md

Rules for any coding agent (Claude Code, Codex, …) working in this repository.
Talk to the owner in Russian; code, comments, commits and docs are in English.

## What this is

Agent Limits: a small cross-platform (macOS, Windows, Linux) menu bar / tray app that
shows how much of Codex, Claude Code and Antigravity subscriptions is left, read through
the providers' own CLIs. Tauri v2 + Rust core + SolidJS UI.

## Architecture (Clean Architecture, dependencies point inward)

| Layer | Where | May depend on |
|---|---|---|
| Domain — entities and rules, no I/O | `crates/domain` | std only |
| Application — use cases and ports (traits) | `crates/application` | domain |
| Infrastructure — CLI adapters, files, processes | `crates/infrastructure` | domain, application ports |
| Presentation + composition root — Tauri shell, tray, windows, commands, DTOs | `src-tauri` | all of the above |
| UI — SolidJS, talks only through `ui/api/backend.ts` | `ui/` | the contract in `ui/api/types.ts` |

- New behaviour starts in the domain or the application layer with a unit test; adapters
  stay thin.
- The UI ↔ core contract is `ui/api/types.ts` ⇄ `src-tauri/src/dto.rs`. Change both together.
- Decisions with trade-offs get an ADR in `docs/adr/` (next free number).

## Rules

- Never read, copy or send the CLIs' auth tokens or cookies. Limits come from the CLIs'
  own interfaces (`codex app-server`, `claude -p` control requests, `agy usage --json`)
  and the files they write. See `docs/adr/0002-data-sources.md`.
- No model calls: nothing may spend the person's tokens.
- Child processes: always with a timeout, killed with their process group, no console
  window on Windows (`infrastructure::process`).
- Keep it small and fast: no new dependency without a reason in the PR / commit message.
- Style: `cargo fmt`, `cargo clippy --all-targets -- -D warnings`, Google style for
  TypeScript; run prettier only on files you changed.

## Checks (Definition of Done)

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run typecheck && npm test && npm run build
```

UI changes are also checked in a browser with the mock backend: `npm run dev`, then
`http://localhost:1420/?window=panel` and `?window=settings` (`&mock=onboarding|empty|errors`).
