# 0003. Tray image drawn in Rust; one headline number per account; quiet alerts

Date: 2026-12-30 · Status: accepted

## Context

The menu bar shows a provider icon and the percentage left for each account. Windows and
Linux trays show only square icons, and there is no text next to them. The numbers must
be readable at a glance, sharp on HiDPI screens, and follow the light or dark theme.

## Decision

- **Drawing.** The tray image is an SVG drawn with `resvg` in the core.
  - macOS: one status item holding a strip of all accounts (glyph, an initial when a
    provider has more than one account, the percentage). It is 44 px tall, so it stays
    sharp at the menu bar's 22 pt on Retina.
  - Windows/Linux: one 32×32 badge per account, with the number in the colour of its
    level. A setting combines them into one.
  - The image is redrawn only when its content changes.
- **Headline.** Each account shows one number: by default the lowest remaining of its
  current windows ("tightest"); a setting switches to the 5-hour window ("short").
- **Levels.** At ≤30% left the number turns yellow, at ≤10% red. Both thresholds can be
  changed in settings.
- **Alerts.**
  - A notification goes out when a window drops to a worse level, and when it recovers
    ("restored": the window has reset or the remaining share went up).
  - The first sight of a window is silent, so starting the app never notifies.
  - The alert memory is saved with the cache, so a restart does not repeat alerts.
  - Each kind of alert can be turned off.
- **Resets.** Only shown as a countdown. Per-reset actions, such as notifying when the 5 h
  window resets, are left for later.

## Consequences

- Fonts come from the system (SF on macOS, Segoe UI on Windows, fontconfig on Linux). A
  missing font falls back without failing the drawing.
- macOS template images are not used, because the levels need colour. The colours are
  picked for light and dark menu bars separately.
