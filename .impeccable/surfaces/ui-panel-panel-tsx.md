---
version: 1
slug: "ui-panel-panel-tsx"
primary_target: "ui/panel/Panel.tsx"
related_targets: ["ui/settings/SettingsWindow.tsx","src-tauri/src/tray_render.rs"]
---

# Surface: menu bar item, popover panel, settings window

Mode: Operate. Scope: the tray/menu bar image (src-tauri/src/tray_render.rs, tray.rs), the panel
(ui/panel), the settings window with onboarding (ui/settings), shared components and styles.

Job: a regular glance (several times an hour) at how much of each 5 h and weekly limit is left on
every account; the menu bar answers "am I fine?", the panel answers "where, how much, when back".
Must keep: 5 h / 7 d side by side with percentage and bar per account, e-mail and plan, countdown
under each window, every account visible without scrolling (3 to 6 typical). Menu bar smart mode:
up to three accounts each shown, more than three one item per provider with its lowest percentage.
Craft bar: polished macOS utilities (CleanMyMac) for finish, not look. Owner prefers restraint over
glow and neon.

## Direction contract

THESIS: The panel is a small instrument. Every provider owns an encoder colour; the summary is a
row of encoders whose arc and pointer show each account's tightest window; every window reads off a
printed scale. Refuses the category default: a dark card of grey bars with one accent colour.

OWN-WORLD: Anodised aluminium in two finishes following the system: silver (#e4e4e0 ground) and
graphite (#1f2023). A graphite legend bar carries the title. Encoder hues own the data: Codex blue
#2f6bff, Claude orange #ff6a1a, Antigravity green #18b46b. White caps with an ink pointer. Printed
tick scales sit under 4 px tracks. Key-cap glyph squares in the provider hue. State marks sit in a
fixed 14 px cell: an unlit 6 px LED when fine (a hollow cell beside a name read as an unticked
checkbox in the first capture), an amber-ringed LED when stale, the whole cell lit amber #e0a100 or
red #c41d2a when low. A nine-step neutral scale sits under
all data colour. Two type sizes only (12 and 22), system sans with tabular numerals, legends in
tracked capitals.

STORY: A glance at the menu bar rings says whether anything is tight. Opening the panel, the
encoder row shows which account and how tight, and the event line says what happens next. The rows
give each window's share, bar and countdown. Settings feel like the setup pages of the same device.

FIRST VIEWPORT: The panel, 320 px wide, top to bottom:
- a graphite legend bar, 30 px: AGENT LIMITS and the add / refresh / settings keys;
- the next-event line ("Claude: сброс 5 ч через 30 мин");
- the encoder row: one 46 px encoder per enabled account, four per row, each with its number at 22
  and its label at 12; the lowest number sits on one reversed ink plate;
- the account rows: key-cap glyph, name, e-mail · plan and the state cell, then the 5 ч / 7 д
  columns, each with label and %, the track, the printed scale and the countdown;
- the footer: updated time and Quit.
The menu bar shows a ring per item in the encoder hue, arc = share left, then the initial and %.

FORM: Pocket-synthesizer industrial design (encoders, printed scales), position 5 of the ordered
list, seed:5c89d2a9c1c86b7d. Raises named for their donors:
- ticket wallet: states mark in place, rows never vanish;
- airport wayfinding: one next-event line in minutes;
- monochrome canon: a nine-step neutral scale under the data colour;
- botanical folio: one absolute scale and baseline for every meter;
- slide rack: two sizes, rank by weight, case and one reversed plate.
Signature interaction: when numbers change, each encoder's arc and pointer sweep to the new value
and the bars follow (exponential ease-out, 600 ms). No entrance animation on open. Under reduced
motion the values snap.

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
