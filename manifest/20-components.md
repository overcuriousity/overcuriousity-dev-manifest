# 20 · Components

Every component has a reference implementation in `crates/oc-kit/src/ui/` and appears in the demo; see the inventory in `crates/demo/README.md`.

Applies to: web.

## Links and buttons

- MUST CMP-01: a **link** goes somewhere: an `<a href>` that changes the page, has no side effect and can open in a new tab. Underlined, same size and weight as the text around it.
  - in prose: accent colour
  - in data (tables, facts, breadcrumbs): text colour, muted underline, accent on hover
- MUST CMP-02: a **button** does something: a `<button>`, always a box or an icon, never accent-coloured text. Variants:
  - primary: accent fill, at most one per view
  - default: elevated fill and border
  - danger: danger tint and border, filled on hover
  - icon: borderless, 32 px target (24 px in rows), tooltip naming the action and its shortcut
- MUST CMP-03: disabled is 0.4 opacity and a disabled primary turns neutral; busy is `aria-busy` with a spinner shown only after 400 ms.
- MUST CMP-04: one focus ring everywhere: 1.5 px accent outline, 2 px offset, `:focus-visible` only.
- NEVER CMP-05: accent text that is not a link, underlined text that is not a link, links styled as buttons, buttons styled as links, text-only buttons, bold or enlarged links, two primaries in one view.

## Tables

- MUST CMP-06: header in surface fill, weight 500, secondary colour, visible vertical dividers between header cells, `border-strong` underline, sticky.
- MUST CMP-07: rows 2.25rem high (compact 1.95rem) with `border-subtle` hairlines; hover fills `bg-hover`.
- MUST CMP-08: selection is an `accent-dim` tint plus a 1 px accent frame around the row. *Why: visible at a glance without a heavy left bar.*
- MUST CMP-09: a copy button next to every value worth copying, always visible, solid muted colour.
- MUST CMP-10: other row actions (filter to, exclude, pin) appear on hover or focus, stay visible on the selected row and are always visible on touch.
- MUST CMP-11: the actions column is right-aligned, its header visually hidden but named "Actions" for screen readers.
- MUST CMP-12: long text truncates with an ellipsis; copy and the inspector give the full value.
- MUST CMP-13: extra width shows more columns, by tier (see `30-layout.md`).

## Notices

- MUST CMP-14: a coloured status symbol plus text in normal colour, separated by hairlines, with an optional action button at the end.
- NEVER CMP-15: a box, a tint or a coloured left stripe around a notice.
- MUST CMP-16: undo notices read "Deleted 'X' · Undo", hide after 6 s and pause while hovered or focused.

## Facts, empty states, forms

- MUST CMP-17: facts lists pair a muted label column with values, copy buttons and hairline rows.
- MUST CMP-18: an empty state is one line saying what is missing and how to add it, plus the button to do it. No illustrations.
- MUST CMP-19: labels above fields; placeholders never replace labels; correct `type`, `inputmode` and `autocomplete`; inputs at least 16 px on touch; validation uses the notice pattern inline.
- MUST CMP-20: an autocomplete field is a wrapper carrying the ranked suggestions as JSON in `data-oc-complete` (such fields wire themselves on load and after swaps), holding the label, the input (`autocomplete="off"`, `aria-describedby="oc-complete-help"`), an `aria-hidden` ghost laid over the input with the same border, padding and font, and one slot under the input, one button row high, that holds a "Take word" button (`type=button`) and a single-line row of up to five values, the first candidates. An empty field shows that row, a field with text shows the take button; the other is `inert` and invisible, and the slot never changes height. The ghost never changes the field's size or touch target.

## Menus, pickers, dialogs

- MUST CMP-21: the server renders a native `<select>`; on `(pointer: fine)` the kit upgrades it to a keyboard-navigable listbox; on `(pointer: coarse)` the native picker stays. The same applies to dates.
- NEVER CMP-22: a native picker on desktop or a custom picker on touch.
- MUST CMP-23: dialogs are `<dialog>` (max 26rem, scrim) on desktop and the same content as a bottom sheet on touch or narrow screens.

## Copy, keyboard, text size

- MUST CMP-24: copy writes the full value, flips the icon to a check for 1.5 s and announces "Copied"; it is offered only in secure contexts.
- MUST CMP-25: every shortcut is shown in its tooltip ("Filter to this (F)"); `?` lists them all, `/` focuses search, Esc closes the innermost layer; shortcuts never fire while typing, except Tab in a field with a visible suggestion (see autocomplete in `40-interaction.md`).
- MUST CMP-26: text size has two steps, default (100 %) and compact (87.5 %, rows tighten more than text), toggled in the top bar and stored like the theme.
