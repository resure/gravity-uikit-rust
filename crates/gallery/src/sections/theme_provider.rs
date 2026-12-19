use gpui::{
    App, Context, IntoElement, Pixels, Render, ScrollHandle, SharedString, TextAlign, TextRun,
    Window, canvas, div, font, point, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::styling::{keyboard_focus_ring, keyboard_focus_visible, keyed_focus_handle};
use gravity_uikit::theme::{ThemeProvider, spacing};
use gravity_uikit::{
    Dialog, Popup, PopupPlacement, Progress, ScrollAxes, ScrollContainerState, Select,
    SelectOption, Switch, Tooltip, scroll_horizontal_on_key,
};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[ExampleInfo {
    id: "scoped",
    title: "Scoped",
}];

const SCOPES: [(&str, &str, Option<ThemeMode>, bool, bool); 8] = [
    (
        "light",
        "Inside scoped theme provider (light)",
        Some(ThemeMode::Light),
        true,
        false,
    ),
    (
        "dark",
        "Inside scoped theme provider (dark)",
        Some(ThemeMode::Dark),
        false,
        false,
    ),
    (
        "light-hc",
        "Inside scoped theme provider (light-hc)",
        Some(ThemeMode::LightHighContrast),
        false,
        false,
    ),
    (
        "dark-hc",
        "Inside scoped theme provider (dark-hc)",
        Some(ThemeMode::DarkHighContrast),
        true,
        false,
    ),
    ("en", "Inside language provider (en)", None, false, false),
    ("ru", "Inside language provider (ru)", None, false, true),
    (
        "fallback-en",
        "Inside language provider (fallback - en)",
        None,
        false,
        false,
    ),
    (
        "fallback-ru",
        "Inside language provider (fallback - ru)",
        None,
        false,
        true,
    ),
];

#[derive(Default)]
struct ScopedStory {
    open: Option<usize>,
    scroll: ScrollHandle,
    scrollbar: ScrollContainerState,
}

fn scoped_trigger_width(label: SharedString, theme: &Theme, window: &Window) -> Pixels {
    let metrics = TextVariant::Body1.metrics(theme);
    let mut font = font(theme.font_family(metrics.font_family));
    font.weight = metrics.font_weight;
    let run = TextRun {
        len: label.len(),
        font,
        color: theme.color.text_primary.into(),
        background_color: None,
        underline: None,
        strikethrough: None,
    };
    window
        .text_system()
        .shape_line(label, metrics.font_size, &[run], None)
        .width
        .ceil()
        + ButtonSize::M.padding() * 2
}

fn reveal_scoped_trigger(scroll: ScrollHandle) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let viewport = scroll.bounds();
            let delta = (viewport.left() + spacing::X1 - bounds.left()).max(Pixels::ZERO)
                + (viewport.right() - spacing::X1 - bounds.right()).min(Pixels::ZERO);
            let offset = scroll.offset();
            let x = (offset.x + delta).clamp(-scroll.max_offset().x, Pixels::ZERO);
            if x != offset.x {
                let scroll = scroll.clone();
                window.defer(cx, move |window, _| {
                    scroll.set_offset(point(x, offset.y));
                    window.refresh();
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

impl Render for ScopedStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let inherited_direction = gravity_uikit::theme::direction(cx);
        let inherited_theme = cx.theme().clone();
        let gutter = px(10.0);
        let mut widths = [Pixels::ZERO; 3];
        let heading_variant = if gravity_uikit::theme::is_mobile(cx) {
            TextVariant::Header1
        } else {
            TextVariant::Subheader3
        };
        let cards = SCOPES
            .into_iter()
            .enumerate()
            .map(|(index, (id, label, mode, rtl, russian))| {
                let theme = mode.map_or_else(|| inherited_theme.clone(), Theme::mode);
                let border = inherited_theme.color.private_red_550_solid;
                let direction = if rtl {
                    Direction::Rtl
                } else {
                    inherited_direction
                };
                let direction_label = if russian {
                    "текущее направление"
                } else {
                    "current direction"
                };
                let direction_name = if direction.is_rtl() { "rtl" } else { "ltr" };
                let button_label: SharedString =
                    format!("{direction_label}: {direction_name}").into();
                let column = index % widths.len();
                widths[column] = widths[column].max(
                    scoped_trigger_width(button_label.clone(), &theme, window)
                        + (gutter + px(1.0)) * 2,
                );
                let state = window.use_keyed_state(
                    SharedString::from(format!("scoped-story-{id}-trigger")),
                    cx,
                    |_, cx| (cx.focus_handle(), false),
                );
                let focus = state.read(cx).0.clone();
                let focused = keyboard_focus_visible(&focus, window, cx);
                let reveal = state.update(cx, |state, _| {
                    let previous = std::mem::replace(&mut state.1, focused);
                    focused && !previous
                });
                let tooltip = if russian {
                    "подсказка"
                } else {
                    "tooltip"
                };
                let (heading, body, options) = if russian {
                    ("Заголовок диалога", "Тело диалога", ["Один", "Два", "Три"])
                } else {
                    ("Dialog Header", "Dialog Body", ["One", "Two", "Three"])
                };
                let close = cx.weak_entity();
                ThemeProvider::new(theme)
                    .id(format!("scoped-story-{id}"))
                    .direction(direction)
                    .w_full()
                    .h(px(300.0))
                    .min_w_0()
                    .border_1()
                    .border_color(border)
                    .border_dashed()
                    .p(gutter)
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(gutter)
                    .child(Text::new(label).align(if direction.is_rtl() {
                        TextAlign::Right
                    } else {
                        TextAlign::Left
                    }))
                    .child(
                        div()
                            .relative()
                            .child(
                                Tooltip::new(tooltip).trigger(
                                    "scoped-story-tooltip",
                                    Button::new("scoped-story-open")
                                        .label(button_label)
                                        .with_focus_handle(focus)
                                        .on_click(cx.listener(move |story, _, _, cx| {
                                            story.open = Some(index);
                                            cx.notify();
                                        })),
                                ),
                            )
                            .when(reveal, |trigger| {
                                trigger.child(reveal_scoped_trigger(self.scroll.clone()))
                            }),
                    )
                    .child(
                        Dialog::new(format!("scoped-story-dialog-{id}"))
                            .header(Text::new(heading).variant(heading_variant).nowrap())
                            .width(px(if russian { 252.0 } else { 206.0 }))
                            .open(self.open == Some(index))
                            .close_button(true)
                            .on_close(move |_, cx| {
                                let _ = close.update(cx, |story, cx| {
                                    story.open = None;
                                    cx.notify();
                                });
                            })
                            .body(
                                h_flex()
                                    .items_center()
                                    .when(direction.is_rtl(), |row| row.flex_row_reverse())
                                    .child(Text::new(body))
                                    .child(
                                        Select::new("scoped-story-options")
                                            .default_value([] as [&str; 0])
                                            .options(
                                                ["one", "two", "three"]
                                                    .into_iter()
                                                    .zip(options)
                                                    .map(|(value, label)| {
                                                        SelectOption::new(value, label)
                                                    }),
                                            ),
                                    ),
                            ),
                    )
            })
            .collect::<Vec<_>>();
        let minimum_width = widths
            .into_iter()
            .fold(gutter * 2, |total, width| total + width);
        let tracks = widths
            .map(|width| {
                GridTrack::MinMax(GridTrackBreadth::Fixed(width), GridTrackMax::Fraction(1.0))
            })
            .to_vec();
        let viewport = h_flex()
            .id("scoped-story-scroll")
            .relative()
            .w_full()
            .min_w_0()
            .child(
                Grid::new()
                    .column_tracks(tracks)
                    .row_tracks(vec![GridTrack::Fixed(px(300.0)); 3])
                    .gap(gutter)
                    .w_full()
                    .min_w(minimum_width)
                    .flex_shrink_0()
                    .children(cards),
            );
        self.scrollbar
            .wrap_with_direction(
                viewport,
                &self.scroll,
                ScrollAxes::Horizontal,
                inherited_direction,
                &inherited_theme,
            )
            .when(self.scroll.max_offset().x > Pixels::ZERO, |region| {
                let (focus, _) = keyed_focus_handle("scoped-story-scroll-focus".into(), window, cx);
                let focus = focus.tab_stop(true);
                let key_focus = focus.clone();
                let scroll = self.scroll.clone();
                keyboard_focus_ring(
                    region
                        .track_focus(&focus)
                        .on_key_down(move |event, window, cx| {
                            if key_focus.is_focused(window) {
                                scroll_horizontal_on_key(&scroll, event, window, cx);
                            }
                        }),
                    &focus,
                    inherited_theme.color.line_focus,
                    px(-2.0),
                    window,
                    cx,
                )
            })
    }
}

pub fn example(_: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("theme-provider-scoped-story", cx, |_, _| {
        ScopedStory::default()
    })
}

struct ThemeDemo {
    open: [bool; 4],
    rtl: bool,
    popup_open: bool,
}

impl ThemeDemo {
    fn direction_example(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme().clone();
        let outline = theme.color.line_generic_solid;
        let direction = if self.rtl {
            Direction::Rtl
        } else {
            Direction::Ltr
        };
        let close = cx.weak_entity();
        let toggle = cx.listener(|this, value: &bool, _, cx| {
            this.rtl = *value;
            cx.notify();
        });
        v_flex()
            .w(px(340.0))
            .max_w_full()
            .gap(spacing::X3)
            .child(Text::new("Inline direction").variant(TextVariant::Subheader2))
            .child(
                Switch::new("provider-direction-toggle")
                    .label("Right to left")
                    .checked(self.rtl)
                    .on_change(move |value, window, cx| toggle(&value, window, cx)),
            )
            .child(
                ThemeProvider::new(theme)
                    .id("provider-direction-example")
                    .direction(direction)
                    .flex()
                    .flex_col()
                    .gap(spacing::X3)
                    .border_1()
                    .border_color(outline)
                    .p(spacing::X3)
                    .child(
                        Flex::row()
                            .gap(spacing::X2)
                            .child(Text::new("Start"))
                            .child(Text::new("End")),
                    )
                    .child(Progress::new("provider-direction-progress").value(35.0))
                    .child(
                        Flex::row().child(
                            Popup::new("provider-direction-popup")
                                .open(self.popup_open)
                                .placement(PopupPlacement::BottomStart)
                                .width(px(174.0))
                                .trigger(
                                    Button::new("provider-popup-trigger")
                                        .label("Open popup")
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.popup_open = !this.popup_open;
                                            cx.notify();
                                        })),
                                )
                                .on_dismiss(move |_, cx| {
                                    let _ = close.update(cx, |this, cx| {
                                        this.popup_open = false;
                                        cx.notify();
                                    });
                                })
                                .child(
                                    gpui::div()
                                        .p(spacing::X3)
                                        .child(Text::new("Aligned to inline start")),
                                ),
                        ),
                    ),
            )
    }
}

impl Render for ThemeDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .gap(spacing::X6)
            .child(self.direction_example(cx))
            .child(
                div()
                    .max_w(px(1010.0))
                    .flex()
                    .flex_wrap()
                    .gap(spacing::X3)
                    .children(
                        [
                            (ThemeMode::Light, "light"),
                            (ThemeMode::Dark, "dark"),
                            (ThemeMode::LightHighContrast, "light-hc"),
                            (ThemeMode::DarkHighContrast, "dark-hc"),
                        ]
                        .into_iter()
                        .enumerate()
                        .map(|(index, (mode, name))| {
                            let theme = Theme::mode(mode);
                            let outline = theme.color.line_generic_solid;
                            let close = cx.entity();
                            ThemeProvider::new(theme)
                                .id(name)
                                .w(px(320.0))
                                .max_w_full()
                                .h(px(300.0))
                                .border_1()
                                .border_color(outline)
                                .flex()
                                .flex_col()
                                .items_center()
                                .justify_center()
                                .gap(spacing::X3)
                                .child(Text::new(format!("Inside scoped theme provider ({name})")))
                                .child(Tooltip::new("Open settings").trigger(
                                    "settings-tooltip",
                                    Button::new("open-settings").label("Open dialog").on_click(
                                        cx.listener(move |demo, _, _, cx| {
                                            demo.open[index] = true;
                                            cx.notify();
                                        }),
                                    ),
                                ))
                                .child(
                                    Dialog::new(format!("{name}-settings"))
                                        .caption("Dialog Header")
                                        .open(self.open[index])
                                        .close_button(true)
                                        .on_close(move |_, cx| {
                                            close.update(cx, |demo, cx| {
                                                demo.open[index] = false;
                                                cx.notify();
                                            });
                                        })
                                        .body(
                                            v_flex()
                                                .w(px(288.0))
                                                .gap(spacing::X3)
                                                .child(Text::new("Dialog Body"))
                                                .child(
                                                    Select::new("scope-options")
                                                        .placeholder("Select an option")
                                                        .default_value(["one"])
                                                        .options([
                                                            SelectOption::new("one", "One"),
                                                            SelectOption::new("two", "Two"),
                                                            SelectOption::new("three", "Three"),
                                                        ]),
                                                ),
                                        ),
                                )
                        }),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("theme-provider-demo", cx, |_, _| ThemeDemo {
        open: [false; 4],
        rtl: true,
        popup_open: false,
    })
}
