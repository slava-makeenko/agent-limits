# Product

<!-- impeccable:product-schema 1 -->

## Platform

web

## Users

Developers who code with AI agents (Codex, Claude Code, Antigravity) on paid plans, often with
more than one account per provider (work and personal, or several plans to spread the load).
They install it from GitHub on macOS, Windows or Linux and meet it first through onboarding,
without anyone to explain it. Their job: keep a running sense of how much of each 5-hour and
weekly limit is left, notice early when one is running out, and know when it comes back.

The owner is one of these users and uses it daily; the product is public, so every screen must
make sense to a stranger.

## Product Purpose

A glanceable, always-on readout of AI coding limits across providers and accounts, living in
the macOS menu bar or the Windows/Linux tray. Success: a glance at the menu bar answers "am I
fine?", opening the panel answers "how much is left where, and when does it reset?" in a few
seconds, and nothing interrupts work unless a limit actually gets low or comes back.

## Positioning

One place for every provider and every account, read through each provider's own CLI: it never
touches tokens or credential files and never calls a model, so checking costs nothing and leaks
nothing. Onboarding finds the accounts already on the computer and signs new ones in through the
provider's own browser flow.

## Operating Context

- Lives beside the person's work: an icon in the menu bar or tray, a popover panel (320 px wide)
  under it, a settings window for onboarding and account management.
- The panel is opened regularly, several times an hour, for a quick read of the whole picture;
  it must be readable at a glance, then closes.
- People who use it often work in full-screen apps and terminals; the panel opens over them.
- Light and dark system themes both occur; the menu bar follows the system.

## Capabilities and Constraints

- Providers: Codex (several accounts), Claude Code (several accounts), Antigravity (one per
  computer). Each account has 5-hour and weekly windows; Claude may add per-model weekly windows,
  Antigravity has model groups, each with 5 h and weekly.
- Per window: share left, reset time; per account: label, e-mail, plan, status (ok, refreshing,
  signed out, CLI not installed, no data, error, stale numbers).
- Levels: warning at ≤30% left, critical at ≤10% (both adjustable); notifications on crossing a
  level and on recovery.
- Menu bar on macOS: up to three accounts, each shown separately with its glyph and percentage;
  more than three, one glyph per provider showing the lowest percentage among its accounts.
  Windows/Linux trays: square icons only, a number inside.
- Must stay in the panel: the 5 h / 7 d side-by-side windows with percentage and bar per account,
  e-mail and plan per account, the countdown to each reset, and density that shows every account
  without scrolling (typical: 3 to 6 accounts).
- English and Russian, following the system language.
- Rendered in the system webview (WebKit on macOS and Linux, WebView2 on Windows) by Tauri v2
  with SolidJS; system fonts; the tray image is drawn separately in Rust.
- Undecided: a desktop widget and per-reset actions (reset credits) are later, not in this
  product yet.

## Brand Commitments

- Name: Agent Limits.
- Provider glyphs are the app's own simple marks, never the providers' logos.
- Craft bar: polished macOS utility apps such as CleanMyMac; a reference for finish, not a look
  to copy.
- The owner prefers confident restraint over glow, neon and effect-heavy styling.

## Evidence on Hand

- Real usage from the owner's four accounts (2 × Codex, Claude, Antigravity) seen in the running
  app; e-mails are personal and never go into screenshots, docs or the repository.
- Synthetic fixtures for every state in `ui/api/fixtures.ts` (browser mock:
  `?window=panel|settings&mock=default|onboarding|empty|errors`).
- No users, testimonials, download numbers or press exist; none may be invented.

## Product Principles

1. Glance first: the menu bar and the top of the panel answer "am I fine?" before any detail.
2. Quiet until it matters: colour and notifications are spent only on low and recovered limits.
3. Every account at once: no scrolling, no tabs, for the usual handful of accounts.
4. Trust through restraint: no token access, no model calls, and a surface that looks as
   careful as the promise.
5. A stranger can set it up alone: onboarding explains itself and finds what is already there.
