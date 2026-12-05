# Gravity UI for GPUI

A native [Rust](https://www.rust-lang.org/) + [GPUI](https://gpui.rs) port of
[**Gravity UI**](https://gravity-ui.com), Yandex's open-source design system
(`@gravity-ui/uikit` v8.3.0): the same components, design tokens, typography, icons, light/dark
themes and interaction patterns, for GPU-accelerated desktop applications.

The library is built on [Zed](https://zed.dev)'s GPUI framework (the immediate/retained UI layer
behind Zed and many native Rust apps). It is a component library, not a runtime: you compose
GPUI elements from `gravity-uikit` widgets and style them with the usual GPUI `Styled` API.

```rust
use gpui::{App, Application, Bounds, WindowBounds, WindowOptions, prelude::*, px, size};
use gravity_uikit::prelude::*;
use gravity_uikit::theme::{self, ThemeMode};

struct MyApp;

impl gpui::Render for MyApp {
    fn render(&mut self, _window: &mut gpui::Window, cx: &mut gpui::Context<Self>) -> impl gpui::IntoElement {
        let theme = cx.theme();
        v_flex()
            .gap(px(12.0))
            .p(px(24.0))
            .bg(theme.color.base_background)
            .text_color(theme.color.text_primary)
            .child(Text::new("Hello, Gravity").variant(TextVariant::Header2))
            .child(
                Button::new("save")
                    .label("Save")
                    .view(ButtonView::Action)
                    .start_icon(IconName::FloppyDisk),
            )
    }
}

fn main() {
    let application = Application::new().with_assets(gravity_uikit::Assets);
    application.run(|cx: &mut App| {
        gravity_uikit::init(cx); // registers Inter + the light theme
        let bounds = Bounds::centered(None, size(px(900.), px(600.)), cx);
        cx.open_window(
            WindowOptions {
                window_bounds: Some(WindowBounds::Windowed(bounds)),
                ..Default::default()
            },
            |window, cx| {
                // Follow the OS appearance (Cmd/System light–dark).
                std::mem::forget(theme::follow_system_appearance(window, cx));
                cx.new(|_| MyApp)
            },
        )
        .unwrap();
        cx.activate(true);
    });
}
```

## Why this exists

Gravity UI is a mature, accessible design system with a distinctive visual language (the yellow
brand, compact 4px spacing, Inter typography, dense controls). Web apps porting to native desktop
lose that language unless the design system itself moves with them. This crate is a 1:1
translation where GPUI allows it:

* **Design tokens are generated, not retyped.** `scripts/generate_theme.py` reads Gravity's
  generated theme CSS (`assets/gravity/theme-default.generated.css`) and emits
  `crates/uikit/src/theme/tokens.rs`: all 449 colour tokens for light and dark, the 21-variant
  typography scale, radii, fonts and accent weights.
* **Component styling is ported from the original SCSS**, including sizes, paddings, states,
  borders, shadows and per-view tokens. Each module documents which Gravity files it ports.
* **The full icon set** (`@gravity-ui/icons`, 809 icons) is embedded and exposed through a typed
  `IconName` enum, and the **Inter** font face Gravity uses is bundled and registered with GPUI.
* **Interactions behave like a desktop app**: hover/press states, keyboard focus with Gravity
  focus rings, Enter/Space activation, Escape dismissal, tab order, and window-level overlays.

## Gallery

`crates/gallery` is a live showcase and visual-regression harness for every component, with both
themes:

```bash
cargo run -p gravity-uikit-gallery                             # all sections, follows OS theme
cargo run -p gravity-uikit-gallery -- --section button --theme dark
cargo run -p gravity-uikit-gallery -- --list                   # list section ids
```

For automated screenshots on macOS (uses `screencapture`):

```bash
scripts/capture.sh /tmp/alert-light.png --section alert --theme light --bare
scripts/capture_all.sh /tmp/gallery-shots                      # every section, light + dark
```

Reference screenshots of the real web components can be captured from the Gravity UI Storybook
(`cd ../uikit && npm run start`) into `reference/` with `scripts/reference_shots.cjs`, and
`scripts/reference_styles.cjs` prints the computed CSS of any story for exact comparisons.

## Theming

```rust
use gravity_uikit::theme::{ActiveTheme, Theme, ThemeMode};

// Switch the whole process (all windows re-render on cx.refresh_windows()).
Theme::init(cx, ThemeMode::Dark);

// Customise any design token: colours are plain Rgba values.
let mut theme = Theme::dark();
theme.color.set("color-base-brand", gpui::rgb(0xff0000));
theme.color.base_brand_hover = /* … */;
cx.set_global(theme);
```

`Theme` exposes `color` (all Gravity colour tokens), `typography`, `radius`, `shadows`,
`font_sans`/`font_mono`, and `mode`. Both Gravity themes are implemented; high-contrast themes are
not yet ported.

## Components

See [`docs/PARITY.md`](docs/PARITY.md) for the component-by-component porting status, the Gravity
source each one mirrors, and documented deviations. As of the current port the library covers the
everyday desktop component set: buttons, text and typography, cards, labels/tags, links, avatars,
user cells, alerts, progress, loaders/spinners, skeletons, checkboxes, radios, switches, inputs
and text areas, number/PIN inputs, sliders, selects, menus, tabs, breadcrumbs, pagination,
accordions, disclosure, steppers, modals/dialogs, drawers/sheets, popups, popovers, tooltips,
toasts, palettes/colour pickers, lists, tables, file drop zones and more.

## Repository layout

```
crates/uikit     the library (theme, assets, typography, icons, components)
crates/gallery   showcase app + screenshot harness
assets/gravity   verbatim Gravity theme CSS (generator input)
assets/icons     @gravity-ui/icons SVGs (MIT)
assets/fonts     Inter faces (SIL OFL 1.1)
reference/       screenshots of the web components used as the visual baseline
scripts/         theme generator, capture & reference tooling
```

## License

The port itself is MIT-licensed (see [LICENSE](LICENSE)). Gravity UI, its icon set and fonts keep
their original licenses — see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Gravity UI is a trademark of Yandex. This is an independent port and is not affiliated with or
endorsed by Yandex.
