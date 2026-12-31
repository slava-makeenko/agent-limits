# Agent Limits

How much of your AI coding agents' limits is left, at a glance: in the macOS menu bar,
or in the Windows and Linux tray.

- **Codex** (ChatGPT plans), **Claude Code** (Claude plans) and **Antigravity**.
- **Several accounts** per provider (Codex, Claude): each with its own label, e-mail and
  plan.
- **The panel** shows the 5-hour and weekly windows of every account, the share left and
  when each window resets.
- **Colours and notifications.** The number turns yellow at 30% left and red at 10%
  (both adjustable). A notification is sent when a window gets low and when it is back.
- **Onboarding** finds the accounts already on this computer and signs new ones in
  through the provider's own browser flow, with no terminal.
- **English and Russian**, following the system language.

## Privacy

Limits are read by asking each provider's own CLI (`codex`, `claude`, `agy`), exactly as
you could yourself. The app never opens your tokens, cookies or credential files, never
calls a model, and sends nothing anywhere. Details:
[ADR 0002](docs/adr/0002-data-sources.md).

## Install

Download the build for your system from
[Releases](https://github.com/slava-makeenko/agent-limits/releases). Updates install
from the app (Settings → About).

The builds are not code-signed yet:

- **macOS:** the first time, right-click the app → Open. Or run
  `xattr -dr com.apple.quarantine "/Applications/Agent Limits.app"`.
- **Windows:** SmartScreen → More info → Run anyway.
- **Linux:** an AppImage, `.deb` or `.rpm`. The tray needs AppIndicator support, which
  GNOME provides through the AppIndicator extension.

The CLIs you want to watch must be installed and on your `PATH`.

## Build from source

You need Rust 1.92+, Node 22.12+ and the
[Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) for your system.

```sh
npm install
npm run tauri dev      # run
npm run tauri build    # installers in target/release/bundle
```

`tauri build` also signs the update files, so it needs the private key in
`TAURI_SIGNING_PRIVATE_KEY`. Without the key, build only the installers:
`npm run tauri build -- --config '{"bundle":{"createUpdaterArtifacts":false}}'`.

The UI runs in a browser with a mock core. After `npm run dev`, open these addresses:

- `http://localhost:1420/?window=panel`
- `http://localhost:1420/?window=settings&mock=onboarding` (other scenarios: `empty`,
  `errors`)

## Architecture

Clean Architecture in a Rust workspace; dependencies point inward:

```
crates/domain          entities and rules: accounts, usage windows, levels, alerts
crates/application     use cases (LimitsService) and the ports they need
crates/infrastructure  adapters: CLI readers, JSON stores, processes, sign-in
src-tauri              tray, windows, commands; wires everything together
ui                     SolidJS panel and settings; knows only ui/api/backend.ts
```

Why this stack and these choices: [docs/adr](docs/adr). UI specification:
[docs/ui-spec.md](docs/ui-spec.md).

## Checks

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
npm run typecheck && npm test && npm run build
```

## License

[MIT](LICENSE)
