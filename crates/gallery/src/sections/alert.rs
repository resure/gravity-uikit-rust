//! Gallery section: Alert.
//!
//! Mirrors the Gravity UI Storybook "Alert" stories: themes, views, sizes, layouts, corners,
//! custom icons and actions.

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Alert, AlertAction, AlertAlign, AlertCorners, AlertLayout, AlertSize, AlertTheme, AlertView,
};

fn group(title: &'static str, body: impl IntoElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.0))
        .child(Text::new(title).variant(TextVariant::Subheader2))
        .child(body)
}

fn close(alert: Alert) -> Alert {
    alert.on_close(|_, _, _| {})
}

pub fn section(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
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
                .title("Horizontal layout")
                .message("Content on the left, vertical actions on the right.")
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

    v_flex()
        .gap(px(24.0))
        .child(group("Default", basic))
        .child(group("Theme", themed))
        .child(group("View", views))
        .child(group("Size", sizes))
        .child(group("Layout", layouts))
        .child(group("Corners / Icon / Align", misc))
        .child(group("Actions", actions))
}
