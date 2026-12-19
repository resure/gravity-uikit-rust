//! Gallery section: Toaster.
//!
//! Gravity's six toast themes, update and clear actions, and mobile placement.

use std::{collections::HashMap, time::Duration};

use gpui::{
    App, Context, Div, Entity, FontWeight, IntoElement, Render, Window, div, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::{
    Button, ButtonView, Icon, IconName, Popup, PopupPlacement, Switch, Toast, ToastAction, ToastId,
    ToastStyleOverrides, ToastTheme, Toaster, ToasterHost,
};

use super::ExampleInfo;
use crate::imported_theme::ImportedTheme;

struct ToasterControls {
    host: Entity<ToasterHost>,
    last: Option<ToastId>,
    mobile: Option<bool>,
    rtl: Option<bool>,
}

#[derive(Default)]
struct ToastDetails {
    open: bool,
}

impl Render for ToastDetails {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let details = cx.entity().downgrade();
        v_flex()
            .gap(px(12.0))
            .child("The server accepted the request.")
            .child(
                Popup::new("toast-details-popup")
                    .placement(PopupPlacement::TopStart)
                    .gap(px(24.0))
                    .open(self.open)
                    .trigger(
                        Button::new("toast-details")
                            .label("Details")
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open = !this.open;
                                cx.notify();
                            })),
                    )
                    .on_dismiss(move |_, cx| {
                        let _ = details.update(cx, |this, cx| {
                            this.open = false;
                            cx.notify();
                        });
                    })
                    .child(
                        div()
                            .p(px(16.0))
                            .child(Text::new("Received by the export worker.")),
                    ),
            )
    }
}

fn seed_toasts(host: &mut ToasterHost, cx: &mut gpui::Context<ToasterHost>) -> ToastId {
    host.push(
        Toast::success("Document saved")
            .description("The document was written to disk")
            .no_auto_hide(),
        cx,
    );
    host.push(
        Toast::danger("Could not save the file")
            .description("Check the write permissions and try again")
            .action(ToastAction::new("Retry", |_, _| {}))
            .no_auto_hide(),
        cx,
    );
    host.push(
        Toast::info("New version available")
            .description("Gravity UI 8.3.0 is ready to install")
            .auto_hide(Duration::from_secs(30)),
        cx,
    );
    host.push(
        Toast::normal("Background export finished")
            .action(ToastAction::new("Open", |_, _| {}))
            .action(ToastAction::new("Dismiss", |_, _| {}).view(ButtonView::Flat))
            .no_auto_hide(),
        cx,
    )
}

fn theme_trigger(theme: ToastTheme, cx: &App) -> Button {
    let colors = &cx.theme().color;
    let icon = match theme {
        ToastTheme::Normal => None,
        ToastTheme::Info => Some((IconName::CircleInfo, colors.text_info_heavy)),
        ToastTheme::Success => Some((IconName::CircleCheck, colors.text_positive_heavy)),
        ToastTheme::Warning => Some((IconName::TriangleExclamation, colors.text_warning_heavy)),
        ToastTheme::Danger => Some((IconName::TriangleExclamation, colors.text_danger_heavy)),
        ToastTheme::Utility => Some((IconName::Thunderbolt, colors.text_utility_heavy)),
    };
    Button::new(format!("toast-push-{}", theme.name()))
        .label(format!("Create {} toast", theme.name()))
        .size(ButtonSize::L)
        .view(ButtonView::Outlined)
        .when_some(icon, |button, (icon, color)| {
            button.start_icon(Icon::new(icon).color(color))
        })
}

fn create_theme_toast(theme: ToastTheme) -> Toast {
    match theme {
        ToastTheme::Normal => Toast::normal("Normal toast"),
        ToastTheme::Info => Toast::info("Info toast"),
        ToastTheme::Success => Toast::success("Success toast"),
        ToastTheme::Warning => Toast::warning("Warning toast"),
        ToastTheme::Danger => Toast::danger("Danger toast"),
        ToastTheme::Utility => Toast::utility("Utility toast"),
    }
}

fn theme_button(theme: ToastTheme, state: Entity<ToasterControls>, cx: &App) -> Button {
    theme_trigger(theme, cx).on_click(move |_, _window, cx| {
        let toast = create_theme_toast(theme);
        let host = state.read(cx).host.clone();
        let id = host.update(cx, |host, cx| host.push(toast, cx));
        state.update(cx, |state, cx| {
            state.last = Some(id);
            cx.notify();
        });
    })
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let state = window.use_keyed_state("section-toaster-controls", cx, |_, cx| {
        let host = cx.new(|cx| ToasterHost::new(cx));
        let last = host.update(cx, seed_toasts);
        ToasterControls {
            host,
            last: Some(last),
            mobile: None,
            rtl: None,
        }
    });
    let host = state.read(cx).host.clone();
    let last = state.read(cx).last.clone();
    let can_update = last.as_ref().is_some_and(|id| host.read(cx).has(id));
    let mobile = state
        .read(cx)
        .mobile
        .unwrap_or_else(|| gravity_uikit::theme::is_mobile(cx));
    let rtl = state
        .read(cx)
        .rtl
        .unwrap_or_else(|| gravity_uikit::theme::direction(cx).is_rtl());

    let mut actions = h_flex().gap(px(8.0)).flex_wrap();
    for theme in ToastTheme::ALL {
        actions = actions.child(theme_button(theme, state.clone(), cx));
    }
    let mobile_host = host.clone();
    let rtl_host = host.clone();
    let update_host = host.clone();
    let clear_host = host.clone();
    let details_host = host.clone();
    let mobile_state = state.clone();
    let controls = h_flex()
        .items_center()
        .gap(px(12.0))
        .flex_wrap()
        .child(
            Button::new("toast-update")
                .label("Override last toast")
                .size(ButtonSize::L)
                .disabled(!can_update)
                .on_click(move |_, _, cx| {
                    if let Some(id) = &last {
                        update_host.update(cx, |host, cx| {
                            host.update(
                                id,
                                |toast| {
                                    toast
                                        .title("Export complete")
                                        .description("The exported file is ready to open.")
                                        .no_auto_hide()
                                },
                                cx,
                            );
                        });
                    }
                }),
        )
        .child(
            Button::new("toast-clear")
                .label("Remove all toasts")
                .size(ButtonSize::L)
                .view(ButtonView::OutlinedDanger)
                .on_click(move |_, _, cx| clear_host.update(cx, ToasterHost::clear)),
        )
        .child(
            Button::new("toast-with-details")
                .label("Create toast with details")
                .size(ButtonSize::L)
                .on_click(move |_, _, cx| {
                    let details = cx.new(|_| ToastDetails::default());
                    details_host.update(cx, |host, cx| {
                        host.push(Toast::info("Export submitted").content_view(details), cx);
                    });
                }),
        )
        .child(
            Switch::new("toast-mobile")
                .label("Mobile layout")
                .checked(mobile)
                .on_change(move |mobile, _, cx| {
                    mobile_host.update(cx, |host, cx| host.set_mobile(mobile, cx));
                    mobile_state.update(cx, |state, cx| {
                        state.mobile = Some(mobile);
                        cx.notify();
                    });
                }),
        )
        .child(
            Switch::new("toast-rtl")
                .label("Right-to-left layout")
                .checked(rtl)
                .on_change(move |rtl, _, cx| {
                    rtl_host.update(cx, |host, cx| host.set_rtl(rtl, cx));
                    state.update(cx, |state, cx| {
                        state.rtl = Some(rtl);
                        cx.notify();
                    });
                }),
        );

    v_flex()
        .gap(px(20.0))
        .child(actions)
        .child(controls)
        .child(host)
        .child(div().h(px(320.0)))
}

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "toast-playground",
        title: "Toast (Playground)",
    },
];

const PROMOTION_STYLE: &str = include_str!("../../../../assets/gravity/toaster-custom.css");
const DYNAMIC_CONTENT: [&str; 4] = [
    "Lorem ipsum dolor sit amet.",
    "Corporis, neque. Adipisci, atque!",
    "Excepturi cumque dicta, et a repellat culpa totam minus vero. Dicta soluta earum sapiente explicabo commodi pariatur nulla eius.",
    "Lorem ipsum dolor sit amet, consectetur adipisicing elit. Corporis, neque.",
];

struct ToasterStory {
    updates: HashMap<ToastId, gpui::Task<()>>,
    host: Entity<ToasterHost>,
    last: Option<ToastId>,
}

impl ToasterStory {
    fn new(cx: &mut Context<Self>) -> Self {
        let host = Toaster::host(cx);
        host.update(cx, ToasterHost::clear);
        cx.observe(&host, |story, host, cx| {
            let host = host.read(cx);
            story.updates.retain(|id, _| host.has(id));
            if story.last.as_ref().is_some_and(|id| !host.has(id)) {
                story.last = None;
                cx.notify();
            }
        })
        .detach();
        Self {
            host,
            last: None,
            updates: HashMap::new(),
        }
    }

    fn push(&mut self, toast: Toast, cx: &mut Context<Self>) -> ToastId {
        let id = self.host.update(cx, |host, cx| host.push(toast, cx));
        self.last = Some(id.clone());
        cx.notify();
        id
    }
}

struct Promotion;

impl Render for Promotion {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let colors = &cx.theme().color;
        let rtl = gravity_uikit::theme::direction(cx).is_rtl();
        h_flex()
            .w_full()
            .flex_wrap()
            .items_start()
            .gap(px(16.0))
            .when(rtl, gpui::Styled::flex_row_reverse)
            .child(
                div()
                    .flex_shrink_0()
                    .child(Icon::new(IconName::CircleCheck).size(px(86.0))),
            )
            .child(
                v_flex()
                    .debug_selector(|| "promotion-text".into())
                    .flex_grow_1()
                    .flex_basis(px(200.))
                    .min_w_0()
                    .max_w_full()
                    .when(rtl, gpui::Styled::text_right)
                    .child(
                        div()
                            .mb(px(8.0))
                            .font_weight(FontWeight::MEDIUM)
                            .text_size(px(17.0))
                            .line_height(px(24.0))
                            .child("Keep track of alerts"),
                    )
                    .child(
                        div()
                            .text_color(colors.text_primary)
                            .child("Try to view alerts in mobile app."),
                    )
                    .child(
                        div()
                            .text_color(colors.text_primary)
                            .child("You may set up push-notifications to prevent missing."),
                    )
                    .child(
                        div()
                            .mt(px(16.0))
                            .text_color(colors.text_secondary)
                            .child("Point the camera at the QR-code."),
                    ),
            )
    }
}

impl Render for ToasterStory {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let palette = window
            .use_keyed_state("toaster-promotion-palette", cx, |_, _| {
                ImportedTheme::parse(PROMOTION_STYLE, &[]).expect("bundled Toaster palette")
            })
            .read(cx)
            .theme(cx.theme().mode);
        let border = palette.color.base_brand.into();
        let rtl = gravity_uikit::theme::direction(cx).is_rtl();
        v_flex()
            .w_full()
            .py(px(13.0))
            .when_else(rtl, |col| col.items_end().pr(px(20.0)), |col| col.items_start().pl(px(20.0)))
            .gap(px(13.0))
            .children(ToastTheme::ALL.map(|theme| {
                theme_trigger(theme, cx).max_width_full().on_click(cx.listener(move |demo, _, _, cx| {
                    demo.push(create_theme_toast(theme), cx);
                }))
            }))
            .child(
                Button::new("toast-create-custom")
                    .label("Create custom toast")
                    .size(ButtonSize::L)
                    .max_width_full()
                    .view(ButtonView::Outlined)
                    .on_click(cx.listener(move |demo, _, _, cx| {
                        let contents = cx.new(|_| Promotion);
                        demo.push(
                            Toast::normal("")
                                .content_view(contents)
                                .style_overrides(ToastStyleOverrides {
                                    width: Some(px(450.0)),
                                    border: Some((px(2.0), border)),
                                    corner_radius: Some(px(4.0)),
                                }),
                            cx,
                        );
                    })),
            )
            .child(
                Button::new("toast-create-long")
                    .label("Create toast with long content")
                    .size(ButtonSize::L)
                    .max_width_full()
                    .view(ButtonView::Outlined)
                    .on_click(cx.listener(|demo, _, _, cx| {
                        let title = "Lorem ipsum dolor sit amet consectetur adipisicing elit.";
                        demo.push(
                            Toast::danger(title)
                                .description("Excepturi cumque dicta, et a repellat culpa totam minus vero, error ducimus nesciunt? Dicta soluta earum sapiente explicabo commodi pariatur nulla eius?")
                                .action(ToastAction::new(title, |_, _| {}).remove_after_click(false)),
                            cx,
                        );
                    })),
            )
            .child(
                Button::new("toast-create-updating")
                    .label("Create dynamically updating toast")
                    .size(ButtonSize::L)
                    .max_width_full()
                    .on_click(cx.listener(|demo, _, window, cx| {
                        let id = demo.push(Toast::normal("Updating Toast").description(DYNAMIC_CONTENT[0]), cx);
                        let host = demo.host.downgrade();
                        let key = id.clone();
                        let task = window.spawn(cx, async move |cx| {
                            for content in DYNAMIC_CONTENT.into_iter().cycle().skip(1) {
                                cx.background_executor().timer(Duration::from_millis(75)).await;
                                let active = host.update(cx, |host, cx| {
                                    if !host.has(&id) {
                                        return false;
                                    }
                                    host.update(&id, |toast| toast.description(content), cx);
                                    true
                                }).unwrap_or(false);
                                if !active {
                                    break;
                                }
                            }
                        });
                        demo.updates.insert(key, task);
                    })),
            )
            .child(
                Button::new("toast-story-override")
                    .label("Override last toast")
                    .size(ButtonSize::L)
                    .max_width_full()
                    .disabled(self.last.is_none())
                    .on_click(cx.listener(|demo, _, _, cx| {
                        if let Some(id) = &demo.last {
                            demo.updates.remove(id);
                            demo.host.update(cx, |host, cx| {
                                host.update(id, |toast| {
                                    toast
                                        .title("Here is information not about payments at all...")
                                        .description("Lorem ipsum dolor sit amet, consectetur adipisicing elit. Corporis, neque.")
                                        .actions([ToastAction::new("Action 1", |_, _| {}).remove_after_click(false)])
                                }, cx);
                            });
                        }
                    })),
            )
            .child(
                Button::new("toast-story-singleton")
                    .label("Add toast via Toaster API")
                    .size(ButtonSize::L)
                    .max_width_full()
                    .on_click(|_, _, cx| {
                        Toaster::push(cx, Toast::normal("Singleton Toast")
                            .description("This toast was added through the global Toaster API."));
                    }),
            )
            .child(
                Button::new("toast-story-clear")
                    .label("Remove all toasts")
                    .size(ButtonSize::L)
                    .max_width_full()
                    .view(ButtonView::OutlinedDanger)
                    .on_click(cx.listener(|demo, _, _, cx| {
                        demo.host.update(cx, ToasterHost::clear);
                        demo.updates.clear();
                        demo.last = None;
                        cx.notify();
                    })),
            )
            .child(self.host.clone())
    }
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    match id {
        "default" => div().child(
            window.use_keyed_state("toaster-default-example", cx, |_, cx| ToasterStory::new(cx)),
        ),
        "toast-playground" => {
            div().child(
                window.use_keyed_state("toast-playground-example", cx, |_, cx| playground(cx)),
            )
        }
        _ => unreachable!(),
    }
}

fn playground(cx: &mut Context<ToasterHost>) -> ToasterHost {
    let mut host = ToasterHost::new(cx);
    host.push(
        Toast::danger("deleniti illo antepono benevolentia adiuvo")
            .description(
                "Aegrus dens suscipit. Vos mollitia ventito nostrum esse utilis ustilo quia.",
            )
            .actions([
                ToastAction::new("cibus", |_, _| {})
                    .view(ButtonView::Outlined)
                    .remove_after_click(false),
                ToastAction::new("currus", |_, _| {})
                    .view(ButtonView::Flat)
                    .remove_after_click(false),
            ])
            .no_auto_hide(),
        cx,
    );
    host
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn custom_toast_fits_narrow_and_wide_windows(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (_, cx) = cx.add_window_view(|_, cx| ToasterStory::new(cx));
    cx.simulate_resize(gpui::size(px(220.), px(740.)));
    cx.run_until_parked();
    let button = cx.debug_bounds("button-toast-create-updating").unwrap();
    assert!(button.right() <= px(220.), "{button:?}");
    let custom = cx.debug_bounds("button-toast-create-custom").unwrap();
    cx.simulate_click(custom.center(), Default::default());
    cx.run_until_parked();
    cx.executor().advance_clock(Duration::from_millis(650));
    for width in [220., 700.] {
        cx.simulate_resize(gpui::size(px(width), px(740.)));
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let text = cx.debug_bounds("promotion-text").unwrap();
        let toast = cx.debug_bounds("toast-surface-0").unwrap();
        assert!(
            text.left() >= toast.left() && text.right() <= toast.right(),
            "{text:?} {toast:?}"
        );
        if width < 450. {
            assert!(text.top() >= toast.top() + px(86.));
        } else {
            assert!(text.top() < toast.top() + px(86.));
        }
    }
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn overriding_a_live_toast_stops_only_its_updates(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (story, cx) = cx.add_window_view(|_, cx| ToasterStory::new(cx));
    cx.simulate_resize(gpui::size(px(900.), px(740.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, selector: &'static str| {
        let button = cx.debug_bounds(selector).unwrap();
        cx.simulate_click(button.center(), Default::default());
        cx.run_until_parked();
    };
    click(cx, "button-toast-create-updating");
    click(cx, "button-toast-create-updating");
    cx.update(|_, cx| assert_eq!(story.read(cx).updates.len(), 2));
    click(cx, "button-toast-story-override");
    cx.executor().advance_clock(Duration::from_millis(150));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let story = story.read(cx);
        assert_eq!(story.updates.len(), 1);
        assert!(!story.updates.contains_key(story.last.as_ref().unwrap()));
        assert_eq!(story.host.read(cx).len(), 2);
    });
    cx.executor().advance_clock(Duration::from_secs(5));
    cx.run_until_parked();
    cx.update(|_, cx| {
        let story = story.read(cx);
        assert!(story.last.is_none());
        assert!(story.updates.is_empty());
    });
    click(cx, "button-toast-create-updating");
    cx.executor().advance_clock(Duration::from_millis(650));
    cx.update(|window, _| window.refresh());
    cx.run_until_parked();
    click(cx, "toast-close-area-2");
    cx.update(|_, cx| {
        let story = story.read(cx);
        assert!(story.last.is_none());
        assert!(story.updates.is_empty());
    });
}
