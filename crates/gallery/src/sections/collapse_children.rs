//! Gravity UIKit 8.3.0 `UseCollapseChildren.stories.tsx`, laid out against the native story pane.

use std::sync::LazyLock;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, Context, Div, Entity, IntoElement, Pixels, Rgba,
    SharedString, Window, canvas, div, fill, point, prelude::*, px, size,
};
use gravity_uikit::{
    Popover, PopupPlacement, prelude::*, theme::direction, typography::ellipsized_text,
};

use super::ExampleInfo;
use crate::imported_theme::ImportedTheme;

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "showcase-story",
        title: "Showcase",
    },
];

const ITEM_WIDTHS: [f32; 6] = [100., 120., 160., 40., 100., 180.];
const CURRENT_LABEL: &str = "Long Long Long Long Long Long Long Text";
const ITEM_HEIGHT: Pixels = px(32.);
const CURRENT: usize = ITEM_WIDTHS.len() - 1;
static STORY_PALETTE: LazyLock<ImportedTheme> = LazyLock::new(|| {
    ImportedTheme::parse(
        include_str!("../../../../assets/gravity/collapse-children-custom.css"),
        &[],
    )
    .expect("bundled collapse children palette")
});

#[derive(Clone, Copy)]
struct TileColors {
    fill: Rgba,
    outline: Rgba,
}

struct Palette {
    normal: TileColors,
    root: TileColors,
    active: TileColors,
    more: TileColors,
}

impl Palette {
    fn new(theme: &Theme) -> Self {
        let custom = STORY_PALETTE.theme(theme.mode).color;
        Self {
            normal: TileColors {
                fill: custom.base_misc_light,
                outline: custom.line_misc,
            },
            root: TileColors {
                fill: custom.base_danger_light,
                outline: custom.line_danger,
            },
            active: TileColors {
                fill: custom.base_positive_light,
                outline: custom.line_positive,
            },
            more: TileColors {
                fill: custom.base_info_light,
                outline: custom.line_info,
            },
        }
    }
}

fn tile(
    text: impl Into<SharedString>,
    width: Option<Pixels>,
    colors: TileColors,
    theme: &Theme,
) -> Div {
    h_flex()
        .justify_center()
        .items_center()
        .flex_shrink_0()
        .h(ITEM_HEIGHT)
        .when_some(width, |tile, width| tile.w(width))
        .px(px(7.))
        .bg(colors.fill)
        .text_variant(TextVariant::Body1, theme)
        .text_color(theme.color.text_primary)
        .child(
            div()
                .min_w_0()
                .max_w_full()
                .overflow_hidden()
                .child(ellipsized_text(text.into())),
        )
        .child(outline(colors.outline))
}

fn outline(color: Rgba) -> impl IntoElement {
    let thickness = px(2.);
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let dash = px(6.);
            let positions = |extent: Pixels| {
                let dash = dash.min(extent);
                let gaps = f32::from((extent - dash) / 10.).round() as usize;
                let step = (extent - dash) / gaps.max(1) as f32;
                (0..=gaps).map(move |index| (step * index as f32, dash))
            };
            for (offset, length) in positions(bounds.size.width) {
                for y in [bounds.top(), bounds.bottom() - thickness] {
                    window.paint_quad(fill(
                        Bounds::new(point(bounds.left() + offset, y), size(length, thickness)),
                        color,
                    ));
                }
            }
            for (offset, length) in positions(bounds.size.height) {
                for x in [bounds.left(), bounds.right() - thickness] {
                    window.paint_quad(fill(
                        Bounds::new(point(x, bounds.top() + offset), size(thickness, length)),
                        color,
                    ));
                }
            }
        },
    )
    .absolute()
    .inset_0()
}

fn measure(tile: Div, window: &mut Window, cx: &mut App) -> Pixels {
    tile.into_any_element()
        .layout_as_root(
            size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
            window,
            cx,
        )
        .width
}

fn fit(widths: impl IntoIterator<Item = Pixels>, mut available: Pixels) -> usize {
    widths
        .into_iter()
        .take_while(|width| {
            available -= *width;
            available >= Pixels::ZERO
        })
        .count()
}

fn row(rtl: bool) -> Div {
    h_flex()
        .when(rtl, Styled::flex_row_reverse)
        .w_full()
        .h(ITEM_HEIGHT)
        .overflow_hidden()
}

struct CollapseShowcase {
    active: usize,
    tabs_open: bool,
}

impl Render for CollapseShowcase {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rtl = direction(cx).is_rtl();
        let entity = cx.entity();
        let active = self.active;
        let tabs_open = self.tabs_open;
        let title = |title| Text::new(title).variant(TextVariant::Subheader3);
        v_flex()
            .w_full()
            .when(rtl, Styled::text_right)
            .gap(px(24.))
            .child(
                v_flex()
                    .gap(px(12.))
                    .child(title("Breadcrumbs"))
                    .child(measured_row(move |width, window, cx| {
                        breadcrumbs(width, window, cx)
                    })),
            )
            .child(
                v_flex()
                    .gap(px(12.))
                    .child(title("Tabs"))
                    .child(measured_row(move |width, window, cx| {
                        tabs(width, active, tabs_open, entity, window, cx)
                    })),
            )
    }
}

fn measured_row(
    build: impl FnOnce(Pixels, &mut Window, &mut App) -> Div + 'static,
) -> impl IntoElement {
    canvas(
        move |bounds, window, cx| {
            let mut row = build(bounds.size.width, window, cx).into_any_element();
            row.prepaint_as_root(bounds.origin, bounds.size.into(), window, cx);
            row
        },
        |_, mut row, window, cx| row.paint(window, cx),
    )
    .w_full()
    .h(ITEM_HEIGHT)
}

fn breadcrumbs(width: Pixels, window: &mut Window, cx: &mut App) -> Div {
    let theme = cx.theme().clone();
    let rtl = direction(cx).is_rtl();
    let palette = Palette::new(&theme);
    let root = || tile("Root", None, palette.root, &theme);
    let root_width = measure(root(), window, cx);
    let current_width = measure(
        tile(CURRENT_LABEL, None, palette.normal, &theme),
        window,
        cx,
    );
    let mut widths = ITEM_WIDTHS.map(px);
    widths[CURRENT] = current_width.min(px(200.));

    let available = width - root_width;
    let mut visible = fit(widths, available).max(1);
    let mut content = row(rtl).child(root());
    let current_available = if visible < widths.len() {
        let (hidden, trigger, trigger_width) = loop {
            let hidden = widths.len() - visible;
            let trigger = || tile(format!("{hidden} more"), None, palette.more, &theme);
            let trigger_width = measure(trigger(), window, cx);
            let fitted = fit(widths[hidden..].iter().copied(), available - trigger_width).max(1);
            if fitted == visible {
                break (hidden, trigger().w(trigger_width), trigger_width);
            }
            visible = fitted;
        };
        let colors = palette.normal;
        content = content.child(
            Popover::new("collapsed-breadcrumbs")
                .placement(PopupPlacement::Bottom)
                .trigger(trigger)
                .content(move |_, cx| {
                    let theme = cx.theme();
                    v_flex()
                        .children(
                            ITEM_WIDTHS[..hidden]
                                .iter()
                                .map(|width| tile(width.to_string(), None, colors, theme)),
                        )
                        .into_any_element()
                }),
        );
        available - trigger_width
    } else {
        available
    };
    let start = widths.len() - visible;
    let fixed = widths[start..CURRENT]
        .iter()
        .fold(Pixels::ZERO, |total, width| total + *width);
    content
        .children(
            ITEM_WIDTHS[start..CURRENT]
                .iter()
                .map(|width| tile(width.to_string(), Some(px(*width)), palette.normal, &theme)),
        )
        .child(tile(
            CURRENT_LABEL,
            Some(current_width.min((current_available - fixed).max(px(14.)))),
            palette.normal,
            &theme,
        ))
}

fn select_tab(
    tile: Div,
    index: usize,
    state: Entity<CollapseShowcase>,
    window: &mut Window,
    cx: &mut App,
    prefix: &'static str,
) -> gpui::Stateful<Div> {
    let id = gpui::ElementId::Name(format!("{prefix}-{index}").into());
    let (focus, _) = gravity_uikit::styling::keyed_focus_handle(id.clone(), window, cx);
    tile.id(id).track_focus(&focus).on_click(move |_, _, cx| {
        state.update(cx, |state, cx| {
            state.active = index;
            state.tabs_open = false;
            cx.notify();
        });
    })
}

fn tabs(
    width: Pixels,
    active: usize,
    open: bool,
    state: Entity<CollapseShowcase>,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let theme = cx.theme().clone();
    let rtl = direction(cx).is_rtl();
    let palette = Palette::new(&theme);
    let widths = ITEM_WIDTHS.map(px);
    let available = width - widths[active];
    let inactive: Vec<_> = (0..widths.len()).filter(|index| *index != active).collect();
    let mut visible = fit(inactive.iter().map(|index| widths[*index]), available);
    let overflow = if visible < inactive.len() {
        loop {
            let hidden = inactive.len() - visible;
            let trigger = || tile(format!("{hidden} more"), None, palette.more, &theme);
            let trigger_width = measure(trigger(), window, cx);
            let fitted = fit(
                inactive[..visible].iter().map(|index| widths[*index]),
                available - trigger_width,
            );
            if fitted == visible {
                break Some(trigger().w(trigger_width));
            }
            visible = fitted;
        }
    } else {
        None
    };
    if open && overflow.is_none() {
        let state = state.downgrade();
        window.defer(cx, move |_, cx| {
            let _ = state.update(cx, |state, cx| {
                state.tabs_open = false;
                cx.notify();
            });
        });
    }
    let mut indices: Vec<_> = (0..=visible).collect();
    if active > visible {
        indices[visible] = active;
    }
    let content = row(rtl).children(indices.into_iter().map(|index| {
        let colors = if index == active {
            palette.active
        } else {
            palette.normal
        };
        select_tab(
            tile(
                ITEM_WIDTHS[index].to_string(),
                Some(widths[index]),
                colors,
                &theme,
            ),
            index,
            state.clone(),
            window,
            cx,
            "collapse-tab",
        )
    }));
    content.when_some(overflow, |content, trigger| {
        let hidden = inactive[visible..].to_vec();
        let colors = palette.normal;
        let menu_state = state.clone();
        content.child(
            Popover::new("collapsed-tabs")
                .placement(PopupPlacement::Bottom)
                .open(open)
                .on_open_change(move |open, _, cx| {
                    state.update(cx, |state, cx| {
                        state.tabs_open = open;
                        cx.notify();
                    });
                })
                .trigger(trigger)
                .content(move |window, cx| {
                    let theme = cx.theme().clone();
                    v_flex()
                        .children(hidden.iter().map(|&index| {
                            select_tab(
                                tile(ITEM_WIDTHS[index].to_string(), None, colors, &theme),
                                index,
                                menu_state.clone(),
                                window,
                                cx,
                                "collapse-overflow-tab",
                            )
                        }))
                        .into_any_element()
                }),
        )
    })
}

pub(super) fn example(id: &'static str, window: &mut Window, cx: &mut App) -> AnyElement {
    if id == "showcase-story" {
        return window
            .use_keyed_state("collapse-children-showcase", cx, |_, _| CollapseShowcase {
                active: 3,
                tabs_open: false,
            })
            .into_any_element();
    }
    measured_row(|width, window, cx| {
        let theme = cx.theme().clone();
        let palette = Palette::new(&theme);
        let rtl = direction(cx).is_rtl();
        let current = measure(
            tile(CURRENT_LABEL, None, palette.normal, &theme),
            window,
            cx,
        );
        let mut widths = ITEM_WIDTHS.map(px);
        widths[CURRENT] = current;
        let visible = fit(widths, width).max(1);
        row(rtl).children((0..visible).map(|index| {
            let label = if index == CURRENT {
                CURRENT_LABEL.into()
            } else {
                ITEM_WIDTHS[index].to_string()
            };
            tile(label, Some(widths[index]), palette.normal, &theme)
        }))
    })
    .into_any_element()
}
