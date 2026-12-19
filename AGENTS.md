# Gravity UI for GPUI — contributor guide

This repository is a **native Rust/GPUI port of the Gravity UI design system**
(`@gravity-ui/uikit` v8.3.0). The goal is that a desktop app using this library looks, feels and
behaves like the web components as closely as GPUI allows. Fidelity beats invention: every
colour, radius, padding, font metric and interaction should be traceable to the React/SCSS
source in `../uikit`.

## Repository map

```
rust-uikit/
├── assets/
│   ├── gravity/            # verbatim copies of Gravity's generated theme CSS (source of truth)
│   ├── icons/              # the complete @gravity-ui/icons set (809 SVGs, MIT)
│   └── fonts/              # Inter (the Gravity font stack) + its licence
├── crates/uikit/           # the library
│   ├── build.rs            # generates the IconName enum + icon asset table
│   └── src/
│       ├── lib.rs          # init(), prelude, crate docs
│       ├── theme/          # Theme global, generated design tokens (tokens.rs)
│       ├── assets.rs       # GPUI AssetSource for icons
│       ├── fonts.rs        # Inter registration
│       ├── icons.rs        # Icon element + IconName
│       ├── typography.rs   # Text element, TextVariant, TextColor
│       ├── styling.rs      # shared helpers (h_flex, keyed_focus_handle, RoundCorners, …)
│       └── components/     # one module per Gravity component
├── crates/gallery/         # showcase app + visual regression harness
│   └── src/sections/       # one gallery section per component family
├── reference/              # screenshots of the real Gravity UI (storybook) per component
└── scripts/                # theme generator, capture + reference-screenshot tools
```

The Gravity UI checkout lives one level up, at `../uikit`. Read the original source there:

* component: `../uikit/src/components/<Name>/`
* theme tokens: `../uikit/styles/themes/default.generated.css` (already copied into `assets/`)
* shared SCSS mixins: `../uikit/styles/mixins.scss`

## Build & test

```bash
cargo check -p gravity-uikit          # fast type check
cargo test -p gravity-uikit           # unit tests
cargo build --bin gallery             # build the gallery
cargo run -p gravity-uikit-gallery -- --section button --theme light
cargo run -p gravity-uikit-gallery -- --list     # list section ids
```

Keep Rust build output under 20 GB (19,531,250 KiB) throughout each task. Check
`du -sk target` before and after builds, including any separate build directories in the total.
Use `CARGO_INCREMENTAL=0 CARGO_PROFILE_DEV_DEBUG=0` for routine builds and tests.
Leave enough room for the entire next build. If space is tight, wait for active builds to
finish and clean stale Cargo artifacts before continuing.

The whole team shares one `target/` directory: `cargo` serialises behind a lock, so a check can
wait for another agent. That is expected — if you need to iterate quickly, keep changes small and
re-run `cargo check -p gravity-uikit` after each chunk rather than rebuilding the gallery repeatedly.

### Development without focus stealing

The gallery must never pull focus away from your editor while you work:

* **Debug builds launch in the background by default** — the window appears and renders, but
  macOS keeps the previously frontmost app focused. The gallery switches the app to the
  `NSApplicationActivationPolicyAccessory` policy (setting `WindowOptions.focus = false` alone is
  not enough: ordering a Regular app's window front activates it), and never calls
  `cx.activate(true)` / `window.activate_window()`.
* Release builds behave like a normal foreground app.
* Overrides: `GRAVITY_FOCUS=1` / `--focus` forces foreground, `GRAVITY_NO_FOCUS=1` (and
  `GN_NO_FOCUS=1`, `GRAVITY_BACKGROUND`) / `--no-focus` forces background.
* `scripts/capture.sh` and `scripts/capture_all.sh` set `GRAVITY_NO_FOCUS=1` automatically, so
  all screenshot runs are non-intrusive and the window stays capturable.

## Visual verification (required)

Every component must be checked visually before you call it done. Two tools exist:

```bash
# Screenshot our gallery (light or dark, one section, no chrome):
scripts/capture.sh /tmp/checkbox-light.png --section checkbox --theme light --bare
scripts/capture.sh /tmp/checkbox-dark.png  --section checkbox --theme dark  --bare

# Screenshot the real Gravity UI storybook (must be running: `cd ../uikit && npm run start`):
NODE_PATH=../uikit/node_modules node scripts/reference_shots.cjs reference/checkbox light \
  components-inputs-checkbox--default
```

Then read the PNGs back (`read_image`) and compare. Save at least one reference screenshot per
component under `reference/<component>/`. For exact numbers, use the computed-style technique:

```js
// scripts/reference_styles.cjs — copy it, edit STORY and SELECTORS
NODE_PATH=../uikit/node_modules node scripts/reference_styles.cjs
```

It prints `getComputedStyle` for the story DOM (colours, padding, borders, pseudo-elements), which
is the authoritative way to resolve any ambiguity in the SCSS.

## Theme and design tokens

The theme is a GPUI global. Read it with `cx.theme()` (import `gravity_uikit::prelude::*`):

```rust
let theme = cx.theme();
theme.color.base_brand;              // all 449 Gravity colour tokens
theme.color.text_secondary;
theme.typography.header_1;           // font family/size/line-height/weight presets
theme.radius.m;                      // border radii xs..xl
theme.shadows.float;                 // Vec<BoxShadow> presets (float/popup/toast/modal/focus rings)
theme.font_sans;                     // "Inter"
```

* **Never hardcode a colour.** Every value must come from `theme.color.*` (generated 1:1 from
  `--g-color-*`). Grep `crates/uikit/src/theme/tokens.rs` for the token name.
* Typography: use `Text`/`TextVariant` for text, and `TextStyled::text_metrics`/`text_variant`
  when applying type to a container (e.g. a button).
* Spacing: `theme::spacing::X1..X10` (4px scale), `theme::control_heights::{XS..XL}`.
* Both light and dark themes must look correct; the gallery can switch with `--theme`.

## Component recipe

Most components are stateless, builder-style values implementing `RenderOnce`:

```rust
use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, prelude::*, px};
use crate::theme::{ActiveTheme, ThemeMode};
use crate::styling::h_flex;

/// One-line description + link to the Gravity component it ports.
#[derive(IntoElement)]                  // required: makes the value usable in .child(...)
pub struct Badge {
    label: SharedString,
    theme: BadgeTheme,
}

impl Badge {
    pub fn new(label: impl Into<SharedString>) -> Self { /* … */ }
    pub fn theme(mut self, theme: BadgeTheme) -> Self { self.theme = theme; self }
}

impl RenderOnce for Badge {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        div()
            .px(px(8.0))
            .rounded(theme.radius.s)
            .bg(theme.color.base_generic)
            .child(self.label)
    }
}
```

Rules:

1. **Ids are `impl Into<SharedString>`** (not `ElementId`), because GPUI cannot build an
   `ElementId` from an owned `String`. Convert inside: `ElementId::Name(id.into())`.
2. **Focus** for clickable/focusable components: use `crate::styling::keyed_focus_handle`
   (persists the `FocusHandle` in window keyed state), `.track_focus(&handle)` and style the
   focus ring with `.focus(|style| style.shadow(theme.shadows.focus_ring.clone()))` or the brand
   variant. Keyboard activation of Enter/Space is automatic for `.on_click` once focused.
3. **Hover / active**: `.hover(|style| style.bg(color))` / `.active(...)`. Hover/active colours
   are Gravity tokens (`base_*_hover`, `base_simple_hover`, …) — check the original SCSS.
4. **Disabled** components must not fire callbacks, must show `theme.color.text_hint` text and
   use the correct disabled background from the SCSS.
5. **Stateful components** (checkbox, switch, inputs, selects, tabs, accordions …) take the
   controlled value + an `on_change`/`on_click` callback where the web component does. Gallery
   sections that need state create their own entity with `window.use_keyed_state` (see below) —
   do not add state to the gallery struct.
6. Public items get `///` doc comments with the Gravity CSS names where useful. Register nothing
   in `lib.rs`/`mod.rs` — `pub use <module>::*;` is already in place, so anything public in your
   module is exported automatically. **Never edit shared files** (`lib.rs`, `components/mod.rs`,
   `sections/mod.rs`, `gallery/src/main.rs`, `theme/`, `styling.rs`, `Cargo.toml`) without telling
   the lead — they are owned by the lead.
7. No new dependencies. `gpui` only (plus std).

## Gallery sections

Each component family has a section file `crates/gallery/src/sections/<module>.rs`, already listed
in `sections/mod.rs`. Replace the stub body with a demo covering the component's stories. If the
demo needs state, make the section a small GPUI entity stored in window keyed state:

```rust
struct CheckboxDemo { checked: bool }

impl Render for CheckboxDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        Checkbox::new("demo")
            .label("Check me")
            .checked(self.checked)
            .on_change(cx.listener(|this, checked, _, cx| {
                this.checked = *checked;
                cx.notify();
            }))
    }
}

pub fn section(window: &mut Window, cx: &mut gpui::App) -> impl IntoElement {
    // Correct gpui 0.2.2 signature: the init closure returns the *state* value itself, not an
    // entity created with cx.new — use_keyed_state wraps it into Entity<S> for you.
    window.use_keyed_state("section-checkbox", cx, |_window, _cx| CheckboxDemo { checked: true })
}
```

`window.use_keyed_state` returns `Entity<Demo>`, which renders directly as a child. Keep the
section’s id stable and unique (`"section-<name>"`). Do **not** pass `cx.new(|_| Demo { .. })` to
`use_keyed_state`: that yields `Entity<Entity<Demo>>`, which is not `IntoElement`.

## Definition of done

* `cargo check -p gravity-uikit` clean (no new warnings), `cargo test -p gravity-uikit` passes.
* Gallery section builds and renders in **both** light and dark themes.
* You have read both screenshots and the component visually matches the Gravity reference
  (save the reference screenshot under `reference/<component>/`).
* Module docs state which Gravity files/version it ports and any deliberate deviations
  (e.g. “no web `<a href>` semantics; use `on_click`”).
* The shared task is marked complete with a short note of what was verified.

## Interaction parity notes (desktop vs web)

* We do not implement `href`/navigation semantics; links/buttons call `on_click`.
* Transitions: GPUI has no CSS transitions for most properties; hover/active state changes are
  immediate. Do not fake them with timers unless the effect is important (loading stripes and
  spinners do animate via `gpui::Animation`).
* Text selection, IME and clipboard are the app's responsibility unless the component is an
  input (`TextInput` owns a real editing state).
* Modal/popup overlays use GPUI `deferred(anchored(...))` painting so they escape scroll
  containers; follow the patterns established in `popup.rs`/`modal.rs`.
