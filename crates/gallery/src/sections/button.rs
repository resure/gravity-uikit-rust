//! Gallery section: Button.
//!
//! Mirrors the Gravity UI Storybook "Button" stories: views, sizes, icons, selected/disabled/
//! loading states, widths and pins.

use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{Button, ButtonIcon, ButtonPin, ButtonSize, ButtonView, ButtonWidth, h_flex};

fn row() -> gpui::Div {
    h_flex().flex_wrap().items_center().gap(px(12.0))
}

pub fn section(_window: &mut Window, _cx: &mut App) -> impl IntoElement {
    let views = [
        ButtonView::Normal,
        ButtonView::Action,
        ButtonView::Contrast,
        ButtonView::ContrastInverted,
        ButtonView::ContrastLight,
        ButtonView::ContrastDark,
        ButtonView::Outlined,
        ButtonView::OutlinedInfo,
        ButtonView::OutlinedSuccess,
        ButtonView::OutlinedWarning,
        ButtonView::OutlinedDanger,
        ButtonView::OutlinedUtility,
        ButtonView::OutlinedAction,
        ButtonView::Raised,
        ButtonView::Flat,
        ButtonView::FlatSecondary,
        ButtonView::FlatInfo,
        ButtonView::FlatSuccess,
        ButtonView::FlatWarning,
        ButtonView::FlatDanger,
        ButtonView::FlatUtility,
        ButtonView::FlatAction,
    ];
    let mut views_grid = h_flex().flex_wrap().gap(px(12.0));
    for view in views {
        views_grid = views_grid.child(
            Button::new(format!("view-{}", view.name()))
                .label(view.name())
                .view(view),
        );
    }

    let mut sizes_row = row();
    for (size, name) in [
        (ButtonSize::Xs, "xs"),
        (ButtonSize::S, "s"),
        (ButtonSize::M, "m"),
        (ButtonSize::L, "l"),
        (ButtonSize::Xl, "xl"),
    ] {
        sizes_row = sizes_row.child(Button::new(format!("size-{name}")).label(name).size(size));
    }

    let mut icons_row = row();
    let icon_buttons: [ButtonIcon; 8] = [
        IconName::Plus.into(),
        IconName::Xmark.into(),
        IconName::ChevronDown.into(),
        IconName::Gear.into(),
        IconName::TrashBin.into(),
        IconName::Copy.into(),
        IconName::FileArrowDown.into(),
        IconName::Ellipsis.into(),
    ];
    for (index, icon) in icon_buttons.into_iter().enumerate() {
        icons_row = icons_row.child(
            Button::new(format!("icon-{index}"))
                .start_icon(icon)
                .view(ButtonView::Outlined),
        );
    }
    icons_row = icons_row
        .child(
            Button::new("icon-label")
                .label("With icon")
                .start_icon(IconName::Plus),
        )
        .child(
            Button::new("icon-label-end")
                .label("Next")
                .end_icon(IconName::ChevronRight),
        )
        .child(
            Button::new("icon-action")
                .label("New")
                .view(ButtonView::Action)
                .start_icon(IconName::Plus),
        );

    let states_row = row()
        .child(
            Button::new("state-selected")
                .label("Selected")
                .selected(true),
        )
        .child(
            Button::new("state-disabled")
                .label("Disabled")
                .disabled(true),
        )
        .child(
            Button::new("state-loading")
                .label("Loading")
                .loading(true),
        )
        .child(
            Button::new("state-loading-action")
                .label("Saving")
                .view(ButtonView::Action)
                .loading(true),
        )
        .child(
            Button::new("state-loading-outlined")
                .label("Loading")
                .view(ButtonView::Outlined)
                .loading(true),
        );

    let mut pins_row = row();
    for pin in ButtonPin::ALL {
        pins_row = pins_row.child(
            Button::new(format!("pin-{}", pin.name()))
                .label("Btn")
                .pin(pin),
        );
    }

    let widths_row = h_flex()
        .gap(px(12.0))
        .items_start()
        .child(
            gpui::div()
                .w(px(260.0))
                .child(Button::new("width-max").label("Max width").width(ButtonWidth::Max)),
        )
        .child(
            gpui::div()
                .w(px(200.0))
                .child(Button::new("width-auto").label("Auto width")),
        );

    gravity_uikit::v_flex()
        .gap(px(20.0))
        .child(views_grid)
        .child(sizes_row)
        .child(icons_row)
        .child(states_row)
        .child(pins_row)
        .child(widths_row)
}
