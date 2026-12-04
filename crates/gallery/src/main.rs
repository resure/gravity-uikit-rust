//! Gravity UI for GPUI — component gallery / live playground.
//!
//! ```text
//! cargo run -p gravity-uikit-gallery
//! cargo run -p gravity-uikit-gallery -- --section button --theme dark
//! cargo run -p gravity-uikit-gallery -- --section alert --theme light --bare --size 900x700
//! cargo run -p gravity-uikit-gallery -- --list
//! ```
//!
//! The CLI makes the gallery usable as a visual-regression harness: `scripts/capture.sh` starts
//! the binary with a unique window title, finds the window, and screenshots it.

mod sections;

use gpui::{
    App, Application, Bounds, Context, TitlebarOptions, Window, WindowBackgroundAppearance,
    WindowBounds, WindowOptions, div, prelude::*, px, size,
};

use gravity_uikit::prelude::*;
use gravity_uikit::theme;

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
            width: 1200.0,
            height: 820.0,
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
                            options.width = width.parse().unwrap_or(1200.0);
                            options.height = height.parse().unwrap_or(820.0);
                        }
                    }
                }
                "--title" => {
                    if let Some(value) = args.next() {
                        options.title = value;
                    }
                }
                "--bare" => options.bare = true,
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
}

impl Gallery {
    fn new(options: Options) -> Self {
        Self { options }
    }

    fn header(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let mode = theme.mode;
        let title = match self.options.section.as_deref() {
            Some(id) => sections::all()
                .into_iter()
                .find(|section| section.id == id)
                .map(|section| format!("{} — Gravity UI for GPUI", section.title))
                .unwrap_or_else(|| "Gravity UI for GPUI".to_string()),
            None => "Gravity UI for GPUI".to_string(),
        };
        h_flex()
            .items_center()
            .justify_between()
            .px(px(24.0))
            .py(px(14.0))
            .border_b_1()
            .border_color(theme.color.line_generic)
            .bg(theme.color.base_background)
            .child(
                v_flex()
                    .gap(px(2.0))
                    .child(Text::new(title).variant(TextVariant::Header1))
                    .child(
                        Text::new(format!(
                            "@gravity-ui/uikit {} · {} theme",
                            gravity_uikit::GRAVITY_UI_VERSION,
                            if mode.is_dark() { "dark" } else { "light" }
                        ))
                        .color(TextColor::Secondary)
                        .variant(TextVariant::Body1),
                    ),
            )
            .child(
                h_flex()
                    .gap(px(8.0))
                    .child(
                        Button::new("light")
                            .label("Light")
                            .size(ButtonSize::S)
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
                        Button::new("dark")
                            .label("Dark")
                            .size(ButtonSize::S)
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
}

fn section_block(
    section: &sections::SectionInfo,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let theme = cx.theme();
    v_flex()
        .gap(px(16.0))
        .px(px(24.0))
        .py(px(20.0))
        .border_b_1()
        .border_color(theme.color.line_generic)
        .child(
            v_flex()
                .gap(px(4.0))
                .child(Text::new(section.title).variant(TextVariant::Header1))
                .child(
                    Text::new(section.description)
                        .color(TextColor::Secondary)
                        .variant(TextVariant::Body1),
                ),
        )
        .child((section.build)(window, cx))
}

impl Render for Gallery {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        window.set_background_appearance(WindowBackgroundAppearance::Opaque);
        let all_sections = sections::all();
        let selected: Vec<sections::SectionInfo> = match self.options.section.as_deref() {
            Some(id) => all_sections
                .into_iter()
                .filter(|section| section.id == id)
                .collect(),
            None => all_sections,
        };
        if selected.is_empty() {
            eprintln!("unknown section: {:?}", self.options.section);
            std::process::exit(2);
        }

        let mut content = v_flex()
            .id("gallery-scroll")
            .flex_1()
            .overflow_y_scroll();
        if !self.options.bare {
            content = content.child(self.header(cx));
        }
        for section in &selected {
            content = content.child(section_block(section, window, cx));
        }
        content = content.child(div().h(px(24.0)));

        v_flex()
            .size_full()
            .bg(theme.color.base_background)
            .text_color(theme.color.text_primary)
            .font_family(theme.font_sans)
            .text_size(theme.typography.body_1.font_size)
            .line_height(theme.typography.body_1.line_height)
            .child(content)
    }
}

fn main() {
    let options = Options::parse();
    let width = options.width;
    let height = options.height;
    let title = options.title.clone();
    let forced_theme = options.theme;
    let application = Application::new().with_assets(gravity_uikit::Assets);
    application.run(move |cx: &mut App| {
        gravity_uikit::init_with_mode(cx, forced_theme.unwrap_or(ThemeMode::Light));
        if std::env::var_os("GRAVITY_DEBUG_FONTS").is_some() {
            let names = cx.text_system().all_font_names();
            eprintln!(
                "fonts matching Inter: {:?}",
                names.iter().filter(|name| name.contains("Inter")).collect::<Vec<_>>()
            );
            for weight in [400.0f32, 500.0, 600.0, 700.0] {
                let mut font = gpui::font("Inter");
                font.weight = gpui::FontWeight(weight);
                let id = cx.text_system().resolve_font(&font);
                eprintln!("weight {weight} -> {:?}", cx.text_system().get_font_for_id(id));
            }
        }

        let bounds = Bounds::centered(None, size(px(width), px(height)), cx);
        let window_options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            window_min_size: Some(size(px(480.0), px(320.0))),
            window_background: WindowBackgroundAppearance::Opaque,
            titlebar: Some(TitlebarOptions {
                title: Some(title.clone().into()),
                ..Default::default()
            }),
            ..Default::default()
        };
        cx.open_window(window_options, move |window, cx| {
            match forced_theme {
                Some(mode) => Theme::init(cx, mode),
                None => {
                    // Follow the OS appearance until the user picks a mode in the header.
                    let mode = ThemeMode::for_window(window);
                    Theme::init(cx, mode);
                    let subscription = theme::follow_system_appearance(window, cx);
                    std::mem::forget(subscription);
                }
            }
            cx.new(|_cx| Gallery::new(options))
        })
        .expect("failed to open the gallery window");
        cx.activate(true);
    });
}
