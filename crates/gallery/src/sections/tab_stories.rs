use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Context, CursorStyle, DragMoveEvent, EmptyView, Entity, IntoElement, PathBuilder, Pixels,
    Render, SharedString, Window, canvas, div, point, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::typography::ellipsized_text;
use gravity_uikit::{LabelTheme, TabItem, Tabs, TabsOverflow};

use super::{RichTabTitle, TITLES, default_items};
use crate::sections::ExampleInfo;

pub(in crate::sections) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "activate-on-focus",
        title: "Activate On Focus",
    },
    ExampleInfo {
        id: "icon",
        title: "Icon",
    },
    ExampleInfo {
        id: "counter",
        title: "Counter",
    },
    ExampleInfo {
        id: "label",
        title: "Label",
    },
    ExampleInfo {
        id: "custom-width",
        title: "Custom Width",
    },
    ExampleInfo {
        id: "link",
        title: "Link",
    },
    ExampleInfo {
        id: "custom-children",
        title: "Custom Children",
    },
    ExampleInfo {
        id: "tooltip-wrap",
        title: "Tooltip Wrap",
    },
    ExampleInfo {
        id: "content-overflow",
        title: "Content Overflow",
    },
    ExampleInfo {
        id: "panels",
        title: "Panels",
    },
    ExampleInfo {
        id: "custom-component",
        title: "Custom Component",
    },
];

struct CustomComponent(&'static str);

impl Render for CustomComponent {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        ellipsized_text(self.0.into())
    }
}

struct TabStory {
    story: &'static str,
    active: SharedString,
    items: Vec<TabItem>,
}

impl TabStory {
    fn new(story: &'static str, cx: &mut Context<Self>) -> Self {
        let items = default_items()
            .into_iter()
            .enumerate()
            .map(|(index, item)| match story {
                "icon" => item.icon(IconName::Flame).icon_size(px(18.0)),
                "counter" => item.counter_value([3, 1, 2, 3, 5][index]),
                "label" => match item.id().as_ref() {
                    "first" => item.label("Normal", LabelTheme::Normal),
                    "disabled" => item.label("Danger", LabelTheme::Danger),
                    _ => item.label("Warning", LabelTheme::Warning),
                },
                "custom-width" => item.width(px(50.0)),
                "custom-children" => item.content_view(cx.new(|_| RichTabTitle(TITLES[index].1))),
                "custom-component" => {
                    item.content_view(cx.new(|_| CustomComponent(TITLES[index].1)))
                }
                "tooltip-wrap" => {
                    let tooltip = format!("I'm a tooltip for {}!", item.id());
                    item.tooltip(tooltip)
                }
                _ => item,
            })
            .collect();
        Self {
            story,
            active: "first".into(),
            items,
        }
    }
}

impl Render for TabStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let tabs = Tabs::new(format!("tab-story-{}", self.story))
            .active(self.active.clone())
            .items(self.items.clone())
            .activate_on_focus(self.story == "activate-on-focus")
            .on_change(cx.listener(|this, id: &SharedString, _, cx| {
                this.active = id.clone();
                cx.notify();
                if this.story == "link" {
                    let url = match id.as_ref() {
                        "active" => "https://gravity-ui.com/components",
                        _ => "https://gravity-ui.com",
                    };
                    cx.open_url(url);
                }
            }));
        v_flex()
            .w_full()
            .child(tabs)
            .when(self.story == "panels", |column| {
                column.child(
                    div()
                        .mt(px(10.0))
                        .child(Text::new(format!("Content of {} tab panel", self.active))),
                )
            })
    }
}

struct ResizeGrip {
    start: Cell<Pixels>,
    width: Cell<Pixels>,
}

struct OverflowStory {
    width: Pixels,
    measured: Rc<Cell<Pixels>>,
    active: [SharedString; 3],
}

impl Default for OverflowStory {
    fn default() -> Self {
        Self {
            width: px(600.0),
            measured: Rc::new(Cell::new(px(600.0))),
            active: std::array::from_fn(|_| "first".into()),
        }
    }
}

impl OverflowStory {
    fn tab_lists(&self, cx: &Context<Self>) -> impl Iterator<Item = gpui::Div> {
        [
            TabsOverflow::Wrap,
            TabsOverflow::Collapse,
            TabsOverflow::Scroll,
        ]
        .into_iter()
        .zip(["wrap", "collapse", "scroll"])
        .enumerate()
        .map(move |(index, (mode, name))| {
            v_flex()
                .w_full()
                .gap(px(12.0))
                .child(
                    Text::new(format!("Content Overflow: {name}")).variant(TextVariant::Subheader3),
                )
                .child(
                    Tabs::new(format!("tab-story-overflow-{name}"))
                        .items(default_items())
                        .active(self.active[index].clone())
                        .overflow(mode)
                        .on_change(cx.listener(move |this, id: &SharedString, _, cx| {
                            this.active[index] = id.clone();
                            cx.notify();
                        })),
                )
        })
    }
}

impl Render for OverflowStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rtl = gravity_uikit::theme::direction(cx).is_rtl();
        let hint = cx.theme().color.text_hint;
        let measured = self.measured.clone();
        let grip = div()
            .id("tab-overflow-grip")
            .absolute()
            .bottom_0()
            .when_else(rtl, Styled::left_0, Styled::right_0)
            .size(px(14.0))
            .cursor(CursorStyle::ResizeLeftRight)
            .on_drag(
                ResizeGrip {
                    start: Cell::new(Pixels::ZERO),
                    width: Cell::new(Pixels::ZERO),
                },
                move |drag, _, window, cx| {
                    drag.start.set(window.mouse_position().x);
                    drag.width.set(measured.get());
                    cx.new(|_| EmptyView)
                },
            )
            .on_drag_move(
                cx.listener(move |this, event: &DragMoveEvent<ResizeGrip>, _, cx| {
                    let drag = event.drag(cx);
                    let offset = event.event.position.x - drag.start.get();
                    this.width =
                        (drag.width.get() + if rtl { -offset } else { offset }).max(px(32.0));
                    cx.notify();
                }),
            )
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, (), window, _| {
                        let edge = if rtl { bounds.left() } else { bounds.right() };
                        let inward = if rtl { 1.0 } else { -1.0 };
                        let bottom = bounds.bottom();
                        let mut lines = PathBuilder::stroke(px(1.0));
                        for length in [4.0, 8.0] {
                            lines.move_to(point(edge + px(inward), bottom - px(length)));
                            lines.line_to(point(edge + px(length * inward), bottom - px(1.0)));
                        }
                        if let Ok(path) = lines.build() {
                            window.paint_path(path, hint);
                        }
                    },
                )
                .size_full(),
            );
        let measured = self.measured.clone();
        v_flex()
            .relative()
            .w(self.width)
            .max_w_full()
            .pb(px(20.0))
            .gap(px(24.0))
            .children(self.tab_lists(cx))
            .child(
                canvas(
                    move |bounds, _, _| measured.set(bounds.size.width),
                    |_, (), _, _| {},
                )
                .absolute()
                .inset_0(),
            )
            .child(grip)
    }
}

pub(in crate::sections) fn example(
    id: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> impl IntoElement {
    let view = if id == "content-overflow" {
        window
            .use_keyed_state("tab-overflow-story", cx, |_, _| OverflowStory::default())
            .into_any_element()
    } else {
        let state: Entity<TabStory> = window.use_keyed_state(id, cx, |_, cx| TabStory::new(id, cx));
        state.into_any_element()
    };
    v_flex()
        .w_full()
        .when(gravity_uikit::theme::direction(cx).is_rtl(), |container| {
            container.items_end().text_right()
        })
        .child(view)
}
