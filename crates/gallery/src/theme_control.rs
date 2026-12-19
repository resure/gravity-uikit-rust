//! Gravity UIKit 8.3.0 Storybook preview controls with a native System theme option.

use gpui::{
    App, BoxShadow, FontWeight, IntoElement, PathBuilder, Rgba, SharedString, Subscription, Window,
    canvas, div, point, prelude::*, px, rgb, rgba,
};
use gravity_uikit::{
    ActiveTheme, Direction, DropdownMenu, Icon, IconName, MenuItem, MenuSize, PopupPlacement,
    Theme, ThemeMode, ThemeProvider, Tooltip, h_flex, theme::follow_system_appearance,
};

struct AppearanceOption {
    id: &'static str,
    title: &'static str,
    mode: Option<ThemeMode>,
    marker: &'static str,
}

const OPTIONS: [AppearanceOption; 5] = [
    AppearanceOption {
        id: "light",
        title: "Light",
        mode: Some(ThemeMode::Light),
        marker: "☼",
    },
    AppearanceOption {
        id: "dark",
        title: "Dark",
        mode: Some(ThemeMode::Dark),
        marker: "☾",
    },
    AppearanceOption {
        id: "light-hc",
        title: "Light (high contrast)",
        mode: Some(ThemeMode::LightHighContrast),
        marker: "☼",
    },
    AppearanceOption {
        id: "dark-hc",
        title: "Dark (high contrast)",
        mode: Some(ThemeMode::DarkHighContrast),
        marker: "☾",
    },
    AppearanceOption {
        id: "system",
        title: "System",
        mode: None,
        marker: "",
    },
];

type PreviewOption<T> = (T, &'static str, &'static str, IconName);

const DIRECTIONS: [PreviewOption<Direction>; 2] = [
    (Direction::Ltr, "ltr", "Left to Right", IconName::ArrowRight),
    (Direction::Rtl, "rtl", "Right to Left", IconName::ArrowLeft),
];

const PLATFORMS: [PreviewOption<bool>; 2] = [
    (false, "desktop", "Desktop", IconName::LayoutHeader),
    (true, "mobile", "Mobile", IconName::Smartphone),
];

struct StorybookPalette {
    text: Rgba,
    accent: Rgba,
    highlight: Rgba,
    panel: Rgba,
}

impl StorybookPalette {
    // The compiled Storybook manager colors come from its light/dark theme, outside the Gravity preview.
    fn for_mode(mode: ThemeMode) -> Self {
        if mode.is_dark() {
            Self {
                text: rgb(0xc9cccf),
                accent: rgb(0x479dff),
                highlight: rgba(0x2687f612),
                panel: rgb(0x1b1c1d),
            }
        } else {
            Self {
                text: rgb(0x2e3338),
                accent: rgb(0x0055b8),
                highlight: rgba(0x006deb12),
                panel: rgba(0xfffffff2),
            }
        }
    }
}

pub fn preference(id: &str) -> Option<ThemeMode> {
    OPTIONS
        .iter()
        .find(|option| option.id == id)
        .and_then(|option| option.mode)
}

pub fn direction(id: &str) -> Option<Direction> {
    preview_value(&DIRECTIONS, id)
}

pub fn platform(id: &str) -> Option<bool> {
    preview_value(&PLATFORMS, id)
}

pub(super) fn storybook_globals(mode: ThemeMode, direction: Direction, mobile: bool) -> String {
    let theme = OPTIONS
        .iter()
        .find(|option| option.mode == Some(mode))
        .unwrap()
        .id;
    let (_, direction, _, _) = DIRECTIONS
        .iter()
        .find(|(value, _, _, _)| *value == direction)
        .unwrap();
    let (_, platform, _, _) = PLATFORMS
        .iter()
        .find(|(value, _, _, _)| *value == mobile)
        .unwrap();
    format!("theme:{theme};direction:{direction};platform:{platform}")
}

fn preview_value<T: Copy>(choices: &[PreviewOption<T>], id: &str) -> Option<T> {
    choices
        .iter()
        .find(|(_, key, _, _)| *key == id)
        .map(|(value, _, _, _)| *value)
}

pub fn apply(
    preference: Option<ThemeMode>,
    window: &mut Window,
    cx: &mut App,
) -> Option<Subscription> {
    if let Some(mode) = preference {
        Theme::init(cx, mode);
        None
    } else {
        Some(follow_system_appearance(window, cx))
    }
}

pub fn control(
    preference: Option<ThemeMode>,
    compact: bool,
    on_change: impl Fn(Option<ThemeMode>, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let selected = OPTIONS
        .iter()
        .find(|option| option.mode == preference)
        .unwrap();
    let gallery_theme = cx.theme();
    let palette = StorybookPalette::for_mode(gallery_theme.mode);
    let trigger = toolbar_trigger(gallery_theme, &palette).child(
        h_flex()
            .w(px(14.0))
            .justify_center()
            .child(mirror(palette.accent)),
    );

    let rows = OPTIONS.iter().map(|option| {
        let selected = option.mode == preference;
        let color = if selected {
            palette.accent
        } else {
            palette.text
        };
        MenuItem::new(option.id, option.title).content(
            toolbar_choice(color, selected)
                .justify_between()
                .child(option.title)
                .child(
                    div()
                        .when(option.marker == "☼", |sun| sun.text_size(px(16.0)))
                        .child(option.marker),
                ),
        )
    });
    ThemeProvider::new(toolbar_theme(gallery_theme.mode, &palette))
        .id("gallery-theme-toolbar")
        .flex_shrink_0()
        .bg(rgba(0x00000000))
        .child(
            toolbar_dropdown("gallery-theme", "Theme", selected.title, compact, trigger)
                .selected(Some(selected.id.into()))
                .items(rows)
                .on_select(move |id: SharedString, window, cx| {
                    on_change(self::preference(&id), window, cx);
                }),
        )
}

pub fn direction_control(
    selected: Direction,
    compact: bool,
    on_change: impl Fn(Direction, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    preview_control(
        "gallery-direction",
        "Direction",
        &DIRECTIONS,
        selected,
        compact,
        on_change,
        cx,
    )
}

pub fn platform_control(
    mobile: bool,
    compact: bool,
    on_change: impl Fn(bool, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    preview_control(
        "gallery-platform",
        "Platform",
        &PLATFORMS,
        mobile,
        compact,
        on_change,
        cx,
    )
}

fn preview_control<T: Copy + PartialEq + 'static>(
    name: &'static str,
    kind: &'static str,
    choices: &'static [PreviewOption<T>],
    selected: T,
    compact: bool,
    on_change: impl Fn(T, &mut Window, &mut App) + 'static,
    cx: &App,
) -> impl IntoElement {
    let (_, id, title, icon) = *choices
        .iter()
        .find(|(value, _, _, _)| *value == selected)
        .unwrap();
    let gallery_theme = cx.theme();
    let palette = StorybookPalette::for_mode(gallery_theme.mode);
    let trigger = toolbar_trigger(gallery_theme, &palette)
        .child(Icon::new(icon).size(px(14.0)).color(palette.accent));

    let rows = choices.iter().map(|&(value, key, title, icon)| {
        let active = value == selected;
        let color = if active { palette.accent } else { palette.text };
        MenuItem::new(key, title).content(
            toolbar_choice(color, active)
                .child(Icon::new(icon).size(px(14.0)).color(color))
                .child(title),
        )
    });
    ThemeProvider::new(toolbar_theme(gallery_theme.mode, &palette))
        .id(format!("{name}-toolbar"))
        .flex_shrink_0()
        .bg(rgba(0x00000000))
        .child(
            toolbar_dropdown(name, kind, title, compact, trigger)
                .selected(Some(id.into()))
                .items(rows)
                .on_select(move |key: SharedString, window, cx| {
                    if let Some(value) = preview_value(choices, &key) {
                        on_change(value, window, cx);
                    }
                }),
        )
}

fn toolbar_dropdown(
    id: &'static str,
    kind: &'static str,
    title: &'static str,
    compact: bool,
    trigger: gpui::Div,
) -> DropdownMenu {
    let label = SharedString::from(format!("{kind} · {title}"));
    let trigger = if compact {
        Tooltip::new(label.clone())
            .trigger(format!("{id}-tooltip"), trigger)
            .placement(PopupPlacement::Left)
            .into_any_element()
    } else {
        trigger.child(title).into_any_element()
    };
    DropdownMenu::new(id)
        .trigger_label(label)
        .trigger(trigger)
        .size(MenuSize::S)
        .placement(PopupPlacement::BottomStart)
        .offset(point(px(0.0), px(4.0)))
        .width(px(180.0))
        .trigger_outline(px(4.0))
}

fn toolbar_choice(color: Rgba, selected: bool) -> gpui::Div {
    h_flex()
        .h(px(26.0))
        .px(px(1.0))
        .gap(px(8.0))
        .items_center()
        .text_size(px(12.0))
        .text_color(color)
        .when(selected, |row| row.font_weight(FontWeight::BOLD))
}

fn toolbar_trigger(theme: &Theme, palette: &StorybookPalette) -> gpui::Div {
    h_flex()
        .h(px(28.0))
        .px(px(7.0))
        .gap(px(6.0))
        .items_center()
        .rounded(px(4.0))
        .cursor_pointer()
        .bg(theme.color.base_background.blend(palette.highlight))
        .text_color(palette.accent)
        .text_size(px(12.0))
        .line_height(px(12.0))
        .font_weight(FontWeight::BOLD)
        .whitespace_nowrap()
}

pub(super) fn sidebar_theme(mode: ThemeMode) -> Theme {
    let dark = mode.is_dark();
    let palette = StorybookPalette::for_mode(mode);
    let mut theme = if dark { Theme::dark() } else { Theme::light() };
    if cfg!(target_os = "macos") {
        theme.font_sans = "Helvetica Neue";
    }
    theme.typography.header_2.font_size = px(26.0);
    theme.typography.header_2.line_height = px(32.0);
    theme.typography.header_2.font_weight = FontWeight::SEMIBOLD;
    theme.typography.body_2.font_size = px(14.0);
    theme.color.text_primary = palette.text;
    theme.color.text_secondary = rgb(if dark { 0x95999d } else { 0x5c6570 });
    theme.color.text_hint = theme.color.text_secondary;
    theme.color.base_generic_ultralight = rgb(if dark { 0x1b1c1d } else { 0xf6f9fc });
    theme.color.line_generic = rgb(if dark { 0x323334 } else { 0xd9e5f2 });
    theme.color.base_selection = rgb(if dark { 0x006dea } else { 0x006deb });
    theme.color.base_simple_hover = palette.highlight;
    theme.color.text_misc = rgb(if dark { 0xff4785 } else { 0x2a0481 });
    theme.color.text_warning_heavy = rgb(if dark { 0xffae00 } else { 0xff8300 });
    theme.color.text_link = rgb(0x37d5d3);
    theme.color.base_info_heavy = rgb(if dark { 0x479dff } else { 0x006deb });
    theme
}

pub(super) fn toolbar_icon(icon: IconName, mode: ThemeMode) -> Icon {
    let color = if mode.is_dark() { 0x95999d } else { 0x5c6570 };
    Icon::new(icon).size(px(14.0)).color(rgb(color))
}

pub(super) fn search_colors(mode: ThemeMode) -> (Rgba, Rgba, Rgba) {
    let (match_color, selected) = if mode.is_dark() {
        (rgb(0x479dff), rgb(0x233952))
    } else {
        (rgb(0x006deb), rgb(0xdbecff))
    };
    let hovered = Rgba {
        a: 0.07,
        ..match_color
    };
    (match_color, selected, hovered)
}

fn toolbar_theme(mode: ThemeMode, palette: &StorybookPalette) -> Theme {
    let mut theme = if mode.is_dark() {
        Theme::dark()
    } else {
        Theme::light()
    };
    theme.color.base_float = palette.panel;
    theme.color.base_selection = rgba(0x00000000);
    theme.color.base_selection_hover = palette.highlight;
    theme.shadows.popup = vec![BoxShadow {
        inset: false,
        color: rgba(0x00000029).into(),
        offset: point(px(0.0), px(3.0)),
        blur_radius: px(8.0),
        spread_radius: px(0.0),
    }];
    if cfg!(target_os = "macos") {
        theme.font_sans = "Helvetica Neue";
    }
    theme
}

fn mirror(color: Rgba) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let mut path = PathBuilder::fill();
            path.move_to(point(bounds.left(), bounds.top()));
            path.line_to(point(bounds.right(), bounds.top()));
            path.line_to(point(bounds.left(), bounds.bottom()));
            path.close();
            if let Ok(path) = path.build() {
                window.paint_path(path, color);
            }
        },
    )
    .size(px(12.0))
    .flex_shrink_0()
    .border_1()
    .border_color(color)
    .rounded(px(0.5))
}

#[cfg(test)]
#[test]
fn sidebar_follows_the_storybook_manager_across_preview_modes() {
    for (standard, contrast, background, selection) in [
        (
            ThemeMode::Light,
            ThemeMode::LightHighContrast,
            0xf6f9fc,
            0x006deb,
        ),
        (
            ThemeMode::Dark,
            ThemeMode::DarkHighContrast,
            0x1b1c1d,
            0x006dea,
        ),
    ] {
        let sidebar = sidebar_theme(standard);
        assert_eq!(sidebar, sidebar_theme(contrast));
        assert_eq!(sidebar.color.base_generic_ultralight, rgb(background));
        assert_eq!(sidebar.color.base_selection, rgb(selection));
        assert_ne!(
            sidebar.color.base_selection,
            Theme::mode(contrast).color.base_selection
        );
    }
}

#[gpui::test]
fn toolbar_choices_announce_the_current_value_and_keyboard_changes(cx: &mut gpui::TestAppContext) {
    struct Toolbar(bool, Option<ThemeMode>);
    impl gpui::Render for Toolbar {
        fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
            let change = cx.listener(|this, mode: &Option<ThemeMode>, _, cx| {
                this.1 = *mode;
                cx.notify();
            });
            h_flex()
                .child(control(
                    self.1,
                    self.0,
                    move |mode, window, cx| change(&mode, window, cx),
                    cx,
                ))
                .child(direction_control(Direction::Rtl, self.0, |_, _, _| {}, cx))
                .child(platform_control(true, self.0, |_, _, _| {}, cx))
        }
    }
    cx.update(gravity_uikit::init);
    cx.update(|cx| {
        gravity_uikit::set_motion_preference(cx, gravity_uikit::MotionPreference::Reduced)
    });
    for compact in [true, false] {
        let (_, cx) = cx.add_window_view(|_, _| Toolbar(compact, None));
        cx.simulate_accessibility_activation();
        let tree = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, _| window.debug_a11y_tree_json())
                .unwrap()
        };
        let start = tree(cx);
        for name in [
            "Theme · System",
            "Direction · Right to Left",
            "Platform · Mobile",
        ] {
            assert!(start.contains(&format!(r#""label": "{name}""#)), "{name}");
        }
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("down");
        assert!(tree(cx).contains(r#""expanded": true"#));
        cx.simulate_keystrokes("home down enter");
        let after = tree(cx);
        assert!(after.contains(r#""label": "Theme · Dark""#), "{after}");
        assert!(!after.contains(r#""expanded": true"#));
    }
}
