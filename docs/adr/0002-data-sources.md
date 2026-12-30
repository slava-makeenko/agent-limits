# 0002. Limits come from each provider's own CLI; tokens are never read

Date: 2026-12-30 · Status: accepted

## Context

Codex, Claude Code and Antigravity know the person's remaining limits. Reading their
credential files and calling the providers' private HTTP APIs would be quick, but it
means handling OAuth tokens: a security risk, and the code would break whenever the
token format changes.

## Decision

Ask the installed CLI, the way the person would. No token, cookie or credential file is
opened, and no model is called, so reading limits uses no tokens.

| Provider | Live read | Account | Fallback |
|---|---|---|---|
| Codex | `codex app-server --stdio`: JSON-RPC `initialize`, `account/read`, `account/rateLimits/read` | `CODEX_HOME` per account | latest `rate_limits` record in `$CODEX_HOME/sessions/**/rollout-*.jsonl` |
| Claude Code | `claude -p --input-format stream-json …`, control request `get_usage`, with hooks and MCP servers off | `CLAUDE_CONFIG_DIR` per account; `claude auth status --json` for e-mail and plan | none |
| Antigravity | `agy usage --json` | one per computer; `agy login --status` | none |

- **Multiple accounts.** Codex and Claude keep each sign-in in its own config folder.
  The app finds existing folders (the defaults, `~/.codex-accounts/*`,
  `~/.claude-accounts/*`) and creates new ones itself. A new Codex folder gets
  `cli_auth_credentials_store = "file"`, so two accounts do not share one keychain
  entry. Signing in runs the CLI's own browser flow (`codex login`,
  `claude auth login --claudeai`, `agy login`), so no terminal is needed.
- **Processes.** Each child runs in its own process group with the temp dir as working
  directory, a timeout, and output caps (4 MB a line, 1 MB a run). It is killed with its
  group on timeout or drop. On Windows it gets no console window.
- **PATH.** Apps started from Finder or the Dock get a bare PATH. The app takes the PATH
  of the person's login shell (`$SHELL -ilc`, 3 s timeout) and adds the usual install
  folders.
- **Schedule.** Codex is read every 2 min, Claude and Antigravity every 5 min, signed-out
  or missing CLIs every 15 min. When the panel opens, accounts older than half their
  interval are read again. Identity (e-mail, plan) is read every 6 h.

## Consequences

- A CLI update can change these formats. Parsers ignore unknown fields, keep the last
  good numbers on error, and the UI marks them stale.
- A read costs a process start: about 1–3 s for Codex, 1 s for Claude, 4 s for
  Antigravity. Reads run concurrently and never block the UI.
- Providers without a CLI (later) will need an API key, kept in the system keychain.
