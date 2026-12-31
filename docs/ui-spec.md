# UI specification

The UI is SolidJS 1.9 + TypeScript in `ui/`. One `index.html` renders one of two windows:

| Window | Label | Size | What it is |
|---|---|---|---|
| Panel | `panel` | 320 px wide, height fits content (up to the screen's work area, then the list scrolls) | Popover under the menu bar icon (macOS) / above the tray (Windows, Linux). Borderless, transparent window: the UI draws its own rounded card. Hidden when it loses focus. |
| Settings | `settings` | 640 × 600 | Normal window: onboarding on first run, then Accounts / General / About. |

Talk to the core only through `Backend` (`ui/api/backend.ts`) and the types in
`ui/api/types.ts`: that is the contract with Rust, do not change it. `connect()` picks the
real core inside Tauri and `ui/api/mock.ts` in a plain browser.

## Themes

`Settings.theme` picks the look of the panel and the settings window: `glass` (default),
`classic` or `encoder`. Each theme is a whole stylesheet (`ui/themes/<name>/index.css`,
swapped in at runtime by `applyTheme`) and its own panel layout
(`ui/panel/layouts/{Glass,Classic,Encoder}.tsx`). The panel shell (`ui/panel/Panel.tsx`)
owns what all three share: opening, Esc, focus, the 30 s clock and fitting the window to the
content. Statuses (loading, signed out, CLI missing, no data, error) mean the same in every
theme. On macOS the core puts the native glass under the panel only in Glass
(`windows::apply_look`). The menu bar and tray marks don't change with the theme.

### Glass panel

```
┌──────────────────────────────────────┐
│ ▣  Work Codex          5 h ▬▬▬▬─  62% │  name; the headline window's reset;
│    resets in 2 h 14 m  7 d ▬▬▬▬▬  91% │  5 h over 7 d bars with the share left
│ ▣  Claude              5 h ▬▬▬▬▬  86% │  the bold period is the window the
│    resets in 3 d 1 h   7 d ▬▬▬──  68% │  second line counts down
│                                      │
│ Updated 2 min ago              ↻  ⚙  │
└──────────────────────────────────────┘
```

- **Second line:** loading / not signed in / CLI not found / no data, or "resets
  <countdown>" for the headline window; "Couldn't refresh" when the last read failed (the
  old numbers stay on the bars, dimmed; the reason is in the tooltip); "waiting" once the
  headline window has reset; nothing when it has no reset time.
- **Bars:** the headline window's pool (else the first pool), sorted by length, at most two.
  Shown only when the account has numbers. Colour by `tone()`: provider hue, then
  warning / critical, grey when stale, failed or `!current` ("—"). A named pool (an
  Antigravity model group, a scoped Claude limit) adds its short name after the account
  name ("Antigravity · Gemini"); the full name is in the tooltip.
- **Hover / focus:** pointing at a bar, or focusing it with Tab, makes the second line count
  down that window's reset and sets its period in bold; leaving goes back to the headline.
  Each bar is a `meter` named "<account> · <pool>, <period>", its value text "N% left,
  resets in …". The row's tooltip sits on the name, not on the bars.
- **Signed out:** a "Sign in" button at the row's end; the sign-in card opens under the row.
- **Footer:** "Updated <time>", refresh, settings. Empty state: one sentence and "Set up".

### Classic panel

The first version's panel without e-mail and plan: header "Limits" + add / refresh /
settings, rows with glyph, name, status or the 5 h / 7 d meters with countdowns, footer with
"Updated" and Quit.

## Panel (Encoder deck)

A small instrument: dense, numbers first. The look (finishes, colours, type, motion) is in
`DESIGN.md`; this section is the structure and the behaviour.

```
┌──────────────────────────────────────┐
│ AGENT LIMITS                 +  ↻  ⚙ │  legend bar 30 px, graphite
│ ■ Personal: 5 h resets in 44 min     │  next event: the soonest reset of a low window
│                                      │
│   ◔        ◔        ◔        ◔       │  encoders: one per enabled account, four a row;
│   62      [24]      68       76      │  the tightest window's share left; the lowest
│  Work   Personal  Claude  Antigravity│  number sits on the reversed plate
│──────────────────────────────────────│
│ ▣ Work            dev@x.com · Pro  ▪ │  account row: glyph key, label, identity, state cell
│ 5 h            62%   7 d         91% │  two meters side by side
│ ▬▬▬▬▬▬▬▬▬───────   ▬▬▬▬▬▬▬▬▬▬▬▬▬▬─ │  4 px track in the provider's hue
│ ╵   ╵   ╵   ╵   ╵   ╵   ╵   ╵   ╵   ╵ │  printed scale: 0, 25, 50, 75, 100%
│ in 2 h 14 m          in 4 d 3 h      │  countdown
│ …                                    │
│ ▣ Antigravity                        │
│ Gemini Models                        │  group name line, then 5 h / 7 d meters per group
│──────────────────────────────────────│
│ Updated 2 min ago               Quit │  footer
└──────────────────────────────────────┘
```

- **Next event:** the soonest reset among windows at a warning or critical level, else the
  soonest reset of all; stale and failed accounts are skipped. The lamp takes the level.
- **Encoders:** arc and pointer at the headline window's share left; no reading → "—", no
  pointer. The plate marks the single lowest number (none on a tie or with one account).
  Long names wrap to two lines.
- **State cell** (fixed 14 px at the row's end): all fine → unlit LED; warning / critical →
  lit cell with "!"; stale → amber ring; error → red outline with "!" (detail in the
  tooltip); refreshing → spinner; signed out, CLI missing or no data → none (the row says).
- **Header:** title "Agent Limits"; icon buttons 22 × 22: `+` → `openSettings("accounts")` (the
  settings window opens on the add form), `↻` → `refresh()` (spins while any account is
  refreshing), `⚙` → `openSettings()`. Tooltips on all three.
- **Accounts:** only `enabled` ones, in the given order. Label click → inline rename (input
  in place, Enter saves via `renameAccount`, Esc cancels, empty = default name).
- **Meters:** for the account's main pool (`group === null`) show the 5 h and the 7 d window
  side by side (any other lengths: label from minutes: `< 1440` → "N h", else "N d").
  Grouped windows (`group !== null`) get a group-name line each, then their meters.
  Percent = `Math.round(remainingPercent)` + "%". Bar width = remaining percent.
- **Colour:** bars keep the provider's hue; the level shows in the percent's colour
  (`warning` → amber ink, `critical` → red ink) and in the state cell. `stale` or
  `!current` → neutral grey; `!current` shows "—" and countdown "waiting for update".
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
  needed beyond `background: transparent` on `html, body`). On macOS the window draws the
  native shadow around the card.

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

Language (System / English / Русский); theme (Glass / Classic / Encoder deck); thresholds: two number inputs 1–99, critical must
be below warning (inline error, nothing saved while invalid); notifications: master
switch + Warning / Critical / Limit restored; menu bar: "Accounts (providers past 3)" / "One combined"
(`trayMode`) and "Number shown: lowest left of any window" / "5-hour window"
(`headline`); launch at login. Every change → `updateSettings(fullSettingsObject)`.

### About tab

App name, version, link to the repository (`openUrl`), "Check for updates" →
`checkForUpdate()` → "Up to date" or "Version X available" + Install (`installUpdate`).

## Look

Finishes, colours, type, components and motion are in [`DESIGN.md`](../DESIGN.md); the
tokens live in `ui/themes/<name>/tokens.css`. Provider glyphs are original simple SVGs in
`ui/icons/` (not the vendors' logos): Codex — a `>_` prompt, Claude — an eight-ray
asterisk, Antigravity — an upward chevron, each on a key cap in the provider's hue.
Respect `prefers-reduced-motion`.

## Text

All user-visible strings in `ui/i18n/en.ts` and `ui/i18n/ru.ts` with the same keys
(a unit test checks that). `t(key, params?)` reads the language from settings
(`system` → `navigator.language` starts with "ru" → Russian, else English). Russian
copy is natural Russian, not a word-by-word translation ("Осталось", «через 2 ч 14 мин»,
«Ожидание обновления»).
