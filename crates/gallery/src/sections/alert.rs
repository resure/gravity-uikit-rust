//! Gallery section: Alert.
//!
//! Mirrors the Gravity UI Storybook "Alert" stories: themes, views, sizes, layouts, corners,
//! custom icons and actions.

use gpui::{
    App, Context, Div, Entity, IntoElement, Render, SharedString, Window, prelude::*, px, rgb,
};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::direction;
use gravity_uikit::{
    Alert, AlertAction, AlertAlign, AlertCorners, AlertLayout, AlertSize, AlertStyle,
    AlertTextStyle, AlertTheme, AlertView, ButtonWidth, TextArea, TextInputState,
};

use super::{ExampleInfo, indicator_story_item, indicator_story_row};

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "title-only",
        title: "Title Only",
    },
    ExampleInfo {
        id: "theme",
        title: "Theme",
    },
    ExampleInfo {
        id: "size",
        title: "Size",
    },
    ExampleInfo {
        id: "custom-icon",
        title: "Custom Icon",
    },
    ExampleInfo {
        id: "without-close-btn",
        title: "Without Close Btn",
    },
    ExampleInfo {
        id: "corners",
        title: "Corners",
    },
    ExampleInfo {
        id: "view",
        title: "View",
    },
    ExampleInfo {
        id: "layout",
        title: "Layout",
    },
    ExampleInfo {
        id: "content-width",
        title: "Content Width",
    },
    ExampleInfo {
        id: "actions-layout",
        title: "Actions Layout",
    },
    ExampleInfo {
        id: "actions",
        title: "Actions",
    },
    ExampleInfo {
        id: "align",
        title: "Align",
    },
];

const TITLE: &str = "Where will you go, hero?";
const MESSAGE: &str = "Choose wisely: the end of the fairy tale depends on your decision";

fn story_alert(id: impl Into<SharedString>) -> Alert {
    close(Alert::new(id).title(TITLE).message(MESSAGE))
}

fn story_item(title: impl Into<SharedString>, width: f32, alert: Alert, rtl: bool) -> Div {
    indicator_story_item(title, alert, rtl)
        .w(px(width))
        .max_w_full()
}

fn layout_alert(layout: AlertLayout) -> Alert {
    story_alert(format!("alert-story-layout-{}", layout.name()))
        .layout(layout)
        .actions([
            AlertAction::new("First action"),
            AlertAction::new("Second action"),
        ])
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let rtl = direction(cx).is_rtl();
    let wrap = indicator_story_row(rtl);
    match id {
        "default" => default_alert(wrap),
        "title-only" => title_only(wrap),
        "without-close-btn" => without_close(wrap),
        "custom-icon" => custom_icon(wrap),
        "theme" => themes(wrap, rtl),
        "size" => sizes(wrap, rtl),
        "corners" => corners(wrap, rtl),
        "view" => views(wrap, rtl),
        "layout" => layouts(wrap, rtl),
        "actions-layout" => actions_layout(wrap, rtl),
        "actions" => actions(wrap, rtl),
        "align" => alignment(wrap, rtl),
        "content-width" => wrap.child(
            v_flex()
                .w(px(860.))
                .max_w_full()
                .child(window.use_keyed_state("story-alert-draft", cx, |_, cx| Draft::new(cx))),
        ),
        _ => unreachable!(),
    }
}

fn default_alert(wrap: Div) -> Div {
    wrap.child(
        Alert::new("default")
            .title(TITLE)
            .message(MESSAGE)
            .on_close(|_, _, _| println!("onClose")),
    )
}

fn title_only(wrap: Div) -> Div {
    wrap.child(close(Alert::new("title-only").title(TITLE)))
}

fn without_close(wrap: Div) -> Div {
    wrap.child(
        Alert::new("without-close-btn")
            .title(TITLE)
            .message(MESSAGE),
    )
}

fn custom_icon(wrap: Div) -> Div {
    wrap.child(story_alert("custom-icon").icon(Icon::new(IconName::Gear).size(16.0)))
}

fn themes(wrap: Div, rtl: bool) -> Div {
    let item = |name, width, alert| story_item(name, width, alert, rtl);
    wrap.children(AlertTheme::ALL.map(|theme| {
        let width = match theme {
            AlertTheme::Normal | AlertTheme::Clear => 483.0,
            _ => 513.0,
        };
        item(theme.name(), width, story_alert(theme.name()).theme(theme))
    }))
}

fn sizes(wrap: Div, rtl: bool) -> Div {
    let item = |name, width, alert| story_item(name, width, alert, rtl);
    wrap.children(
        AlertSize::ALL
            .into_iter()
            .zip([471.0, 483.0, 555.0])
            .map(|(size, width)| {
                item(
                    size.name(),
                    width,
                    story_alert(size.name())
                        .size(size)
                        .actions([AlertAction::new("First action")]),
                )
            }),
    )
}

fn corners(wrap: Div, rtl: bool) -> Div {
    let item = |name, width, alert| story_item(name, width, alert, rtl);
    wrap.children(
        [
            ("rounded", AlertCorners::Rounded),
            ("square", AlertCorners::Square),
        ]
        .map(|(label, corners)| item(label, 483.0, story_alert(label).corners(corners))),
    )
}

fn views(wrap: Div, rtl: bool) -> Div {
    let item = |name, width, alert| story_item(name, width, alert, rtl);
    wrap.children(AlertView::ALL.map(|view| {
        let width = if view == AlertView::Outlined {
            485.0
        } else {
            483.0
        };
        item(view.name(), width, story_alert(view.name()).view(view))
    }))
}

fn layouts(wrap: Div, rtl: bool) -> Div {
    let item = |name, width, alert| story_item(name, width, alert, rtl);
    wrap.children(
        [
            (AlertLayout::Vertical, 483.0),
            (AlertLayout::Horizontal, 619.0),
        ]
        .map(|(layout, width)| item(layout.name(), width, layout_alert(layout))),
    )
}

fn actions_layout(wrap: Div, rtl: bool) -> Div {
    wrap.children(
        [
            (AlertLayout::Vertical, AlertLayout::Vertical, 483.0),
            (AlertLayout::Vertical, AlertLayout::Horizontal, 483.0),
            (AlertLayout::Horizontal, AlertLayout::Vertical, 619.0),
            (AlertLayout::Horizontal, AlertLayout::Horizontal, 725.0),
        ]
        .map(|(layout, actions, width)| {
            let title = format!(
                "Layout: {}, Actions layout: {}",
                layout.name(),
                actions.name()
            );
            let alert = story_alert(title.clone())
                .layout(layout)
                .actions_layout(actions)
                .actions([
                    AlertAction::new("First action"),
                    AlertAction::new("Second action"),
                ]);
            story_item(title, width, alert, rtl)
        }),
    )
}

fn actions(wrap: Div, rtl: bool) -> Div {
    let item = |name, width, alert| story_item(name, width, alert, rtl);
    let to_right = "To the right (lose the horse)";
    wrap.child(item(
        "Full width action",
        483.0,
        story_alert("full-width-action")
            .actions([AlertAction::new(to_right).width(ButtonWidth::Max)]),
    ))
    .child(item(
        "One action",
        483.0,
        story_alert("one-action")
            .actions([AlertAction::new(to_right).on_click(|_, _, _| println!("actionHandler"))]),
    ))
    .child(item(
        "Tree actions via array",
        608.0,
        story_alert("array-actions").actions(
            ["To the left (CC 235.2)", "Straight (find a wife)", to_right].map(AlertAction::new),
        ),
    ))
}

fn alignment(wrap: Div, rtl: bool) -> Div {
    let item = |name, width, alert| story_item(name, width, alert, rtl);
    wrap.children(
        [
            ("center", AlertAlign::Center),
            ("baseline", AlertAlign::Baseline),
        ]
        .map(|(label, align)| item(label, 483.0, story_alert(label).align(align))),
    )
}

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

fn close(alert: Alert) -> Alert {
    alert.on_close(|_, _, _| println!("onClose"))
}

struct AlertDemo {
    open: bool,
    choice: SharedString,
    draft: Entity<Draft>,
}

impl Render for AlertDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let alert = if self.open {
            let close_alert = cx.entity();
            let choose = cx.entity();
            Alert::new("alert-interactive")
                .theme(AlertTheme::Info)
                .title("Where will you go, hero?")
                .message(self.choice.clone())
                .actions([
                    AlertAction::new("Go left").on_click(move |_, _, cx| {
                        choose.update(cx, |demo, cx| {
                            demo.choice = "You chose to go left.".into();
                            cx.notify();
                        });
                    }),
                    AlertAction::new("Go right").on_click(cx.listener(|demo, _, _, cx| {
                        demo.choice = "You chose to go right.".into();
                        cx.notify();
                    })),
                ])
                .on_close(move |_, _, cx| {
                    close_alert.update(cx, |demo, cx| {
                        demo.open = false;
                        cx.notify();
                    });
                })
                .into_any_element()
        } else {
            Button::new("restore-alert")
                .label("Show alert")
                .on_click(cx.listener(|demo, _, _, cx| {
                    demo.open = true;
                    cx.notify();
                }))
                .into_any_element()
        };
        v_flex()
            .gap(px(12.0))
            .child(alert)
            .child(self.draft.clone())
    }
}

struct Draft {
    input: Entity<TextInputState>,
    saved: String,
}

impl Draft {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            input: cx.new(TextInputState::empty),
            saved: String::new(),
        }
    }
}

impl Render for Draft {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let rtl = direction(cx).is_rtl();
        Alert::new("alert-draft")
            .theme(AlertTheme::Info)
            .layout(AlertLayout::Horizontal)
            .title(if self.saved.is_empty() {
                "Version 1 is not published yet"
            } else {
                "Draft saved"
            })
            .message_element(
                v_flex()
                    .w_full()
                    .gap(px(8.0))
                    .child(
                        TextArea::new("alert-draft-description", self.input.clone())
                            .accessibility_label("Edit draft description")
                            .rows(3)
                            .placeholder("Edit draft description"),
                    )
                    .child(
                        h_flex()
                            .flex_wrap()
                            .when(rtl, |actions| actions.flex_row_reverse())
                            .gap(px(16.0))
                            .child(Button::new("save-alert-draft").label("Save").on_click(
                                cx.listener(|demo, _, _, cx| {
                                    demo.saved = demo.input.read(cx).value().to_owned();
                                    cx.notify();
                                }),
                            ))
                            .child(
                                Button::new("cancel-alert-draft")
                                    .label("Cancel")
                                    .flat()
                                    .on_click(cx.listener(|demo, _, _, cx| {
                                        let saved = demo.saved.clone();
                                        demo.input
                                            .update(cx, |state, cx| state.set_value(saved, cx));
                                    })),
                            ),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let demo = window.use_keyed_state("alert-interactive-demo", cx, |_, cx| AlertDemo {
        open: true,
        choice: "Choose wisely: the end of the fairy tale depends on your decision".into(),
        draft: cx.new(Draft::new),
    });
    // "Default" + "WithoutCloseBtn" stories.
    let basic = v_flex()
        .gap(px(12.0))
        .child(close(
            Alert::new("alert-default")
                .title("Where will you go, hero?")
                .message("Choose wisely: the end of the fairy tale depends on your decision"),
        ))
        .child(
            Alert::new("alert-no-close")
                .title("Where will you go, hero?")
                .message("Choose wisely: the end of the fairy tale depends on your decision"),
        );

    // "Theme" story: every theme, filled.
    let mut themed = v_flex().gap(px(12.0));
    for theme in AlertTheme::ALL {
        themed = themed.child(close(
            Alert::new(format!("alert-theme-{}", theme.name()))
                .theme(theme)
                .title("Where will you go, hero?")
                .message("Choose wisely: the end of the fairy tale depends on your decision"),
        ));
    }

    // "View" story: filled vs outlined.
    let mut views = v_flex().gap(px(12.0));
    for view in AlertView::ALL {
        for theme in [AlertTheme::Normal, AlertTheme::Info, AlertTheme::Danger] {
            views = views.child(close(
                Alert::new(format!("alert-view-{}-{}", view.name(), theme.name()))
                    .theme(theme)
                    .view(view)
                    .title(format!("{} / {}", theme.name(), view.name()))
                    .message("Outlined alerts use a 1px themed border on a transparent surface."),
            ));
        }
    }

    // "Size" story with an action.
    let mut sizes = v_flex().gap(px(12.0));
    for size in AlertSize::ALL {
        sizes = sizes.child(close(
            Alert::new(format!("alert-size-{}", size.name()))
                .size(size)
                .title("Where will you go, hero?")
                .message("Choose wisely: the end of the fairy tale depends on your decision")
                .actions([AlertAction::new("First action")]),
        ));
    }

    // "Layout" story: content above/below vs beside the actions.
    let layouts = v_flex()
        .gap(px(12.0))
        .child(close(
            Alert::new("alert-layout-vertical")
                .layout(AlertLayout::Vertical)
                .title("Vertical layout")
                .message("Content on top, horizontal actions below.")
                .actions([
                    AlertAction::new("First action"),
                    AlertAction::new("Second action"),
                ]),
        ))
        .child(close(
            Alert::new("alert-layout-horizontal")
                .layout(AlertLayout::Horizontal)
                .align(AlertAlign::Center)
                .title("Horizontal layout")
                .message("Content at the start, vertical actions at the end.")
                .actions([
                    AlertAction::new("First action"),
                    AlertAction::new("Second action"),
                ]),
        ));

    // "Corners", "CustomIcon" and "Align" stories.
    let misc = h_flex()
        .flex_wrap()
        .items_start()
        .gap(px(24.0))
        .child(
            v_flex()
                .flex_1()
                .gap(px(12.0))
                .child(close(
                    Alert::new("alert-corners-rounded")
                        .corners(AlertCorners::Rounded)
                        .title("Rounded corners")
                        .message("The default corner treatment."),
                ))
                .child(close(
                    Alert::new("alert-corners-square")
                        .corners(AlertCorners::Square)
                        .title("Square corners")
                        .message("A 0 radius card."),
                )),
        )
        .child(
            v_flex()
                .flex_1()
                .gap(px(12.0))
                .child(close(
                    Alert::new("alert-custom-icon")
                        .theme(AlertTheme::Info)
                        .icon(Icon::new(IconName::Gear).size(16.0))
                        .title("Custom icon")
                        .message("The built-in theme icon is replaced by a gear."),
                ))
                .child(close(
                    Alert::new("alert-align-center")
                        .theme(AlertTheme::Warning)
                        .align(AlertAlign::Center)
                        .title("Centered alignment")
                        .message("Everything is vertically centred.")
                        .actions([AlertAction::new("Action")]),
                )),
        );

    // "Actions" story: array actions and a horizontal actions block override.
    let actions = close(
        Alert::new("alert-actions")
            .theme(AlertTheme::Success)
            .title("Actions")
            .message("Action buttons use contrast-light (filled) or normal (outlined) buttons.")
            .actions([
                AlertAction::new("First action"),
                AlertAction::new("Second action"),
            ])
            .actions_layout(AlertLayout::Vertical),
    );

    let custom_style = Alert::new("alert-style-override")
        .theme(AlertTheme::Info)
        .title("Where will you go, hero?")
        .message("Choose wisely: the end of the fairy tale depends on your decision")
        .style(AlertStyle {
            padding: Some((px(4.0), px(4.0))),
            border_radius: Some(px(2.0)),
            icon_gap: Some(px(8.0)),
            message_indent: Some(px(10.0)),
            title: AlertTextStyle {
                color: Some(rgb(0xff0000).into()),
                font_size: Some(px(14.0)),
                line_height: Some(px(16.0)),
                ..Default::default()
            },
            message: AlertTextStyle {
                color: Some(rgb(0x15803d).into()),
                font_size: Some(px(14.0)),
                line_height: Some(px(16.0)),
                weight: Some(gpui::FontWeight::BOLD),
            },
            ..Default::default()
        });

    v_flex()
        .gap(px(24.0))
        .child(group("Interactive alerts", demo))
        .child(group("Default", basic))
        .child(group("Theme", themed))
        .child(group("View", views))
        .child(group("Size", sizes))
        .child(group("Layout", layouts))
        .child(group("Corners / Icon / Align", misc))
        .child(group("Actions", actions))
        .child(group("Style overrides", custom_style))
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn alert_draft_cancel_restores_the_saved_description(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (draft, cx) = cx.add_window_view(|_, cx| Draft::new(cx));
    cx.simulate_resize(gpui::size(px(250.), px(480.)));
    cx.run_until_parked();
    let input = cx.update(|_, cx| draft.read(cx).input.clone());
    for (text, button) in [
        ("Saved", "button-save-alert-draft"),
        ("Changed", "button-cancel-alert-draft"),
    ] {
        input.update(cx, |input, cx| input.set_value(text, cx));
        cx.run_until_parked();
        let bounds = cx.debug_bounds(button).unwrap();
        assert!(bounds.right() <= px(250.));
        cx.simulate_click(bounds.center(), Default::default());
        cx.run_until_parked();
    }
    cx.update(|_, cx| assert_eq!(input.read(cx).value(), "Saved"));
}
