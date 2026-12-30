# UI specification

The UI is SolidJS 1.9 + TypeScript in `ui/`. One `index.html` renders one of two windows:

| Window | Label | Size | What it is |
|---|---|---|---|
| Panel | `panel` | 320 px wide, height fits content (max 560, then scroll) | Popover under the menu bar icon (macOS) / above the tray (Windows, Linux). Borderless, transparent window: the UI draws its own rounded card. Hidden when it loses focus. |
| Settings | `settings` | 640 × 560 | Normal window: onboarding on first run, then Accounts / General / About. |

Talk to the core only through `Backend` (`ui/api/backend.ts`) and the types in
`ui/api/types.ts`: that is the contract with Rust, do not change it. `connect()` picks the
real core inside Tauri and `ui/api/mock.ts` in a plain browser.

## Panel

Mirrors the Herdr "Limits" panel: dense, quiet, numbers first.

```
┌──────────────────────────────────────┐
│ Limits                      +  ↻  ⚙  │  header 28 px
│                                      │
│ ◼ Work            dev@x.com · Pro  ⟳ │  account row: glyph 13 px, label, identity (muted, truncated)
│ 5 h            62%   7 d         91% │  two meters side by side, gap 14 px
│ ▬▬▬▬▬▬▬▬▬───────   ▬▬▬▬▬▬▬▬▬▬▬▬▬▬─ │  bar 3 px, radius 2, track = raised colour
│ in 2 h 14 m          in 4 d 3 h      │  countdown, 9.5 px, dim
│                                      │
│ ✳ Claude                             │
│ …                                    │
│ ◆ Antigravity                        │
│ Gemini Models                        │  group name line, then 5 h / 7 d meters per group
│ 5 h  100%            7 d   99%       │
│ Claude and GPT models                │
│ …                                    │
│──────────────────────────────────────│
│ Updated 2 min ago               Quit │  footer 24 px, dim
└──────────────────────────────────────┘
```

- **Header:** title "Limits"; icon buttons 20 × 20: `+` → `openSettings("accounts")` (the
  settings window opens on the add form), `↻` → `refresh()` (spins while any account is
  refreshing), `⚙` → `openSettings()`. Tooltips on all three.
- **Accounts:** only `enabled` ones, in the given order. Label click → inline rename (input
  in place, Enter saves via `renameAccount`, Esc cancels, empty = default name).
- **Meters:** for the account's main pool (`group === null`) show the 5 h and the 7 d window
  side by side (any other lengths: label from minutes: `< 1440` → "N h", else "N d").
  Grouped windows (`group !== null`) get a group-name line each, then their meters.
  Percent = `Math.round(remainingPercent)` + "%". Bar width = remaining percent.
- **Colour of percent and bar:** `critical` → red, `warning` → yellow, `normal` → the
  provider's colour (Codex: neutral foreground/accent, Claude: `#D97757`, Antigravity:
  `#4C8DF6`). `stale` or `!current` → dim grey; `!current` shows "—" and countdown
  "waiting for update".
- **Countdown** (from `resetsAt`, re-rendered every 30 s): `< 60 min` → "in 14 min",
  `< 24 h` → "in 2 h 14 m", else "in 4 d 3 h"; null → "—".
- **Status instead of meters:** `signedOut` → muted "Not signed in" + small "Sign in"
  button (`signIn(id)`); `notInstalled` → "CLI not found" + hint; `noData` → "No limits
  reported"; `loading` → skeleton meters; `error` → keep last meters (dimmed) + small
  warning mark with `errorDetail` in its tooltip. `refreshing` → small spinner at the
  row's right edge.
- **Row tooltip:** label, identity (`email · plan · organization`), "Updated <time>",
  error detail, "Data may be out of date" when stale.
- **Empty state** (no enabled accounts): one sentence and a "Set up" button →
  `openSettings("accounts")`.
- **Footer:** "Updated <relative time of the newest measuredAt>"; "Quit" → `quit()`.
- **Keyboard:** Esc → `hidePanel()`. On mount and each time the window gets focus →
  `panelOpened()`.
- **Window size:** the document must not scroll horizontally; the card fills the window
  (`100vw × 100vh`), radius 12, 1 px border, its own background (no transparency tricks
  needed beyond `background: transparent` on `html, body`).

## Settings window

Plain document, no custom title bar. Left: nothing fancy — a tab row at the top.

### Onboarding (when `settings.onboardingCompleted` is false)

Four steps with Back / Continue, a step indicator, no tabs:

1. **Welcome.** One paragraph: what the app does (shows how much of Codex, Claude Code and
   Antigravity subscriptions is left, from the CLIs on this computer; nothing leaves the
   machine; no tokens are read). Continue.
2. **Accounts.** Calls `discover()` (show a spinner while it runs). Per provider:
   - header: provider glyph + name + "Found at <path>" or "Not installed" (muted, with
     the install hint: Codex `npm i -g @openai/codex`, Claude Code
     `curl -fsSL https://claude.ai/install.sh | bash`, Antigravity — "see antigravity.google");
   - each discovered account: checkbox (checked by default when `signedIn` or
     `alreadyAdded`; disabled when `alreadyAdded`), name input (prefilled with
     `suggestedLabel`), email or "not signed in" badge;
   - for providers with `supportsMultipleAccounts`: "+ Add another account" → a new row
     with a name input; it is created by `addAccount(kind, label)` after the import.
   Continue → `importAccounts(checked rows that are not alreadyAdded)`, then `addAccount`
   for each new row, then for every account that needs a sign-in show the **sign-in
   card** (below). Continue is allowed while sign-ins are pending.
3. **Preferences.** Notifications on/off (+ the three kinds), thresholds, launch at
   login, language, what the menu bar shows (`trayMode`, `headline`). Saved with
   `updateSettings` on every change.
4. **Done.** "Click the icon in the menu bar (macOS) / tray (Windows, Linux) to see your
   limits." Finish → `completeOnboarding()` (the core closes the window).

### Accounts tab

- List in order: glyph, label (editable inline), identity, status; toggles "Watch"
  (`enabled`) and "In menu bar" (`inTray`); ↑ / ↓ buttons → `reorderAccounts`; "Sign in"
  (or "Sign in again" when signed in); "Remove" asks for a second click ("Click again to
  stop watching — the CLI keeps its sign-in").
- "+ Add account": provider select (Codex, Claude; Antigravity only when no Antigravity
  account exists) + name input → `addAccount` → sign-in card.
- "Find accounts on this computer" → `discover()` → the same rows as onboarding step 2
  for the ones not yet added → `importAccounts`.
- `onNavigate("accounts")` while open (the panel's `+`): scroll to and focus the add form.

### Sign-in card

Driven by `onLogin` events for that account id: `started` → "Waiting for sign-in in your
browser…" + Cancel (`cancelSignIn`); `url` → also "Browser did not open?" with Open
(`openUrl`) and Copy buttons; `succeeded` → green "Signed in" (fades after 3 s);
`failed` → message + "Try again" (`signIn`); `cancelled` → "Cancelled" + "Try again".

### General tab

Language (System / English / Русский); thresholds: two number inputs 1–99, critical must
be below warning (inline error, nothing saved while invalid); notifications: master
switch + Warning / Critical / Limit restored; menu bar: "Each account" / "One combined"
(`trayMode`) and "Number shown: lowest left of any window" / "5-hour window"
(`headline`); launch at login. Every change → `updateSettings(fullSettingsObject)`.

### About tab

App name, version, link to the repository (`openUrl`), "Check for updates" →
`checkForUpdate()` → "Up to date" or "Version X available" + Install (`installUpdate`).

## Look

- System font stack (`-apple-system, BlinkMacSystemFont, "Segoe UI", system-ui, sans-serif`),
  12 px base in the panel, 13 px in settings, `font-variant-numeric: tabular-nums` for
  numbers.
- Light and dark from `prefers-color-scheme`, all colours as CSS custom properties in one
  place (`ui/styles/tokens.css`): background, raised, border, foreground, muted, dim,
  accent, warning (#E5A50A-ish), critical (#E5484D-ish), claude `#D97757`,
  antigravity `#4C8DF6`.
- Restraint: no gradients, glows, shadows heavier than a 1-px border plus one soft popover
  shadow, no animation except the refresh spinner and the 150 ms fade of the sign-in
  "Signed in". Respect `prefers-reduced-motion`.
- Provider glyphs: original simple SVGs in `ui/icons/` (not the vendors' logos): Codex — a
  rounded square with a `>_` prompt; Claude — an eight-ray asterisk in `#D97757`;
  Antigravity — an upward chevron/arc in `#4C8DF6`. `currentColor` where possible.

## Text

All user-visible strings in `ui/i18n/en.ts` and `ui/i18n/ru.ts` with the same keys
(a unit test checks that). `t(key, params?)` reads the language from settings
(`system` → `navigator.language` starts with "ru" → Russian, else English). Russian
copy is natural Russian, not a word-by-word translation ("Осталось", «через 2 ч 14 мин»,
«Ожидание обновления»).
