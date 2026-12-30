# 0001. Tauri v2 + SolidJS, Clean Architecture in a Rust workspace

Date: 2026-12-30 · Status: accepted

## Context

A small always-running app: an icon with numbers in the macOS menu bar or the
Windows/Linux tray, a popover panel and a settings window with onboarding. It must start
fast, idle at near-zero CPU and memory, and run on macOS, Windows and Linux from one code
base. The data comes from local CLIs, so the core is process management and parsing.

## Decision

- **Shell: Tauri v2.** Native tray/menu-bar API on all three systems, the system webview
  instead of a bundled browser (installer ~5–10 MB, ~30–50 MB RAM), a Rust core for
  processes and parsing, a signed auto-updater.
- **UI: SolidJS + Vite + TypeScript.** Fine-grained reactivity without a virtual DOM:
  ~10 KB of runtime, cheap updates when one number changes. No UI kit: the panel is
  small and its look is ours.
- **Layers, each its own crate, dependencies pointing inward:**
  - `limits-domain`: entities and rules (accounts, usage windows, levels, alerts). Pure
    Rust, std only.
  - `limits-application`: use cases in `LimitsService`, and the ports they need
    (`UsageReader`, stores, clock, notifier, discovery, sign-in).
  - `limits-infrastructure`: adapters (CLI readers, JSON stores, process runner).
  - `src-tauri`: presentation (tray, windows, commands, DTOs) and the composition root.
  - The UI knows only the contract in `ui/api/backend.ts`. A mock backend implements it
    too, so every screen can be built and checked in a browser without Rust.

## Alternatives

- **Electron:** the same web UI, but ~100 MB installers and 150+ MB RAM for a tray icon.
- **Native per platform (Swift, WinUI, GTK):** the best fit on each system, three code
  bases.
- **Flutter / Qt:** one code base, but weaker tray support and heavier runtimes.
- **React** in place of Solid: more familiar, larger and slower for no gain here.
- **Solid 2.0:** `vite-plugin-solid` supports only 1.x so far.

## Consequences

- Rendering differs a little between WebKit (macOS, Linux) and WebView2 (Windows).
- The tray image is drawn in Rust (`resvg`), not in the webview; see ADR 0003.
- Linux tray icons report no clicks, so the panel opens from the icon's menu there.
