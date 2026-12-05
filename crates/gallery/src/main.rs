//! Gravity UI for GPUI — component gallery / live playground.
//!
//! ```text
//! cargo run -p gravity-uikit-gallery
//! cargo run -p gravity-uikit-gallery -- --section button --theme dark
//! cargo run -p gravity-uikit-gallery -- --section alert --theme light --bare --size 900x700
//! cargo run -p gravity-uikit-gallery -- --list
//! ```
//!
//! With no `--section` the gallery shows a sidebar with every section (grouped like the Gravity
//! Storybook) and renders the selected one. `--section` renders a single section, optionally
//! `--bare` (no headers), which is what `scripts/capture.sh` uses for visual regression shots.

mod sections;

use gpui::{
    App, Application, Bounds, Context, ElementId, MouseButton, TitlebarOptions, Window,
    WindowBackgroundAppearance, WindowBounds, WindowOptions, div, point, prelude::*, px, size,
};

use gravity_uikit::prelude::*;
use gravity_uikit::{Button, ButtonSize, ButtonView, Theme};

/// Whether this launch should stay out of the user's way: windows open without taking focus and
/// the app never activates itself.
///
/// `GRAVITY_NO_FOCUS=1` (used by every capture/dev script) or `--no-focus` makes the gallery
/// render and remain scriptable while you keep working in another app. `GRAVITY_NO_FOCUS=0`
/// forces the normal foreground behaviour.
fn launches_in_background() -> bool {
    if std::env::var("GRAVITY_FOCUS").map(|value| value != "0").unwrap_or(false) {
        return false;
    }
    if std::env::var("GRAVITY_NO_FOCUS")
        .map(|value| value != "0")
        .unwrap_or(false)
        || std::env::var_os("GN_NO_FOCUS").is_some_and(|value| value != "0")
        || std::env::var_os("GRAVITY_BACKGROUND").is_some()
    {
        return true;
    }
    // Development launches should not yank focus; release builds behave like a normal app.
    cfg!(debug_assertions)
}

/// Switch the macOS application activation policy.
///
/// A `Regular` app is activated whenever one of its windows is ordered front, even when the
/// window is created with `focus: false` — scripted launches would steal focus. In background
/// mode the app runs as an `Accessory`: its windows still render and can be captured, but the
/// previously frontmost application keeps focus.
#[cfg(target_os = "macos")]
fn set_activation_policy(background: bool) {
    use cocoa::appkit::{NSApplication, NSApplicationActivationPolicy};
    use cocoa::base::nil;
    unsafe {
        let app = NSApplication::sharedApplication(nil);
        let policy = if background {
            NSApplicationActivationPolicy::NSApplicationActivationPolicyAccessory
        } else {
            NSApplicationActivationPolicy::NSApplicationActivationPolicyRegular
        };
        app.setActivationPolicy_(policy);
    }
}

#[cfg(not(target_os = "macos"))]
fn set_activation_policy(_background: bool) {}

#[derive(Clone, Debug, Default)]
struct Options {
    section: Option<String>,
    theme: Option<ThemeMode>,
    width: f32,
    height: f32,
    title: String,
    bare: bool,
}

impl Options {
    fn parse() -> Self {
        let mut options = Self {
            width: 1280.0,
            height: 860.0,
            title: "Gravity UI Gallery".to_string(),
            ..Default::default()
        };
        let mut args = std::env::args().skip(1);
        while let Some(arg) = args.next() {
            match arg.as_str() {
                "--section" => options.section = args.next(),
                "--theme" => {
                    options.theme = match args.next().as_deref() {
                        Some("dark") => Some(ThemeMode::Dark),
                        Some("light") => Some(ThemeMode::Light),
                        _ => None,
                    }
                }
                "--size" => {
                    if let Some(value) = args.next() {
                        if let Some((width, height)) = value.split_once('x') {
                            options.width = width.parse().unwrap_or(1280.0);
                            options.height = height.parse().unwrap_or(860.0);
                        }
                    }
                }
                "--title" => {
                    if let Some(value) = args.next() {
                        options.title = value;
                    }
                }
                "--bare" => options.bare = true,
                "--no-focus" => {
                    // SAFETY: single-threaded argument parsing, before any other thread exists.
                    unsafe { std::env::set_var("GRAVITY_NO_FOCUS", "1") };
                }
                "--focus" => {
                    // SAFETY: single-threaded argument parsing, before any other thread exists.
                    unsafe { std::env::set_var("GRAVITY_FOCUS", "1") };
                }
                "--list" => {
                    for section in sections::all() {
                        println!("{}", section.id);
                    }
                    std::process::exit(0);
                }
                other => eprintln!("unknown argument: {other}"),
            }
        }
        options
    }
}

struct Gallery {
    options: Options,
    /// Currently selected section id when browsing (no `--section`).
    selected: &'static str,
}

impl Gallery {
    fn new(options: Options) -> Self {
        Self {
            selected: "overview",
            options,
        }
    }

    /// A custom-drawn titlebar (the native one is transparent): draggable, themed, with the
    /// window title on the left after the traffic lights and the theme switch on the right.
    fn titlebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let mode = theme.mode;
        h_flex()
            .id("gallery-titlebar")
            .h(px(44.0))
            .w_full()
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .pl(px(84.0))
            .pr(px(16.0))
            .bg(theme.color.base_background)
            .on_mouse_down(MouseButton::Left, |event, window, _cx| {
                if event.click_count == 2 {
                    window.titlebar_double_click();
                } else {
                    window.start_window_move();
                }
            })
            .child(
                Text::new("Gravity UI for GPUI")
                    .variant(TextVariant::Body1)
                    .color(TextColor::Secondary),
            )
            .child(
                h_flex()
                    .gap(px(8.0))
                    .child(
                        Button::new("theme-light-top")
                            .label("Light")
                            .size(ButtonSize::S)
                            .view(ButtonView::Flat)
                            .selected(mode.is_light())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.options.theme = Some(ThemeMode::Light);
                                Theme::init(cx, ThemeMode::Light);
                                window.set_background_appearance(
                                    WindowBackgroundAppearance::Opaque,
                                );
                                cx.refresh_windows();
                            })),
                    )
                    .child(
                        Button::new("theme-dark-top")
                            .label("Dark")
                            .size(ButtonSize::S)
                            .view(ButtonView::Flat)
                            .selected(mode.is_dark())
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.options.theme = Some(ThemeMode::Dark);
                                Theme::init(cx, ThemeMode::Dark);
                                window.set_background_appearance(
                                    WindowBackgroundAppearance::Opaque,
                                );
                                cx.refresh_windows();
                            })),
                    ),
            )
    }

    fn select(&mut self, id: &'static str, window: &mut Window, cx: &mut Context<Self>) {
        self.selected = id;
        window.refresh();
        cx.notify();
    }

    fn sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let mut groups: Vec<(&'static str, Vec<sections::SectionInfo>)> = Vec::new();
        for section in sections::all() {
            match groups.iter_mut().find(|(group, _)| *group == section.group) {
                Some((_, list)) => list.push(section),
                None => groups.push((section.group, vec![section])),
            }
        }

        let mut sidebar = v_flex()
            .id("gallery-sidebar")
            .w(px(240.0))
            .h_full()
            .flex_shrink_0()
            .gap(px(2.0))
            .px(px(12.0))
            .py(px(16.0))
            .overflow_y_scroll()
            .border_r_1()
            .border_color(theme.color.line_generic)
            .bg(theme.color.base_background);

        for (group, items) in groups {
            sidebar = sidebar.child(
                div()
                    .px(px(12.0))
                    .pt(px(14.0))
                    .pb(px(6.0))
                    .child(
                        Text::new(group.to_uppercase())
                            .variant(TextVariant::Caption2)
                            .color(TextColor::Hint)
                            .weight(gpui::FontWeight::SEMIBOLD),
                    ),
            );
            for item in items {
                let active = item.id == self.selected;
                let is_active = active;
                sidebar = sidebar.child(
                    div()
                        .id(ElementId::Name(item.id.into()))
                        .h(px(32.0))
                        .w_full()
                        .px(px(12.0))
                        .flex()
                        .items_center()
                        .rounded(theme.radius.m)
                        .cursor_pointer()
                        .when(is_active, |element| element.bg(theme.color.base_selection))
                        .text_color(if is_active {
                            theme.color.text_brand_heavy
                        } else {
                            theme.color.text_primary
                        })
                        .text_size(theme.typography.body_1.font_size)
                        .when(!is_active, |element| {
                            element.hover(|style| style.bg(theme.color.base_simple_hover))
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.select(item.id, window, cx);
                        }))
                        .child(Text::new(item.title).variant(TextVariant::Body1).color(
                            if is_active {
                                TextColor::Brand
                            } else {
                                TextColor::Primary
                            },
                        )),
                );
            }
        }
        sidebar
    }

    fn header(&self, section: Option<&sections::SectionInfo>, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let title = section
            .map(|section| section.title.to_string())
            .unwrap_or_else(|| "Gravity UI for GPUI".to_string());
        let subtitle = section
            .map(|section| section.description.to_string())
            .unwrap_or_else(|| {
                format!(
                    "A native Rust/GPUI port of @gravity-ui/uikit {}",
                    gravity_uikit::GRAVITY_UI_VERSION
                )
            });
        h_flex()
            .items_center()
            .justify_between()
            .px(px(28.0))
            .py(px(18.0))
            .border_b_1()
            .border_color(theme.color.line_generic)
            .bg(theme.color.base_background)
            .child(
                v_flex()
                    .gap(px(2.0))
                    .child(Text::new(title).variant(TextVariant::Header2))
                    .child(
                        Text::new(subtitle)
                            .color(TextColor::Secondary)
                            .variant(TextVariant::Body1),
                    ),
            )
    }
}

fn section_block(section: &sections::SectionInfo, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let theme = cx.theme();
    v_flex()
        .gap(px(16.0))
        .px(px(28.0))
        .py(px(20.0))
        .child((section.build)(window, cx))
        .child(
            div()
                .pt(px(8.0))
                .child(
                    Text::new(format!(
                        "Gravity UI {} · section \"{}\" · both themes supported",
                        gravity_uikit::GRAVITY_UI_VERSION,
                        section.id
                    ))
                    .variant(TextVariant::Caption2)
                    .color(TextColor::Hint),
                ),
        )
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        window.set_background_appearance(WindowBackgroundAppearance::Opaque);
        let all_sections = sections::all();

        // Capture / single-section mode: render one section, optionally without chrome.
        if let Some(id) = self.options.section.as_deref() {
            let section = all_sections
                .iter()
                .find(|section| section.id == id)
                .unwrap_or_else(|| {
                    eprintln!("unknown section: {id:?}");
                    std::process::exit(2)
                });
            let mut content = v_flex()
                .id("gallery-scroll")
                .flex_1()
                .overflow_y_scroll();
            if !self.options.bare {
                content = content.child(self.header(Some(section), cx));
            }
            content = content.child(section_block(section, window, cx));
            return v_flex()
                .size_full()
                .bg(theme.color.base_background)
                .text_color(theme.color.text_primary)
                .font_family(theme.font_sans)
                .text_size(theme.typography.body_1.font_size)
                .line_height(theme.typography.body_1.line_height)
                .child(self.titlebar(cx))
                .child(content);
        }

        // Browse mode: sidebar + selected section.
        let selected = all_sections
            .iter()
            .find(|section| section.id == self.selected)
            .or_else(|| all_sections.first());
        let mut content = v_flex()
            .id("gallery-scroll")
            .flex_1()
            .min_w_0()
            .overflow_y_scroll();
        if let Some(section) = selected {
            content = content.child(section_block(section, window, cx));
        }

        v_flex()
            .size_full()
            .bg(theme.color.base_background)
            .text_color(theme.color.text_primary)
            .font_family(theme.font_sans)
            .text_size(theme.typography.body_1.font_size)
            .line_height(theme.typography.body_1.line_height)
            .child(self.titlebar(cx))
            .child(self.header(selected, cx))
            .child(h_flex().flex_1().min_h_0().child(self.sidebar(cx)).child(content))
    }
}

fn main() {
    let options = Options::parse();
    let width = options.width;
    let height = options.height;
    let title = options.title.clone();
    let forced_theme = options.theme;
    let single_section = options.section.is_some();
    let background = launches_in_background();
    let application = Application::new().with_assets(gravity_uikit::Assets);
    application.run(move |cx: &mut App| {
        // Must happen before the first window is ordered front.
        set_activation_policy(background);
        gravity_uikit::init_with_mode(cx, forced_theme.unwrap_or(ThemeMode::Light));

        let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
        let window_options = WindowOptions {
            focus: !background,
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(520.0), px(360.0))),
            window_background: WindowBackgroundAppearance::Opaque,
            titlebar: Some(TitlebarOptions {
                title: Some(title.clone().into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(14.0), px(14.0))),
            }),
            ..Default::default()
        };
        let foreground = !background;
        cx.open_window(window_options, move |window, cx| {
            if foreground {
                window.activate_window();
            }
            match forced_theme {
                Some(mode) => Theme::init(cx, mode),
                None => {
                    // Start from the OS appearance; the in-app switch overrides it.
                    Theme::init(cx, ThemeMode::for_window(window));
                }
            }
            let mut gallery = Gallery::new(options);
            if single_section {
                // In capture mode the CLI picks the section; keep the browse default sane.
                gallery.selected = "overview";
            }
            cx.new(|_cx| gallery)
        })
        .expect("failed to open the gallery window");
        if !background {
            cx.activate(true);
        }
    });
}
