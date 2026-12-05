//! Gallery section: Toaster.
//!
//! Mirrors the Gravity UI Storybook "Toaster" stories: normal/info/success/warning/danger toasts
//! with titles, descriptions and actions. A few toasts are queued on the first render so the
//! screenshot captures the stack; the buttons push more at runtime.

use std::time::Duration;

use gpui::{App, IntoElement, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Button, ButtonView, Text, TextColor, TextVariant, Toast, ToastAction, ToastTheme, Toaster,
};

fn caption(text: &'static str) -> impl IntoElement {
    Text::new(text)
        .variant(TextVariant::Subheader3)
        .color(TextColor::Secondary)
}

fn seed_toasts(cx: &mut App) {
    Toaster::push(
        cx,
        Toast::success("Document saved")
            .description("The document was written to disk")
            .no_auto_hide(),
    );
    Toaster::push(
        cx,
        Toast::danger("Could not save the file")
            .description("Check the write permissions and try again")
            .action(ToastAction::new("Retry", |_, _| {}))
            .no_auto_hide(),
    );
    Toaster::push(
        cx,
        Toast::info("New version available")
            .description("Gravity UI 8.3.0 is ready to install")
            .progress(true)
            .auto_hide(Duration::from_secs(30)),
    );
    Toaster::push(
        cx,
        Toast::normal("Background export finished")
            .action(ToastAction::new("Open", |_, _| {}))
            .action(ToastAction::new("Dismiss", |_, _| {}).view(ButtonView::Flat))
            .no_auto_hide(),
    );
}

fn theme_button(theme: ToastTheme) -> Button {
    Button::new(format!("toast-push-{}", theme.name()))
        .label(theme.name())
        .size(ButtonSize::M)
        .view(ButtonView::Outlined)
        .on_click(move |_, _window, cx| {
            let toast = match theme {
                ToastTheme::Normal => Toast::normal("Normal toast"),
                ToastTheme::Info => {
                    Toast::info("Info toast").description("Something informative happened")
                }
                ToastTheme::Success => {
                    Toast::success("Success toast").description("The operation completed")
                }
                ToastTheme::Warning => {
                    Toast::warning("Warning toast").description("Something needs attention")
                }
                ToastTheme::Danger => {
                    Toast::danger("Danger toast").description("The operation failed")
                }
                ToastTheme::Utility => {
                    Toast::utility("Utility toast").description("A utility message")
                }
            };
            Toaster::push(cx, toast);
        })
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let host = Toaster::init(cx);

    let seeded = window.use_keyed_state("section-toaster-seeded", cx, |_, _| false);
    if !*seeded.read(cx) {
        seeded.update(cx, |seeded, cx| {
            *seeded = true;
            cx.notify();
        });
        seed_toasts(cx);
    }

    let mut actions = h_flex().gap(px(8.0)).flex_wrap();
    for theme in ToastTheme::ALL {
        actions = actions.child(theme_button(theme));
    }
    actions = actions.child(
        Button::new("toast-clear")
            .label("Clear all")
            .view(ButtonView::Outlined)
            .on_click(move |_, _window, cx| Toaster::clear(cx)),
    );

    v_flex()
        .gap(px(20.0))
        .child(caption("Toast variants"))
        .child(
            Text::new(
                "Toasts stack in the bottom-right corner of the window. Variants use the Gravity \
                 base-*-light backgrounds and text-*-heavy icons; toasts auto-hide after 5s \
                 unless the timeout is disabled.",
            )
            .color(TextColor::Secondary),
        )
        .child(actions)
        .child(host)
        .child(div().h(px(320.0)))
}
