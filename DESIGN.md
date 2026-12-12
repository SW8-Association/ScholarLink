---
name: ScholarLink
description: Apply once with CamDigiKey; committees decide on records fetched through CamDX, each shown with its provenance.
colors:
  ink: "#13213f"
  ink-2: "#4a5470"
  ink-3: "#5c6377"
  paper: "#f5f3ee"
  surface: "#fffdf9"
  surface-sunk: "#ece8df"
  line: "#ddd7cb"
  line-strong: "#c4bcad"
  line-input: "#8c8575"
  orange: "#e8833a"
  orange-hover: "#f0904a"
  orange-active: "#dd7631"
  orange-text: "#a84e0b"
  orange-wash: "#fcefe3"
  orange-line: "#eab48a"
  success-text: "#1d6b43"
  success-wash: "#e5f1e8"
  success-line: "#a9d1b5"
  danger-text: "#a1302a"
  danger-wash: "#f9e6e3"
  danger-line: "#e2aca6"
  info-text: "#34588a"
  info-wash: "#e8eef6"
  info-line: "#b4c6de"
  shell-text: "#f5f3ee"
  shell-text-2: "#b9c1d4"
  shell-line: "#2a3756"
  shell-hover: "#1d2c4f"
  selection: "#f6d3b5"
  select-wash: "#e6e9f0"
  row-hover: "#fbf8f2"
  surface-raised: "#ffffff"
  toast-success: "#8fd3a8"
  toast-danger: "#f2a59e"
typography:
  screen-title-desktop:
    fontFamily: "Kantumruy Pro, Noto Sans Khmer, Khmer OS System, system-ui, sans-serif"
    fontSize: "2rem"
    fontWeight: 600
    lineHeight: 1.25
  screen-title-mobile:
    fontFamily: "Kantumruy Pro, Noto Sans Khmer, Khmer OS System, system-ui, sans-serif"
    fontSize: "1.625rem"
    fontWeight: 600
    lineHeight: 1.25
  section-title:
    fontFamily: "Kantumruy Pro, Noto Sans Khmer, Khmer OS System, system-ui, sans-serif"
    fontSize: "1.3125rem"
    fontWeight: 600
    lineHeight: 1.25
  record-value:
    fontFamily: "Kantumruy Pro, Noto Sans Khmer, Khmer OS System, system-ui, sans-serif"
    fontSize: "1.125rem"
    fontWeight: 600
    lineHeight: 1.5
  body:
    fontFamily: "Kantumruy Pro, Noto Sans Khmer, Khmer OS System, system-ui, sans-serif"
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.5
  body-km:
    fontFamily: "Kantumruy Pro, Noto Sans Khmer, Khmer OS System, system-ui, sans-serif"
    fontSize: "1rem"
    fontWeight: 400
    lineHeight: 1.7
    letterSpacing: "normal"
  label:
    fontFamily: "Kantumruy Pro, Noto Sans Khmer, Khmer OS System, system-ui, sans-serif"
    fontSize: "0.875rem"
    fontWeight: 600
    lineHeight: 1.5
  caption:
    fontFamily: "Kantumruy Pro, Noto Sans Khmer, Khmer OS System, system-ui, sans-serif"
    fontSize: "0.8125rem"
    fontWeight: 400
    lineHeight: 1.5
    fontFeature: "tnum"
rounded:
  xs: "4px"
  sm: "6px"
  md: "10px"
  lg: "14px"
  pill: "999px"
spacing:
  space-1: "0.25rem"
  space-2: "0.5rem"
  space-3: "0.75rem"
  space-4: "1rem"
  space-5: "1.25rem"
  space-6: "1.5rem"
  space-8: "2rem"
  space-10: "2.5rem"
  space-12: "3rem"
  space-16: "4rem"
components:
  button-primary:
    backgroundColor: "{colors.orange}"
    textColor: "{colors.ink}"
    typography: "{typography.body}"
    rounded: "{rounded.md}"
    padding: "8px 20px"
    height: "48px"
  button-primary-hover:
    backgroundColor: "{colors.orange-hover}"
  button-primary-active:
    backgroundColor: "{colors.orange-active}"
  button-primary-disabled:
    backgroundColor: "{colors.surface-sunk}"
    textColor: "{colors.ink-3}"
  button-secondary:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.md}"
    padding: "8px 20px"
    height: "48px"
  button-compact:
    rounded: "{rounded.sm}"
    padding: "4px 12px"
    height: "36px"
  input:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.sm}"
    padding: "8px 12px"
    height: "48px"
  badge:
    typography: "{typography.label}"
    rounded: "{rounded.pill}"
    padding: "2px 8px"
  flag:
    backgroundColor: "{colors.orange-wash}"
    textColor: "{colors.ink}"
    rounded: "{rounded.sm}"
    padding: "8px 12px"
  chip-filter:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.pill}"
    padding: "4px 12px"
    height: "36px"
  chip-filter-pressed:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.shell-text}"
  record-row:
    backgroundColor: "{colors.surface}"
    textColor: "{colors.ink}"
    rounded: "{rounded.md}"
    padding: "16px"
  record-row-unavailable:
    backgroundColor: "{colors.info-wash}"
  shell-bar:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.shell-text}"
    padding: "8px 16px"
    height: "56px"
  toast:
    backgroundColor: "{colors.ink}"
    textColor: "{colors.shell-text}"
    rounded: "{rounded.md}"
    padding: "12px 12px 12px 16px"
  table-header:
    backgroundColor: "{colors.surface-sunk}"
    textColor: "{colors.ink-2}"
    height: "40px"
  queue-item-selected:
    backgroundColor: "{colors.select-wash}"
  table-row-selected:
    backgroundColor: "{colors.select-wash}"
  record-row-compact:
    padding: "8px 12px"
---

# Design System: ScholarLink

Source of truth: `crates/app/assets/tokens.css` (tokens), `crates/app/assets/main.css` (component CSS, tokens only), `crates/app/src/components/` (Dioxus components), `crates/app/src/icons.rs` (Lucide). Every component in every state, in Khmer and English, renders at `/styleguide`; the styleguide header has Student and Committee jump links. Build screens from these components; don't restyle them locally.

## Overview

**Creative North Star: "The Records Desk"**

ScholarLink is a records desk, not a form. The interface shows government facts arriving with their provenance: which ministry answered, when, and under which X-Road message id. It skips the category's defaults (upload boxes, document thumbnails, grey admin chrome). The student and the committee look at the same facts in the same shapes, so trust carries from one surface to the other.

The material is ink navy type and shell on warm paper, with warm-white working surfaces divided by fine warm-grey rules. Colour does work only. Signal orange marks the one primary action and attention states. Green, red and slate show up only as state, and always next to an icon and a word. Craft lives in type, spacing, states and copy. Depth is nearly absent.

Both surfaces are Operate mode. The student surface is one column at 360 to 430 px, with 48 px targets and the action pinned in the thumb zone. The committee surface is a dense desktop split view at 1280 to 1600 px, with 36 px pointer controls.

**Key Characteristics:**
- Provenance on every verified value (ministry, fetch time, short X-Road id).
- One family, Kantumruy Pro, self-hosted and split by script; Khmer-first line heights.
- Flat: hairline borders and tonal layers, with shadows only on sticky bars and toasts.
- Orange is rationed: one primary action per screen, plus attention.
- Every status is icon + text + colour, never colour alone.

## Colors

A warm, near-monochrome ink-on-paper base with one rationed signal colour and three quiet state colours.

### Primary
- **Ink Navy** (#13213f): body text, the shell bar, the pressed state of chips and segmented controls, and the focus ring on light grounds. Contrast on paper is 14.4:1.
- **Signal Orange** (#e8833a): fill of the primary button. Text on it is always ink (5.9:1). Hover #f0904a, active #dd7631. On the shell bar it is the focus ring.
- **Orange Text** (#a84e0b): orange as text or icon on light grounds (5.0:1 on paper). Paired with **Orange Wash** (#fcefe3) and **Orange Line** (#eab48a) for flags, attention badges and attention records.

### Neutral
- **Warm Paper** (#f5f3ee): the page ground, and the student action bar.
- **Warm White** (#fffdf9): working surfaces such as record rows, inputs, panels, table cells and queue items.
- **Sunk** (#ece8df): the second layer, used for the committee list pane, table header, skeletons and disabled controls.
- **Ink 2** (#4a5470) secondary text, and **Ink 3** (#5c6377) captions and provenance (5.0:1 on paper, 4.6:1 on sunk).
- **Rules:** Line (#ddd7cb) for hairlines, Line Strong (#c4bcad) for table header rules and the timeline, Line Input (#8c8575) for form-control borders (3.3:1 on paper, meets non-text contrast).
- **Select Wash** (#e6e9f0): an ink tint for the selected table row and queue item, always with a 2 px ink outline or inset ring.
- **Row Hover** (#fbf8f2): hover on table rows and queue items. **Surface Raised** (#ffffff): hover on the secondary button.
- **Shell:** navy background with Shell Text (#f5f3ee), Shell Text 2 (#b9c1d4), Shell Line (#2a3756) and Shell Hover (#1d2c4f). On the navy toast, icons are tinted Toast Success (#8fd3a8), Toast Danger (#f2a59e), orange for attention and Shell Text 2 for info.

### State (always icon + text)
- **Verified Green**: text #1d6b43, wash #e5f1e8, line #a9d1b5. Used for verified records and the Approved status.
- **Not-approved Red**: text #a1302a, wash #f9e6e3, line #e2aca6. Used for Rejected, field errors and server errors.
- **Retrying Slate**: text #34588a, wash #e8eef6, line #b4c6de. Used for service unavailable, in progress, the offline banner and info flags.

### Named Rules
**The Navy-on-Orange Rule.** Never put white text on orange: white on #e8833a fails AA. Primary buttons carry ink text.

**The Rationed Signal Rule.** Orange is for the one primary action on a screen and for attention states (flags, needs-info, attention records). Selection is never orange: selected rows use the ink-tinted Select Wash (#e6e9f0) with a 2 px ink outline, so a selected row never reads as a flag. If removing the orange loses no meaning, it shouldn't be there.

**The Neutral Fact Rule.** Poverty status and "not found" are facts, not failures. "Not found" uses neutral ink-2 on sunk, never red, and a flag is orange attention, never danger.

## Typography

**UI font:** Kantumruy Pro (Khmer + Latin, OFL), self-hosted as three script-split woff2 files (weights 300 to 700), falling back to Noto Sans Khmer, Khmer OS System, then system-ui. It is the only family for UI text. `--font-data` (monospace) and the `.data` class exist in the CSS but no component uses them yet.

The scale is a fixed rem scale at a ratio of about 1.2, with no fluid type: 13 / 14 / 16 / 18 / 21 / 26 / 32 px. Weights are 400 for body, 500 for meta and controls, and 600 for titles, labels and values.

### Hierarchy
- **Screen title** (600; 2rem on desktop, 1.625rem on mobile): one per screen.
- **Section title** (600, 1.3125rem): detail-panel and styleguide sections.
- **Record value** (600, 1.125rem; 1rem in compact rows): the fact inside a Verified Record row.
- **Body** (400, 1rem): copy and controls.
- **Label** (600 or 500, 0.875rem): badges, chips, table, field hints, stepper label.
- **Caption** (400, 0.8125rem, ink-3): provenance, timeline meta, table sub-lines.

### Named Rules
**The Khmer Height Rule.** `:lang(km)` sets line-height 1.7 (1.6 on headings, buttons and badges), with letter-spacing normal and no text-transform. Latin uses 1.5 (1.25 on headings). Buttons in Khmer swap to 1.6 and trim their block padding so coeng and stacked vowels never clip. Never set letter-spacing or uppercase on anything that can render Khmer.

**The Tabular Figures Rule.** Dates, times, counts, step labels and X-Road ids use `tabular-nums` (`.tabular`, `.num`, `time`).

**The Latin Digits Rule.** In Khmer strings, data numerals use Latin digits ("កម្រិត 1", "ឆ្នាំ 2027", "12 ធ្នូ 2026"), so values match the ministry records and line up in tables.

## Layout

- **Spacing:** 4 px base (`--space-1` through `--space-16`). Each `.stack` sets its own `--stack-gap` (16 px, or 8 px with `.stack-sm` and 32 px with `.stack-lg`), so nested stacks never inherit a parent gap. Clusters default to 8 px (`--cluster-gap`). The reset zeroes the margins on `ul`, `ol`, `dl` and `dd`.
- **Student:** one column with a max width of 30rem (`--student-max`) and 24/16/32 px page padding. `.action-bar` is pinned at the bottom on paper with the sticky shadow and respects `safe-area-inset-bottom`. 48 px touch targets (`--touch`).
- **Committee:** `.split` is a grid with the queue at minmax(22rem, 34rem) on a sunk ground and the detail at 1fr on paper, filling `100dvh - 56px`. Each pane scrolls on its own. Detail body padding is 24/32 px. Controls are 36 px (`--control-compact`). Below 60rem the split stacks and the list caps at 24rem.
- **Breakpoints observed:** 30rem (hides the shell subtitle), 40rem (decision row stacks and the segmented control becomes a 2×2 grid), 60rem (split stacks).
- **Shell:** a navy sticky bar, at least 56 px tall, holding the brand, an optional subtitle and the language switch.
- **Measure:** 65ch for running copy.

## Elevation & Depth

Flat, with tonal layering: paper, then warm white, then sunk, separated by 1 px warm rules. Only two shadows exist.

**Shadow Vocabulary**
- `--shadow-sticky` (`0 -1px 0 var(--line), 0 -8px 20px -12px rgb(19 33 63 / 0.18)`): the student action bar and the committee decision bar, the surfaces pinned to the bottom edge.
- `--shadow-float` (`0 10px 28px -10px rgb(19 33 63 / 0.32), 0 2px 6px -2px rgb(19 33 63 / 0.12)`): toasts only.

Two more small effects exist: a 1 px lift on the active language-switch segment, and focus and current-state rings drawn as `box-shadow` (the input focus double ring, the current timeline dot, the selected queue item inset).

**The Pinned-Only Shadow Rule.** A shadow means "this floats over content": a sticky bar or a toast. Cards, rows and panels get a border, never a shadow.

## Shapes

Modest, square-ish corners: 4 px (xs: skeletons, focus outline), 6 px (sm: inputs, flags, compact buttons, banners, segmented control), 10 px (md: buttons, record rows, panels, toasts), 14 px (lg: device frames in the styleguide only). Pills are only for badges, filter chips, stepper segments and the circular record and timeline icons. The provenance block in a record is set off by a dashed 1 px rule, the only dashed line in the system.

## Components

All live in `crates/app/src/components/` and are exported from `components::*`. The semantic `Tone` enum (Neutral, Info, Attention, Success, Danger, Ink) maps to the `.tone-*` classes.

### Verified Record row (signature): `RecordRow`, `RecordView`, `RecordsLive`
*The product's identity: one government fact with its provenance.* Used in the consent preview, on the verifying screen and in the committee evidence panel. It is a `li` inside `ul.records` (12 px gap).
- **Anatomy:** a 2rem circular state icon, then a body. The head has the record name (600, 1rem) on the left and the state word (600, 0.875rem) on the right. The value (record-value) and detail (ink-2, 0.875rem) follow. The provenance block sits under a dashed rule in ink-3 caption type: a Building icon with the ministry, then "fetched HH:MM" and "X-Road 01a26928…" (the id cut to 8 characters, with the full id in `title`).
- **States** (`data-state`):
  - `pending`: dashed circle spinning slowly (2.4 s), two skeleton bars, ministry only.
  - `verified`: green CircleCheck on green wash, plus value, detail and full provenance.
  - `not_found`: SearchX in ink-2 on sunk, a student explanation (`explain`, on by default; turn it off for reviewers), and provenance.
  - `unavailable`: the whole row turns slate wash with a slate line, RefreshCw, the reason, "retry in Ns", and an optional `on_retry` compact secondary button. No provenance time, because nothing was fetched.
- **Attention:** `RecordView::Verified { attention: true }` (an expired IDPoor card, enrollment not active) keeps the verified icon and gives the row an orange-line border.
- **Variants:** `compact` is the dense committee evidence row: 8/12 px padding, a 1.5rem icon well with a 1rem icon, a 0.875rem name, a 1rem value, a 0.8125rem detail, and provenance on one wrapping row with no indent. `animate` plays the arrival when the state changes. Use it only on the verifying screen.
- **Builders:** `RecordView::idpoor(lang, lookup, today)`, `::exam`, `::enrollment` turn domain `Lookup<T>` values into words. Use them; don't hand-format values.
- **Live region:** `RecordsLive { message }` is a polite, atomic `role=status` announcement for each arrival.

### Buttons: `Button { variant, compact, block, loading, disabled, submit, icon, icon_end }`
*One orange action; everything else is quiet.*
- **Primary:** orange with ink text, 48 px, 10 px radius, 600 weight. Hover and active lighten or darken the orange. Disabled goes to sunk with ink-3 text. While `loading`, a spinning Loader replaces the icon, `aria-busy` is set, and the button keeps its orange at 0.85 opacity.
- **Secondary:** warm white with a line-input border. Hover gives an ink border and a Surface Raised fill.
- **Quiet:** transparent, underlined ink text. Hover gives a thicker underline and a 5% ink tint.
- **Compact:** 36 px, 0.875rem text, 6 px radius, for the committee.
- **Active:** every variant presses 1 px down. Icons are 1.125rem.

### Fields: `TextField`, `TextArea`, `SelectField`
A label (600) above an optional hint (ink-2, 0.875rem) and the control. Controls are 48 px, warm white, with a line-input border and 6 px radius. Hover gives an ink-2 border. Focus gives an ink border plus a surface/ink double ring. When invalid, the border turns 2 px danger and an error line with CircleX and danger text appears, wired through `aria-describedby`. Disabled controls are sunk. `TextArea` has a character counter that turns danger past the limit. `compact` gives 36 px controls.

### Badges, flags, chips
- **`StatusBadge`:** a pill with an icon and the status name. Draft (neutral, PencilLine), Submitted and Verifying (info, Send and Hourglass), UnderReview (ink, Eye), NeedsInfo (attention, CircleHelp), Approved (success, CircleCheck), Waitlisted (neutral, Clock), Rejected (danger, CircleX), Withdrawn (neutral, CircleSlash).
- **`PriorityBadge`:** a three-bar meter (bars filled in current colour, unfilled bars stay visible in line-strong) with a word. High 3, medium 2, standard 1, undetermined 0 (an empty meter, ink-3 text).
- **`FlagNotice`:** an orange-wash box with an orange-text Flag icon, a 600 title and ink-2 help text. Info severity (service unavailable) is slate with RefreshCw. `compact` is the one-line chip used in queue rows. A flag is a fact for a reviewer, never a verdict.
- **`FilterChip`:** a 36 px pill toggle with `aria-pressed`. Pressed is solid ink with paper text, and an optional tabular count.

### Status timeline: `Timeline { items }`
*Shown identically to student and committee.* An `ol` with 2rem circular dots tinted by tone (a tone-mapped icon for each `EventKind`) joined by a 2 px line-colour rail. Each item has a 600 title, ink-3 meta (actor and time) and an optional note box (a decision reason or info request). The last item is current and gets a paper/currentColor ring.

### Stepper: `Stepper { step, total }`
The text "Step 2 of 4" (tabular, ink-2) over 4 px pill segments: done and current segments are ink, the rest are line. The track is `aria-hidden`; the text carries the meaning.

### Committee queue: `SplitView`, `QueueRow`, `SortHeader`, `.table`
- **`SplitView { list_label, list, detail }`:** a `nav` list pane and a `section` detail pane.
- **`QueueRow`:** name, sub-line, priority on the right, and meta chips (status and compact flags) below. Hover is Row Hover (#fbf8f2). Selected (`aria-current`) is Select Wash with an inset 2 px ink ring. Focus is a 2 px ink outline inset.
- **`.table`:** a dense 0.875rem table with a sticky 40 px sunk header and rows of warm-white cells. A selected row (`aria-selected`) is Select Wash with a 2 px ink outline. `SortHeader` sets `aria-sort` and an ArrowUpDown/ArrowUp/ArrowDown icon at 55% opacity, or 100% when sorted.
- `.queue-toolbar` is the sticky sunk header of the list pane, for search and filter chips.

### Decision bar: `DecisionBar { on_submit, busy, error, initial, show_errors }`
A sticky warm-white form with the sticky shadow, pinned to the bottom of the detail pane. It holds a segmented radio group (Approve, Waitlist, Reject, Request info, each with its icon; checked is solid ink; a 2×2 grid below 40rem), a required reason `TextArea` with a counter, and the primary submit. Errors only appear after the first submit attempt, or straight away when `show_errors` is set (for example in the styleguide). A server error shows as a danger banner with `role=alert`.

### Feedback: `Toast`, `ToastRegion`, `EmptyState`, `ErrorState`, `OfflineBanner`, `Skeleton`, `QueueItemSkeleton`
- **Toast:** navy, 10 px radius, float shadow. The icon is tinted by tone (the toast-* tokens) and there is a dismiss button. It slides up 8 px over 320 ms. `ToastRegion` is a polite live region, bottom centre.
- **EmptyState / ErrorState:** a left-aligned `state-panel` with a 2rem icon, a title and ink-2 body. Errors use a danger icon, `role=alert` and an optional retry button. Copy never blames the student.
- **OfflineBanner:** a slate banner with WifiOff.
- **Skeletons:** sunk blocks shaped like the content, pulsing at 1.6 s.

### Language switch: `LanguageSwitch`
A two-segment control (40 px tall, 4.5rem minimum width). On paper the active segment is warm white with a 1 px lift. On the shell it is transparent with a shell-line border, and the active segment is paper with ink text.

### Icons: `Ico { icon }` (`crate::icons::Icon`)
Lucide, inlined SVG paths: 24 px grid, stroke 2, round caps, `currentColor`. Default size 1.25em; components set their own sizes. To add one, add it to the `Icon` enum. Never use emoji or another set.

### Motion
Durations: fast 120 ms (hover and press), base 200 ms (record border and background), slow 320 ms (toast), arrive 420 ms (a record resolving). Easing is `cubic-bezier(0.16, 1, 0.3, 1)` for out and `cubic-bezier(0.65, 0, 0.35, 1)` for the skeleton pulse. Arrival: the content rises 6 px and unclips from 40%, while the icon pops in from scale 0.6. Under `prefers-reduced-motion` every duration token drops to 0 and spins, pulses, arrivals and toasts are switched off.

### Accessibility floor
A 3 px ink `:focus-visible` outline offset by 2 px (orange on the shell and in toasts). There is a skip link. Live regions cover record arrival and toasts. Statuses are icon + text + colour. Contrast is AA across the palette (see the header of `tokens.css`). Semantic elements throughout: `button`, `label`/`for`, `fieldset`/`legend`, `nav`, `section`, and `ol` for the timeline.

## Do's and Don'ts

### Do:
- **Do** build every screen from `components::*` and `tokens.css` variables. A new value goes into `tokens.css` by agreement, not inline.
- **Do** show every government value in a `RecordRow` with ministry, fetch time and short X-Road id, on both surfaces.
- **Do** use one primary (orange, ink text) button per screen. Use secondary, quiet or compact for everything else.
- **Do** pair every status colour with its Lucide icon and a word, as `StatusBadge`, `FlagNotice` and `PriorityBadge` already do.
- **Do** keep Khmer at line-height 1.7 (1.6 tight), with no tracking or caps, and check that coeng doesn't clip in buttons, chips and badges.
- **Do** use 48 px controls on the student surface and `compact` (36 px) on the committee surface.
- **Do** use `tabular-nums` for dates, times, counts and ids.
- **Do** respect `prefers-reduced-motion`; animate records only on the verifying screen.

### Don't:
- **Don't** put white text on orange (#e8833a). It fails AA.
- **Don't** use orange for decoration, selection, progress, section accents or icons that carry no attention meaning.
- **Don't** show "not found in IDPoor" or a flag in danger red. It's a neutral fact or an attention flag for a person to decide on.
- **Don't** add shadows to cards, rows or panels. Shadows belong only to sticky bars (`--shadow-sticky`) and toasts (`--shadow-float`).
- **Don't** nest panels inside panels, or round corners beyond 14 px except for pills.
- **Don't** use emoji, a second icon set, gradients, glass effects or glows.
- **Don't** concatenate translated fragments. Use a whole `MsgKey` with `tf` placeholders.
