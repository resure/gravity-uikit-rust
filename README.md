# Gravity UI for GPUI

A native [Rust](https://www.rust-lang.org/) + [GPUI](https://gpui.rs) port of
[**Gravity UI**](https://gravity-ui.com), Yandex's open-source design system
(`@gravity-ui/uikit` v8.3.0): the same components, design tokens, typography, icons, light/dark
themes and interaction patterns, for GPU-accelerated desktop applications.

Compose `gravity-uikit` widgets with [Zed](https://zed.dev)'s GPUI elements and style them
with the GPUI `Styled` API. The example uses `gpui` and `gpui_platform` 0.3.0.
Gravity's `Checkbox`, `Radio` and `Switch` use [GPUI Kit Base](https://gpui-kit.com/base/) 1.0 internally. Apps
can keep using the Gravity builders without adding a direct dependency on `gpui-base`.

```rust
use gpui::{App, Bounds, TaskExt, WindowBounds, WindowOptions, prelude::*, px, size};
use gravity_uikit::prelude::*;
use gravity_uikit::theme;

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
    let application = gpui_platform::application().with_assets(gravity_uikit::Assets);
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
                theme::follow_system_appearance(window, cx).detach();
                cx.new(|_| MyApp)
            },
        )
        .detach_and_log_err(cx);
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
  default and high-contrast CSS in `assets/gravity` and emits
  `crates/uikit/src/theme/tokens.rs`: 449 colour tokens across four themes, the 21-variant
  typography scale, radii, fonts and accent weights.
* **Component styling is ported from the original SCSS**, including sizes, paddings, states,
  borders, shadows and per-view tokens. Each module documents which Gravity files it ports.
* **The full icon set** (`@gravity-ui/icons`, 809 icons) is embedded and exposed through a typed
  `IconName` enum, and the **Inter** font face Gravity uses is bundled and registered with GPUI.
* **Interactions behave like a desktop app**: hover/press states, keyboard focus with Gravity
  focus rings, Enter/Space activation, Escape dismissal, tab order, and window-level overlays.

## Gallery

`crates/gallery` is a live showcase and visual-regression harness for every ported component, with
component search and controls for preview theme, reading direction, and desktop or mobile behavior.

![Gallery, light theme](docs/screenshots/gallery-light.png)

![Gallery, dark theme](docs/screenshots/gallery-dark.png)

```bash
cargo run -p gravity-uikit-gallery                             # all sections, follows OS theme
cargo run -p gravity-uikit-gallery -- --section button --theme dark-hc
cargo run -p gravity-uikit-gallery -- --section select --direction rtl
cargo run -p gravity-uikit-gallery -- --section select --platform mobile
cargo run -p gravity-uikit-gallery -- --path /story/components-inputs-button--loading
cargo run -p gravity-uikit-gallery -- --list                   # list section ids
```

`--path` opens a Storybook story or docs page in the native explorer. It also accepts
shared Storybook URLs and docs heading fragments. URL theme, direction, and platform settings
apply unless overridden by the corresponding command-line flags.

Use **File → Copy Storybook Link** to share the current example or docs heading with its
preview settings. The link icon beside a docs heading copies that heading directly. The
isolation button opens the matching Storybook story preview in your browser.

Choose **File → View Rust Example** or the code icon to see the Rust code for the current demo.
Use **View Rust** beside a live preview on a docs page to open that specific example.
**Full source** includes imports and helper code, and **Copy Rust** copies the view you have open.

For a PNG of the gallery contents on macOS, use `--render` after the output path.
This builds the gallery with `native-capture` and renders a hidden window directly
through GPUI. It waits 800 ms for assets and transitions. The PNG excludes system
window controls and requires no Screen Recording permission.

```bash
scripts/capture.sh /tmp/colors.png --render --path /story/colors--backgrounds --theme dark
scripts/capture_all.sh /tmp/gallery-shots --render --sections radio,checkbox,switch
```

To include the macOS window controls, use the default `screencapture` mode.

```bash
scripts/capture.sh /tmp/alert-light.png --section alert --theme light --bare
scripts/capture_all.sh /tmp/gallery-shots                      # every section, light + dark
scripts/verify.sh                                              # fmt + check + tests + docs + screenshots
```

### Development without focus stealing

Debug builds of the gallery launch in the background: the window renders and can be captured, but
macOS keeps your current app focused (the gallery switches to the accessory activation policy, not
just `WindowOptions.focus = false`). Release builds are normal foreground apps.

```bash
cargo run -p gravity-uikit-gallery                                # debug: background launch
GRAVITY_FOCUS=1 cargo run -p gravity-uikit-gallery                # force foreground
GRAVITY_NO_FOCUS=1 cargo run -p gravity-uikit-gallery             # force background
cargo run -p gravity-uikit-gallery -- --focus                     # same via CLI flag
```

All capture scripts set `GRAVITY_NO_FOCUS=1`, so screenshots never yank focus.

Reference screenshots of the real web components can be captured from the Gravity UI Storybook
(`cd ../uikit && npm run start`) into `reference/` with `scripts/reference_shots.cjs`, and
`scripts/reference_styles.cjs` prints the computed CSS of any story for exact comparisons.

### Measuring typing performance

Run the editor and gallery benchmarks serially to compare median and p95 timings.

```bash
cargo test --workspace --locked typing -- --ignored --nocapture --test-threads=1
```

`gallery_typing` covers Text Input and Text Area at desktop and compact widths.
`typing_redraw` exercises a short value and two 10,000-line documents.
`typing_ime_queries` measures an edit followed by requests for the caret range
and preceding character. These tests use GPUI’s test window and exclude physical
keyboard and display latency.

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
`font_sans`/`font_mono`, and `mode`. The built-in modes are `Light`, `Dark`,
`LightHighContrast`, and `DarkHighContrast`. The gallery accepts `--theme system`, `light`,
`dark`, `light-hc`, or `dark-hc`.

## Components

See [`docs/PARITY.md`](docs/PARITY.md) for the component-by-component porting status, the Gravity
source each one mirrors, and documented deviations. The port covers the complete
`@gravity-ui/uikit` component set that makes sense on the desktop plus two extensions:

* **Inputs**: Button, Checkbox, Radio, RadioGroup, SegmentedRadioGroup, Switch, TextInput,
  TextArea, PasswordInput, NumberInput, PinInput, Slider, Select, ClipboardButton, FileDropZone,
  FilePreview.
* **Data display**: Card, Label (tag), Avatar, AvatarStack, User, UserLabel, DefinitionList, List,
  Table (extension), Toc, PlaceholderContainer.
* **Feedback**: Alert, Progress, Spin, Loader, Skeleton, HelpMark, Hotkey, ArrowToggle.
* **Navigation**: Tabs, Breadcrumbs, Pagination, Accordion, Disclosure, Stepper, Menu/DropdownMenu,
  ActionsPanel.
* **Overlays**: Popup, Popover, Tooltip, Modal, Dialog, Drawer, Sheet, Toaster, ColorPicker,
  Palette.
* **Utilities**: Link, Divider, ControlLabel, CopyToClipboard.
* **Foundations**: Text/typography scale, Icon (809 icons), design tokens, and all four built-in themes.

The TextInput family contains a real text-editing state machine (cursor, selection, clipboard, IME,
key bindings) so inputs behave like native desktop fields rather than rendered placeholders.

![Menu component](docs/screenshots/menu-light.png)

Status: `cargo test -p gravity-uikit` runs 150+ unit tests plus 60+ doctests; `scripts/verify.sh`
additionally checks formatting, docs and captures the full light/dark gallery matrix. Every
component's visuals were compared against the real Gravity UI Storybook (reference screenshots are
committed under `reference/`).

## Repository layout

```
crates/uikit     the library (theme, assets, typography, icons, components)
crates/gallery   showcase app + screenshot harness
assets/gravity   verbatim Gravity theme CSS (generator input)
assets/icons     @gravity-ui/icons SVGs (MIT)
assets/fonts     Inter faces (SIL OFL 1.1)
reference/       screenshots of the web components used as the visual baseline (+ comparisons)
docs/            parity table, architecture notes, screenshots
scripts/         theme generator, capture/reference tooling, verification
```

## License

The port itself is MIT-licensed (see [LICENSE](LICENSE)). Gravity UI, its icon set and fonts keep
their original licenses — see [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Gravity UI is a trademark of Yandex. This is an independent port and is not affiliated with or
endorsed by Yandex.
