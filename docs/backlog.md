# Backlog

Found in the review of 2026-12-31 and left for later, each with why. Fixed findings are
in the git history of that day.

## Correctness

- **A failed config save leaves the change in memory.** Every use case changes `State`
  and then saves; on a full disk the command fails but the change stays (removing an
  account is the worst case). Fix: build the changed config, save it, then swap it in.
  Rare, and touches every use case.
- **An old sign-in's events can land on a new one's card.** `LoginEvent` carries only the
  account id; a replaced sign-in may send `Cancelled` after the new one's `Started`. Fix:
  an attempt id in every event, stale ones dropped in Rust. Also send `signingIn` in the
  state so a reopened settings window shows a running sign-in.
- **A model group that disappears can still "restore".** `AlertMemory` keeps windows the
  provider no longer reports; at their old reset time a "limit restored" notification
  fires. Fix: after a full read, forget windows that are no longer listed.
- **The headline isn't re-picked when it resets locally.** Between the reset time and the
  next state publish (up to a minute) the panel shows "waiting" even if the other window
  still holds. Fix: re-pick the headline in the UI by `settings.headline`.
- **The Codex history fallback hides a failed live read.** The snapshot from the session
  files looks like a live one; the source never reaches the UI. Fix: carry the source
  and the live error to the DTO.

## Windows and Linux

- **Several monitors with different scaling**: the maximum height and the placement use
  the panel's current monitor and scale, not the target one; on macOS the tray rectangle
  is in physical pixels while `monitor_from_point` compares logical bounds. Needs real
  multi-monitor setups to fix and test.
- **CLI process trees on Windows** survive a cancel or a timeout when the CLI is an npm
  `.cmd` wrapper. Fix: a Job Object with kill-on-close. On Unix, escalate to `SIGKILL`
  for the group after a grace period.
- **Launch at login can fail silently**: the error is only logged. Fix: report it back and
  roll the switch back.
- **CLI detection runs inside `setup`** and reads the login shell's output without a
  bound on the read itself (a background child holding stdout would hang it). Fix: detect
  off the main thread, one timeout over spawn, read and exit.
- **A blur in the first 300 ms after opening is ignored**, and may never come again. Fix:
  re-check focus once the guard ends.

## Performance

- **A slow provider holds the whole heartbeat**: `tick()` awaits every read before the
  next round. Fix: start due reads as their own tasks.
- **Sign-in output is read without bounds** (`lines()` and every URL kept). Fix: the
  bounded line reader used elsewhere.
- **Discovery starts every found profile's CLI at once.** Fix: at most four at a time.

## UI

- **Encoder deck with many accounts**: the dial grid doesn't scroll, so past three rows
  of four it pushes the account list out. Fix: cap it at two rows or scroll it with the
  list.
- **Repeated controls in Settings → Accounts** ("Watch", "In tray", "Remove") have the
  same accessible name on every row. Fix: name them after the account.
- **The browser mock always reports macOS**, so Glass in a browser shows the see-through
  card; opening settings from the mock panel drops the `theme` parameter.

## Ideas for the Glass panel

- Hold Option (Alt) to swap the countdowns for clock times ("today 18:40").
- Click a row to unfold every pool, the e-mail and plan, and when it was last read.
- A pace mark on each bar: where the share left would be if usage were even across the
  window, so "ahead" and "behind" read at a glance.
- A per-row context menu: refresh this account, open the provider's usage page.
- When one profile runs out, point at another profile of the same provider with room.
- A privacy mode that hides names and e-mails for screen sharing.
