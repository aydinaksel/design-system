# Design System

[Leptos](https://leptos.dev) 0.8 components styled with
[Tailwind CSS](https://tailwindcss.com) 4: buttons, dialogs, menus, comboboxes,
form fields, tabs, toasts, and server-driven data tables whose state lives in
the URL. Icons come from [Lucide](https://lucide.dev) through
[lepticons](https://crates.io/crates/lepticons).

| Crate | Purpose |
| --- | --- |
| `design-system` | The components. |
| `table-query` | Serializable table state (search, filters, sorting, paging), shared by the browser and the server functions that answer it. |
| `component-gallery` | A Leptos app that renders every component, for development. |

## Using It

Tailwind only generates classes it finds in the files it scans, so an app has
to import the stylesheet this crate ships, and that needs a path it can rely on.
The simplest is to check this repository out next to the app and depend on it
by path, forwarding the app's features:

```toml
[dependencies]
design-system = { path = "../design-system/crates/design-system" }

[features]
hydrate = ["design-system/hydrate"]
ssr = ["design-system/ssr"]
```

Then import its stylesheet after Tailwind, by the same relative route:

```css
@import "tailwindcss";
@import "../../design-system/crates/design-system/style/design-system.css";
```

For Nix builds, pin this repository as a non-flake input
(`github:aydinaksel/design-system/v0.9.0`) and copy it beside the app's source
before building, so the same relative paths resolve inside the sandbox.

The imported stylesheet adds the crate's sources to Tailwind's scan and
defines the animations the components use.

## Accent Colour

Buttons, focus rings, selected states and links use an `accent-50` to
`accent-900` scale, which defaults to Tailwind's blue. Every app sets its own
scale after importing the stylesheet, all ten shades from 50 to 900, even when
it keeps blue, so its colour is a choice made in the app. An app with its own
brand scale points the accent at it:

```css
@theme inline {
  --color-accent-50: var(--color-brand-50);
  --color-accent-900: var(--color-brand-900);
}
```

Informative tones and chart colours stay the same in every app, because they
carry meaning rather than brand.

## Choosing an Editing Pattern

The same kind of edit should look and behave the same on every page, so pick
by what is being edited:

| Editing | Use | Gallery |
| --- | --- | --- |
| A row of values typed in sequence, such as document lines | `LineItems`, edited in place | `/line-items` |
| Rows of a long, paged list, such as open purchase request lines | `ServerTable` with `editing`, edited in place | `/editable-table` |
| A record with more fields than its table shows, such as a contact or an address | `FormDialog`, opened from the row | `/dialogs` |
| The page's own header fields | `FieldSection` with `SectionEditing` | `/field-sections` |

A document's lines are always `LineItems`, on a new document and on a posted
one alike. Where a posted document's lines can be corrected but not added to,
pass `existing_lines_only`.

When a line has more fields than fit as columns, such as notes or a batch
number, pass `details` to lay out the rest in fieldsets. Edit still changes the
line in its row, and More opens the whole line in a `FormDialog`, with the
columns as labelled fields above the details. Both share the line's draft,
checks and save, so a line half edited in its row moves to the dialog intact.

A line that has to load something before it can be saved, such as the
details of a chosen item, passes that load to `LineForm::wait_for`. Save then
waits for it with a spinner instead of reporting the line as wrong. A column
whose edit control needs more room than its values, such as an item search
over a column of codes, sets `editing_width_characters`; tables that cannot be
edited keep the narrower width.

Rows of a `ServerTable` can be picked and edited on the same table. Picking
pauses while a row is open.

Offer one way to edit a value: a field edited in its row is not also edited
from a separate dialog. A save that removes something asks first: pass
`ask_before_saving` to `LineItems` or `RowEditingSetup`, as the stock count on
`/editable-table` does.

A `FieldRow` sets its label beside its value. A value that runs over several
lines among other rows, such as an address, uses `FieldRowLayout::Stacked`,
with the label above. Long text that has a section to itself, such as a
document's comments, uses `FieldRowLayout::Paragraph`: the section's title
names it, and its box stays the same size when it opens for editing.

## Loading a Page

Every wait has one owner, and only the owner shows that it is waiting. All of
them use one spinner, which fades in only after 500ms and stays at least 300ms
once shown, so a fast load shows nothing and a slow one never flickers.

Arriving at a page is owned by the page. The page's root is the owner:
`ListPage`, `Loaded`, or `ArrivingPage` in place of a page's own `<main>`. The
page stays hidden until everything it needs first has loaded, its own data and
each table's first rows, then fades in whole. A slow arrival shows one spinner
in the middle of the page. Tables and `Loaded` inside an arriving page show
nothing of their own meanwhile. Leaving a page fades it out: give the element
that holds the routes the `page-transition` class and pass `transition=true`
to `Routes`.

`Loaded` takes the loaded data and a `view` that receives it as a signal:

- Loading the same record again, as after a save, keeps the page on screen
  and updates its values in place.
- Opening another record fades the old one out until the new one arrives.
  Pass `identity`, the record the page asks for, and `identity_of`, which
  names the record a load returned.

Build the page inside `view` from the signal rather than from a snapshot, so
values change in place. A `FieldRow` whose text changes, and a `DataTable` cell
whose value differs from its row's last render, then tint briefly and rise into
place. Nothing moves on the first load, on opening another record, or for
readers who ask for reduced motion. `/page-loading` shows all of it.

Changing what a table shows, by paging, filtering or sorting on the server, is
owned by the table. Its rows dim at once and stay at that one level; a slow
load shows the spinner over them without a cover, and the new rows replace
them at full strength. Turn on Load Slowly on `/quick-filters` to see it. A
line's Save and `LoadingState` use the same spinner where they wait.

## Gallery

```sh
nix run .#watch
```

serves the gallery at <http://localhost:3005> and rebuilds on every change.

## Development

`nix develop` provides the toolchain. `just check` runs rustfmt, leptosfmt,
Clippy for the server and the WebAssembly targets, and the tests.

`just behaviour` serves the gallery and runs the scripted page checks in
Chromium; `/behaviour-checks` lists what each one does. `just browser-tests`
mounts single components in headless Firefox and Chromium with
`wasm-bindgen-test`. A check about one component belongs there, written in Rust;
a check about a page, its navigation or its loading belongs in the behaviour
checks.

## Waiting on Browsers

Dialogs and the phone drawer set `closedby="any"`, so the browser closes them
when the backdrop is clicked. Safari does not support it yet, so
`closes_on_backdrop_click` in `dialog.rs` still measures backdrop clicks in
browsers without it. Once Safari ships `closedby`, delete
`closes_on_backdrop_click` and `clicked_the_backdrop`.

A table that sizes to its rows slides its height with `animate_height_changes`
in `layout_motion.rs`, and a table marks how far it has scrolled with
`scroll_edges.rs` for its edge shadows and frozen-column lines. Both measure in
Rust because not every browser has `interpolate-size` and scroll-driven
animations yet; Firefox has no `interpolate-size`. Once every browser has both,
a height transition to `auto` and an `animation-timeline` can replace them.

## License

MIT, see [LICENSE](LICENSE).
