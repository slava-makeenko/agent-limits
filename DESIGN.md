---
name: Agent Limits
description: A menu bar panel that shows how much of every AI coding-agent limit is left, in three themes; Glass is the default, Classic and the Encoder deck are the alternatives.
colors:
  codex-blue: "#2f6bff"
  claude-orange: "#ff6a1a"
  antigravity-green: "#18b46b"
  warning-amber: "#e0a100"
  warning-ink: "#8a5d00"
  critical-red: "#c41d2a"
  critical-ink: "#b3141f"
  success-ink: "#0f7a45"
  silver-ground: "#e4e4e0"
  silver-ground-sunk: "#d8d8d3"
  silver-field: "#fbfbf8"
  silver-key: "#f0f0ec"
  silver-rule: "#d0d0ca"
  silver-border: "#c6c6c0"
  silver-track: "#cbcbc4"
  silver-tick: "#9c9c95"
  silver-ink: "#141517"
  silver-ink-2: "#3b3d42"
  silver-ink-3: "#5f6166"
  silver-legend: "#1c1d20"
  silver-cap: "#fbfbf8"
  silver-plate: "#141517"
  silver-on-plate: "#f2f2ee"
  on-legend: "#f2f2ee"
  on-legend-2: "#a9aaa6"
  legend-hover: "#ffffff1a"
  codex-blue-graphite: "#4d82ff"
  claude-orange-graphite: "#ff7a33"
  antigravity-green-graphite: "#22c47a"
  warning-amber-graphite: "#f0b429"
  warning-ink-graphite: "#f5c04a"
  critical-red-graphite: "#e5484d"
  critical-ink-graphite: "#ff6b6f"
  success-ink-graphite: "#4fd18b"
  graphite-ground: "#1f2023"
  graphite-ground-sunk: "#26272b"
  graphite-field: "#151618"
  graphite-key: "#2a2b2f"
  graphite-rule: "#2e3034"
  graphite-border: "#34363b"
  graphite-track: "#3a3c41"
  graphite-tick: "#66686e"
  graphite-ink: "#f2f2ee"
  graphite-ink-2: "#c9cbce"
  graphite-ink-3: "#9a9ca1"
  graphite-legend: "#0f1012"
  graphite-cap: "#e9e9e4"
  graphite-plate: "#f2f2ee"
  graphite-on-plate: "#141517"
typography:
  glass-body:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "13px"
    fontWeight: 400
    lineHeight: 1.35
  glass-caption:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "11px"
    fontWeight: 400
    lineHeight: "15px"
    fontFeature: "tnum"
  glass-micro:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "10px"
    fontWeight: 600
    lineHeight: 1.2
  number:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "22px"
    fontWeight: 650
    lineHeight: "26px"
    letterSpacing: "-0.02em"
    fontFeature: "tnum"
  headline:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "22px"
    fontWeight: 650
    lineHeight: 1.2
    letterSpacing: "-0.015em"
  legend:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 650
    letterSpacing: "0.08em"
  title:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 650
    lineHeight: 1.45
    fontFeature: "tnum"
  body:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.45
    fontFeature: "tnum"
  key:
    fontFamily: "-apple-system, BlinkMacSystemFont, SF Pro Text, Segoe UI Variable Text, Segoe UI, system-ui, sans-serif"
    fontSize: "12px"
    fontWeight: 600
    lineHeight: 1.45
  mono:
    fontFamily: "ui-monospace, SF Mono, Cascadia Mono, Consolas, monospace"
    fontSize: "12px"
    fontWeight: 400
    lineHeight: 1.4
rounded:
  glass-bar: "2px"
  glass-control: "6px"
  glass-glyph: "7px"
  glass-group: "10px"
  glass-panel: "16px"
  glass-capsule: "999px"
  track: "1px"
  led: "2px"
  cell: "3px"
  cap: "4px"
  icon-key: "5px"
  key: "6px"
  tray: "8px"
  panel: "12px"
spacing:
  hair: "2px"
  xs: "4px"
  sm: "6px"
  md: "8px"
  gutter-panel: "12px"
  column-gap: "14px"
  gutter-settings: "24px"
  gutter-wizard: "30px"
components:
  key:
    backgroundColor: "{colors.silver-key}"
    textColor: "{colors.silver-ink}"
    typography: "{typography.key}"
    rounded: "{rounded.key}"
    padding: "4px 10px"
  key-hover:
    backgroundColor: "{colors.silver-field}"
  key-primary:
    backgroundColor: "{colors.silver-plate}"
    textColor: "{colors.silver-on-plate}"
    typography: "{typography.key}"
    rounded: "{rounded.key}"
    padding: "4px 10px"
  key-plain:
    textColor: "{colors.silver-ink-3}"
    padding: "0"
  icon-key:
    textColor: "{colors.silver-ink-3}"
    rounded: "{rounded.icon-key}"
    size: "22px"
  icon-key-hover:
    backgroundColor: "{colors.silver-ground-sunk}"
    textColor: "{colors.silver-ink}"
  field:
    backgroundColor: "{colors.silver-field}"
    textColor: "{colors.silver-ink}"
    typography: "{typography.body}"
    rounded: "{rounded.key}"
    padding: "4px 8px"
  legend-bar:
    backgroundColor: "{colors.silver-legend}"
    textColor: "{colors.on-legend}"
    typography: "{typography.legend}"
    height: "30px"
    padding: "0 8px 0 12px"
  legend-tab:
    textColor: "{colors.on-legend-2}"
    typography: "{typography.legend}"
    rounded: "{rounded.cap}"
    height: "22px"
    padding: "0 10px"
  legend-tab-current:
    backgroundColor: "{colors.on-legend}"
    textColor: "{colors.silver-legend}"
  glyph-cap:
    backgroundColor: "{colors.codex-blue}"
    textColor: "{colors.silver-field}"
    rounded: "{rounded.cap}"
    size: "16px"
  encoder-plate:
    backgroundColor: "{colors.silver-plate}"
    textColor: "{colors.silver-on-plate}"
    typography: "{typography.number}"
    rounded: "{rounded.cap}"
    padding: "0 5px"
  meter-track:
    backgroundColor: "{colors.silver-track}"
    rounded: "{rounded.track}"
    height: "4px"
  state-cell-warning:
    backgroundColor: "{colors.warning-amber}"
    textColor: "{colors.silver-ink}"
    rounded: "{rounded.cell}"
    size: "14px"
  state-cell-critical:
    backgroundColor: "{colors.critical-red}"
    textColor: "{colors.silver-field}"
    rounded: "{rounded.cell}"
    size: "14px"
  switch:
    backgroundColor: "{colors.silver-track}"
    rounded: "{rounded.cap}"
    width: "28px"
    height: "16px"
  switch-on:
    backgroundColor: "{colors.silver-plate}"
  panel:
    backgroundColor: "{colors.silver-ground}"
    rounded: "{rounded.panel}"
    width: "320px"
  tray-area:
    backgroundColor: "{colors.silver-ground-sunk}"
    rounded: "{rounded.tray}"
    padding: "10px"
---

# Design System: Agent Limits

## Overview

**Creative North Star: "The Encoder Deck"**

Agent Limits is a small anodised instrument, a pocket synthesizer's control deck reduced to a 320 px panel. Every provider owns an encoder colour, every account is an encoder whose arc and pointer show its tightest window, and every window reads off one printed scale. The device comes in two finishes that follow the system theme: silver by day and graphite by night. A graphite legend bar heads every window and carries the title in silkscreened capitals.

The surface is dense and quiet. Grey carries everything: a nine-step neutral scale sits under all data colour, and the only saturated ink belongs to data (the three provider hues) or to trouble (amber for low, red for critical). Hierarchy comes from two type sizes, weight, capitals and one reversed plate, never from extra sizes or tinted panels. Motion is the device turning its knobs: when numbers change, arcs, pointers and bars sweep to the new value; nothing animates on open. The look refuses the category default of a dark card with grey bars and one accent colour, and it refuses glow and neon.

Behaviour, structure and states live in [docs/ui-spec.md](docs/ui-spec.md). This file owns the look and supersedes that spec's "Look" section.

## Themes

The panel and the settings window come in three looks, chosen in General → Theme (`Settings.theme`). Each look is one whole stylesheet in `ui/themes/<name>/` (tokens, base, panel, settings) plus its own panel layout in `ui/panel/layouts/`; the app swaps the stylesheet at runtime and never mixes two. The menu bar and tray marks are the same in every theme (see [Menu bar and tray marks](#menu-bar-and-tray-marks)).

| Theme | Slug | Who it is for | Panel |
|---|---|---|---|
| **Glass** (default) | `glass` | Minimal, native: only what is needed | One row per account on the system glass |
| **Classic** | `classic` | The first look, slimmed down | Header, rows with 5 h / 7 d meters and countdowns |
| **Encoder deck** | `encoder` | The full instrument | Everything described from [Colors](#colors) on |

Everything in this file after this section describes the **Encoder deck**. Glass and Classic are described here.

### Glass

**North Star: "Nothing but the numbers, on the system's own glass."** Apple's Liquid Glass and label colours, with no ornament of its own.

- **Material.** On macOS the panel window gets the native material from Rust (`windows::apply_look`): `Effect::LiquidGlassRegular` (NSGlassEffectView, macOS 26) with `Effect::Popover` (NSVisualEffectView) as the fallback, radius 16 to match the CSS card. The page adds only a breath of tint (`--panel-tint`: white 10 % by day, black 8 % by night). The native window shadow is off in Glass: on the glass view it drew a grey square behind the rounded corners. Windows, Linux and a browser have no material, so the card is solid (`--panel-solid`) with a 0.5 px separator ring.
- **Colour.** The platform's label inks (`--label` 86 %, `--label-2` 64 %, `--label-3` 58 % black by day; 92 / 72 / 64 % white by night, lifted for 4.5:1 on frosted glass), system blue for primary actions and switches, system orange and red for low and critical. Provider hues: Codex is monochrome (ink black by day, near-white by night), Claude `#d97757` / `#e0876a`, Antigravity `#3478f6` / `#4c8df6`. Small text in a provider hue uses its deepened ink: `--claude-ink` `#b04f2c` / `#f0a184`, `--antigravity-ink` `#1a5fd6` / `#7aabff`; Codex takes the label ink.
- **Type.** The system font at 13 px (body, 600 for names), 11 px with tabular numerals for second lines, bars and the footer, 10 px for micro labels. No capitals, no letter-spacing.
- **Panel row.** A 28 px squircle glyph (radius 7) in the provider hue, then the account name over one second line: the countdown of the headline window ("resets in 2 h 14 m"), or why there are no numbers (loading, not signed in, CLI not found, no data, error, waiting). On the right, two stacked bars, 5 h over 7 d, from the headline window's pool: period label, a 4 px track (radius 2) filled in the provider hue, and the share left in the provider's ink. The period of the window the countdown belongs to is set in label ink and weight 600, so the reset line points at its bar. Hovering a bar (or focusing it) moves that mark to it, gives it a faint `--fill` rounded highlight, and turns the second line into its own countdown, so either reset is one pointer move away. A named pool adds its short name in 11 px `--label-2` after the account name. Low and critical windows turn bar and number orange and red; stale accounts, failed accounts and windows that reset since they were read go grey ("—" for the number). The fill sweeps in 600 ms (exponential ease-out) when a value changes.
- **Footer.** "Updated …" in `--label-3` and two icon buttons, refresh and settings. No Quit: it lives in the menu bar menu.
- **Settings.** The window on `--window` grey: a segmented control for the tabs (selected segment on the control colour with a soft shadow), grouped boxes on `--group` (radius 10, 0.5 px separator ring, hairlines between rows), push buttons with radius 6 and a 0.5 px border, capsule switches (32 × 18) in system blue, a 3 px focus ring in system blue at 50 %. Onboarding shows the three provider squircles (52 px, radius 12) and 6 px step dots.

### Classic

**North Star: "The first look, minus the extras."** The original dark-card panel the app shipped with, kept for people who liked it.

- **Panel.** A header ("Limits" with add, refresh and settings icon buttons), then one block per account: glyph, name, the 5 h and 7 d meters side by side with their share left, the provider hue on the bar and the level in the number's colour, and a countdown under each. E-mail and plan are left out of the panel; they stay in the row tooltip and in settings. The footer holds "Updated …" and Quit.
- **Look.** The first version's own tokens (`ui/themes/classic/tokens.css`): a dark card with grey bars and one accent, a 12 px radius, a 1 px border, the native macOS window shadow. Its sizes (9.5 to 15 px type, radius 7 to 20) predate this document and stay as they were.

**Key Characteristics:**
- Two finishes of one device, silver and graphite, switched by `prefers-color-scheme`.
- Provider hues on data only: encoder arcs, meter fills, glyph caps, menu bar rings.
- Two type sizes (12 and 22) with tabular numerals throughout.
- One absolute 0 to 100 scale with quartile ticks under every meter.
- States mark in place, in a fixed 14 px cell; rows never vanish.
- A single sweep motion (600 ms, exponential ease-out) when values change.

## Colors

A grey anodised body with three encoder hues for data and two signal colours for levels. Each token has a silver value and a graphite value; the graphite finish inverts the neutral scale and lifts every hue slightly so it holds on the dark ground.

### Primary
- **Codex Blue** (`codex-blue`, graphite `codex-blue-graphite`): the Codex encoder arc, meter fills, glyph cap and menu bar ring.
- **Claude Orange** (`claude-orange`, graphite `claude-orange-graphite`): the same roles for Claude accounts.
- **Antigravity Green** (`antigravity-green`, graphite `antigravity-green-graphite`): the same roles for Antigravity.

### Secondary
- **Signal Amber** (`warning-amber`): a lit warning cell, the warning lamp in the next-event line, and the stale LED's ring. **Amber Ink** (`warning-ink`) is the readable text form for a low percentage in a meter, an encoder number or the menu bar.
- **Signal Red** (`critical-red`): a lit critical cell, the critical lamp, the error cell's outline, the invalid-field border and the toast border. **Red Ink** (`critical-ink`) is its text form, also used for Remove.
- **Confirm Green Ink** (`success-ink`): the brief "Signed in" confirmation only.

### Neutral
- **Silver Ground / Graphite Ground** (`silver-ground`, `graphite-ground`): the device face of the panel and settings window.
- **Sunk Ground** (`silver-ground-sunk`, `graphite-ground-sunk`): recessed areas: the panel footer, the add-account tray, the sign-in card, inline code.
- **Field** (`silver-field`, `graphite-field`): text inputs and selects.
- **Key** (`silver-key`, `graphite-key`): the face of an ordinary key (button).
- **Rule** (`silver-rule`, `graphite-rule`): 1 px dividers between rows and sections.
- **Border** (`silver-border`, `graphite-border`): key and field strokes, the panel outline, scrollbar thumbs.
- **Track** (`silver-track`, `graphite-track`): empty meter tracks, the encoder track, the off switch.
- **Tick** (`silver-tick`, `graphite-tick`): printed scale ticks, dial ticks, the unlit LED, a dimmed arc or bar.
- **Ink, Ink 2, Ink 3** (`silver-ink` to `silver-ink-3`, graphite equivalents): primary text, secondary text (next-event line, intro copy), and muted text (labels, countdowns, e-mail and plan).
- **Legend** (`silver-legend`, `graphite-legend`) with **On Legend** (`on-legend`) and **On Legend 2** (`on-legend-2`): the graphite legend bar and its title, tabs and icon keys. The legend stays graphite in both finishes.
- **Cap** (`silver-cap`, `graphite-cap`): the white encoder cap and the switch knob. The pointer is always near-black ink (`silver-ink`), in both finishes.
- **Plate / On Plate** (`silver-plate`, `silver-on-plate`; graphite inverts them): the reversed plate.

The full nine-step scale for each finish is in `.impeccable/design.json` as the neutral tonal ramp and in `ui/themes/encoder/tokens.css` as `--n1` to `--n9`.

### Named Rules
**The Hues Own The Data Rule.** A provider hue appears only on something that reports that provider: an arc, a meter fill, a glyph cap, a menu bar ring. Chrome, keys, rules and text stay neutral.

**The Quiet Until It Matters Rule.** Amber and red are spent only on low and critical windows, errors and destructive actions. A healthy panel is grey plus three hues and nothing else.

**The Reversed Plate Rule.** Reversal (plate on on-plate) means "this one": the lowest encoder number when the numbers differ, the one key per view that moves things on, and a switch that is on. It never decorates.

## Typography

**Display Font:** none; the system UI face (SF Pro on macOS, Segoe UI Variable on Windows, system-ui elsewhere) does all the work.
**Body Font:** the same system stack, with `font-variant-numeric: tabular-nums` set on the root.
**Label/Mono Font:** `ui-monospace` stack, only for install commands.

**Character:** the device's own silkscreen: plain, technical and evenly weighted, with numbers that never jitter as they change. The system face is a product constraint (system fonts in the system webview); it is not a display choice.

### Hierarchy
- **Number** (650, 22 px, 26 px line, -0.02em): the encoder readouts. The lowest sits on the reversed plate.
- **Headline** (650, 22 px, 1.2, -0.015em): the one heading of a settings or onboarding page.
- **Legend** (650, 12 px, 0.08em, uppercase): the legend bar title, settings tabs, the wizard bar and section headings. Silkscreen on the case, never a kicker above a heading.
- **Title** (650, 12 px, 1.45): account names and meter percentages.
- **Body** (400, 12 px, 1.45): everything read: e-mail and plan, period labels, countdowns, next-event line, settings copy (intro copy at 1.6 line height, 480 px max).
- **Key** (600, 12 px): key labels; plain keys drop to 500.

### Named Rules
**The Two Sizes Rule.** The app has exactly two type sizes, 12 and 22. Rank inside them by weight (400, 500, 600, 650), by capitals and by the reversed plate. Adding a size is a system change.

**The Tabular Rule.** Every number is set in tabular figures so sweeps and countdowns never shift the layout.

## Layout

The panel is a 320 px column, sized to its content up to the screen's work area, then the account rows scroll. From the top: a 30 px legend bar (padding 0 8 0 12), the next-event line (6 px by 12 px, with a 7 px lamp), the encoder row, the account rows, and a footer on the sunk ground (5 px by 12 px). Horizontal gutter is 12 px throughout the panel.

The encoder row is a four-column grid (10 px top, 4 px sides, 9 px bottom, 8 px row gap); each encoder is a 48 px dial, its number and a caption of up to two lines. More than four accounts wrap to a second row. Account rows pad 7 px top, 8 px bottom; the heading line holds the glyph cap, name, e-mail and plan pushed right, and the state cell at the very end. Meters sit in two equal columns (6 px row gap, 14 px column gap): 5 h and 7 d side by side, with model groups stacked below their label.

The settings window uses the same device face: a 34 px legend bar with tabs, a 24 px content gutter and rows of 11 px separated by rules. The onboarding wizard uses a 30 px gutter, a 34 px wizard bar with LED step marks, a headline, intro copy and an action bar under a rule with the primary key at the far right. Spacing steps are 2, 4, 6, 8, 12 and 14 px inside the panel; 16 to 36 px only between settings blocks.

## Elevation & Depth

The device face is flat: depth comes from tonal layers of the neutral scale (ground, sunk ground, field, key) and 1 px rules, not from stacked cards. Shadows are physical and small: a key sits proud by a 1 px bottom line, an encoder cap casts a 1 px drop, a switch track is inset. The panel window floats with the native macOS window shadow around its 12 px rounded outline; on Windows and Linux it has none. The one soft CSS shadow belongs to the error toast.

### Shadow Vocabulary
- **Window** (`box-shadow: 0 14px 34px #14161a38, 0 2px 6px #14161a1f`; graphite `0 14px 34px #0000008c, 0 2px 6px #00000059`): the floating error toast.
- **Key lip** (`box-shadow: 0 1px 0 #14161a24`; graphite `0 1px 0 #00000080`): every key at rest; it disappears when pressed.
- **Cap drop** (`filter: drop-shadow(0 1px 1px #00000047)`): the encoder cap.
- **Switch well** (`box-shadow: inset 0 1px 1px #0000002e`) with knob `0 1px 1px #00000040`.
- **Glyph lip** (`box-shadow: inset 0 -1px 0 #00000026`): the bottom edge of a glyph cap.

### Named Rules
**The Physical Shadow Rule.** A shadow is only ever what a real part would cast: a key lip, a cap, a well, a window. Never a glow, never a coloured shadow.

## Shapes

Small, machined radii that shrink with the part: 12 px for the panel outline, 8 px for the add-account tray, 6 px for keys, fields, the sign-in card and the toast, 5 px for icon keys, 4 px for glyph caps, the encoder plate, settings tabs and switches, 3 px for the state cell and switch knob, 2 px for LEDs and lamps, 1 px for meter tracks. Nothing is a pill and nothing is round except the dial: encoder caps and arcs, and the menu bar rings, are the only circles. Rules are 1 px; keys and fields carry a 1 px border; meter tracks are 4 px tall with a 3 px printed scale beneath.

## Components

### Keys (buttons)
Every button is a key on the device: firm, small and physical.
- **Shape:** gently squared (6 px), 1 px border, key lip shadow.
- **Ordinary key:** key face, ink text at 600, 4 px by 10 px padding. Hover lifts to the field tone; active drops 1 px and loses its lip.
- **Primary key:** the reversed plate, one per view (Continue, Finish, Add account, Set up). Hover mixes 14% of on-plate into the plate.
- **Plain key:** no face or border, muted ink at 500, ink on hover (Quit, Sign in again, Back-style text actions).
- **Link key:** ink at 600 with a tick-coloured underline (3 px offset) that darkens to ink on hover.
- **Icon key:** 22 px square, 5 px radius, muted ink; on hover ink on the sunk ground. On the legend bar it uses on-legend-2, on-legend on hover with the legend-hover wash (white 10%), the same wash as the settings tabs.
- **Destructive:** Remove is a plain key in red ink, signal red on hover.
- **Focus:** 2 px ink outline at 2 px offset everywhere; on the legend bar the outline turns on-legend.

### Legend bar and tabs
The graphite strip at the top of every window: 30 px in the panel (title plus add, refresh and settings icon keys), 34 px in settings and onboarding. Settings tabs are legend-type keys, 22 px tall; the current tab is reversed to on-legend with legend-coloured text. The wizard bar carries the app title and one 8 px LED per step, lit on-legend up to the current step and 15% white beyond.

### Inputs / Fields
- **Style:** field tone, 1 px border, 6 px radius, 4 px by 8 px padding, caret in ink.
- **Focus:** 2 px ink outline flush with the edge.
- **Error / Disabled:** invalid fields take a signal-red border; disabled controls drop to 45% opacity.

### Slide switch
A 28 by 16 px slide on the case with a 4 px radius: off is the track tone with a cap-coloured 12 px knob; on is the reversed plate with the knob in on-plate, slid 12 px. Slides over 160 ms with the sweep curve.

### Glyph cap
A 16 px key cap (4 px radius) in the provider hue with a white 11 px stroke mark: a `>_` prompt for Codex, an asterisk for Claude, a chevron for Antigravity. These are the app's own marks, never the providers' logos.

### Encoder (signature component)
The account's tightest window as a knob. A 48 px SVG dial: eleven printed ticks over a 270° sweep (from bottom left at 0% over the top to bottom right at 100%), a 3.5 px track, the arc in the provider hue from 0 to the share left, a white cap (r 13.5) with a 2 px ink pointer turned to the value. Below it the number (22, 650) and the account caption (12, muted, up to two lines; a single long word ends in an ellipsis). Warning and critical turn the number to amber or red ink. A stale, errored or unreadable account dims the arc to tick grey and the number to muted ink; with no reading at all the arc and pointer are hidden so an empty dial never reads as 0%. The encoder with the lowest number sits on the reversed plate when the numbers differ. Onboarding shows the three providers as 88 px encoders turned to full. Arc and pointer sweep to new values with the sweep motion.

### Meter
One window of an account: period label in muted ink and the percentage at 650 on one line, a 4 px track with the fill in the provider hue at the share left, the printed scale (ticks at 0, 25, 50, 75 and 100%) beneath, and the countdown in muted ink. Warning and critical recolour only the percentage; a dimmed window uses tick grey for the fill and shows an em dash. The fill width sweeps with the encoder.

### State cell
One fixed 14 px cell (3 px radius) at the end of every account heading. Fine is an unlit 6 px LED in tick grey; stale is the same LED as an amber ring; warning lights the whole cell amber with a dark `!`; critical lights it red with a white `!`; error is a red-outlined cell with a red `!`; refreshing shows a spinner. Signed-out and not-installed accounts show no cell; their row carries the notice and its action instead.

### Containers
The panel is the device face (silver or graphite ground, 1 px border, 12 px radius, clipped), with rows divided by rules rather than boxed. Recessed areas (footer, add-account tray, sign-in card) use the sunk ground with a 1 px rule border. The error toast is a field-toned card with a signal-red border and the window shadow.

### Menu bar and tray marks
Drawn in Rust at 2x, not in CSS, from the same hues. On macOS each item is a 28 px ring (5 px stroke) whose arc runs clockwise from the top for the share left, in the provider hue on a translucent track (black 18% / white 28%), followed by the percentage (26 px at 500, 2x) in ink, or amber or red ink when low. When two accounts of one provider sit side by side, a 60%-opacity initial (22 px at 650) separates them. Dimmed items fall to 45% opacity with an ink arc. Before there are numbers the app's mark is a mini encoder: an empty ring with a pointer turned straight up. Windows and Linux get a 32 px round graphite badge (`graphite-ground`) with the ring inside (r 13, 3.5 px stroke) and the number centred (700, 15 px, or 11.5 px for three digits).

### Motion
The sweep (`600ms cubic-bezier(0.16, 1, 0.3, 1)`) is the one signature motion: arcs, pointers and meter fills move to new values. Keys answer in 80 to 120 ms, switches and step LEDs in 160 ms. Nothing animates when the panel opens. Under `prefers-reduced-motion` every transition is cut to zero and the spinner and "Signed in" fade stop.

## Do's and Don'ts

### Do:
- **Do** keep every saturated colour on data: provider hues on arcs, fills, glyph caps and rings; amber and red only on low, critical and error states.
- **Do** use only the two sizes, 12 px and 22 px, and rank with weight, capitals and the reversed plate.
- **Do** put every meter on the same 0 to 100 track with quartile ticks, so any two windows compare by eye.
- **Do** mark state in place in the 14 px cell: an unlit 6 px LED for fine, a lit cell for low.
- **Do** head every window with the graphite legend bar, title or tabs in tracked capitals.
- **Do** give each new token a silver and a graphite value and switch them with `prefers-color-scheme`.
- **Do** animate only value changes, with the 600 ms sweep, and snap under reduced motion.

### Don't:
- **Don't** use glow, neon, coloured shadows or effect-heavy styling; shadows stay physical and small.
- **Don't** show "fine" as a hollow cell: beside a name it reads as an unticked checkbox.
- **Don't** put a provider hue on chrome, keys, rules or text.
- **Don't** use the providers' logos; glyph caps carry the app's own marks.
- **Don't** add an entrance animation to the panel or a third type size.
- **Don't** hide a row when its account is in trouble; mark it in place.
- **Don't** put real e-mails in mocks or screenshots; use example addresses such as dev@example.com.
