//! Gallery section: Modal.

use gpui::{
    App, Context, IntoElement, Pixels, Render, RenderOnce, SharedString, Window, div, prelude::*,
    px,
};

use gravity_uikit::popup::PopupPlacement;
use gravity_uikit::prelude::*;
use gravity_uikit::theme::{direction, spacing};
use gravity_uikit::{
    Button, ButtonSize, ButtonView, Loader, Modal, Popup, Select, SelectOption, SelectWidth,
    TextInput, TextInputState, Toast, ToasterHost,
};

#[derive(IntoElement)]
struct DraftField;

impl RenderOnce for DraftField {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let state = window.use_keyed_state("modal-draft-state", cx, |_, cx| {
            TextInputState::new(cx, "Quarterly review")
        });
        TextInput::new("modal-draft-name", state).label("Draft name")
    }
}

#[derive(Clone, Copy, PartialEq)]
enum ModalStory {
    Default,
    PageScroll,
    PanelScroll,
    NestedScroll,
    WidePage,
    WidePanel,
    Instant,
    RetainedDraft,
    Mobile,
    BoundedMobile,
    Popup,
    Select,
    Nested,
}

struct ModalDemo {
    story: ModalStory,
    open: bool,
    popup_open: bool,
    child_open: bool,
    workspace: Vec<SharedString>,
}

fn content_width(window: &Window, cx: &App) -> Pixels {
    let width = window.viewport_size().width;
    if gravity_uikit::theme::is_mobile(cx) {
        width
    } else {
        (width - cx.theme().modal.margin * 2.).max(px(1.))
    }
}

fn padded_content(width: Pixels) -> gpui::Div {
    div()
        .py(px(100.))
        .px(((width - px(120.)) * 0.5).clamp(px(0.), px(100.)))
}

impl ModalDemo {
    fn new() -> Self {
        Self {
            story: ModalStory::Default,
            open: true,
            popup_open: false,
            child_open: false,
            workspace: vec!["design".into()],
        }
    }

    fn close(&mut self) {
        self.open = false;
        self.popup_open = false;
        self.child_open = false;
    }

    fn title(&self) -> &'static str {
        match self.story {
            ModalStory::Popup => "Modal with popup",
            ModalStory::Nested => "Modal with nested dialog",
            ModalStory::WidePage | ModalStory::WidePanel => "Wide modal content",
            ModalStory::Select => "Workspace settings",
            ModalStory::Instant => "Modal without transition",
            ModalStory::RetainedDraft => "Retained draft",
            ModalStory::Mobile | ModalStory::BoundedMobile => "Mobile modal",
            _ => "Project settings",
        }
    }

    fn settings(&self, cx: &mut Context<Self>) -> impl IntoElement {
        v_flex()
            .debug_selector(|| "modal-settings".into())
            .gap(spacing::X3)
            .p(spacing::X6)
            .child(Text::new(self.title()).variant(TextVariant::Subheader3))
            .when(
                matches!(
                    self.story,
                    ModalStory::PageScroll | ModalStory::PanelScroll | ModalStory::NestedScroll
                ),
                |content| {
                    content.children(
                        [
                            ("Profile", "Name, avatar, and contact information."),
                            ("Workspace", "Language, timezone, and workspace defaults."),
                            (
                                "Membership",
                                "Members, teams, roles, and pending invitations.",
                            ),
                            ("Permissions", "Access policies and shared resources."),
                            (
                                "Security",
                                "Sign-in methods, active sessions, and audit history.",
                            ),
                            (
                                "Notifications",
                                "Email digests, mentions, and system alerts.",
                            ),
                            (
                                "Integrations",
                                "Connected services, API keys, and webhooks.",
                            ),
                            ("Billing", "Subscription, invoices, and payment methods."),
                            (
                                "Retention",
                                "Archive inactive projects and configure data retention.",
                            ),
                            ("Exports", "Download project data for backup and migration."),
                            ("Appearance", "Change the color theme and contrast."),
                        ]
                        .map(|(title, description)| {
                            v_flex()
                                .flex_shrink_0()
                                .gap(spacing::X1)
                                .py(spacing::X3)
                                .child(Text::new(title).variant(TextVariant::Subheader2))
                                .child(Text::new(description).color(TextColor::Secondary))
                        }),
                    )
                },
            )
            .when(self.story == ModalStory::Default, |content| {
                content.child(Text::new(
                    "Project settings apply to everyone in the workspace.",
                ))
            })
            .when(self.story == ModalStory::Instant, |content| {
                content.child(Text::new("This modal opens and closes immediately."))
            })
            .when(self.story == ModalStory::RetainedDraft, |content| {
                content.child(DraftField)
            })
            .when(self.story == ModalStory::Select, |content| {
                content.child(
                    Select::new("modal-workspace")
                        .label("Workspace")
                        .width(SelectWidth::Max)
                        .options([
                            SelectOption::new("design", "Design"),
                            SelectOption::new("engineering", "Engineering"),
                            SelectOption::new("operations", "Operations"),
                        ])
                        .value(self.workspace.clone())
                        .on_change(cx.listener(|this, values: &[SharedString], _, cx| {
                            this.workspace = values.to_vec();
                            cx.notify();
                        })),
                )
            })
            .child(
                h_flex()
                    .when(direction(cx).is_rtl(), |row| row.flex_row_reverse())
                    .justify_end()
                    .child(
                        Button::new("modal-done")
                            .label(
                                if matches!(
                                    self.story,
                                    ModalStory::Instant
                                        | ModalStory::Mobile
                                        | ModalStory::BoundedMobile
                                ) {
                                    "Close"
                                } else {
                                    "Done"
                                },
                            )
                            .view(ButtonView::Action)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.close();
                                cx.notify();
                            })),
                    ),
            )
    }

    fn popup_content(&self, width: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let dismiss_popup = cx.weak_entity();
        padded_content(width).child(
            Popup::new("modal-popup")
                .open(self.popup_open)
                .placement(PopupPlacement::Top)
                .trigger(
                    Button::new("open-modal-popup")
                        .label("Open popup")
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.popup_open = !this.popup_open;
                            cx.notify();
                        })),
                )
                .on_dismiss(move |_, cx| {
                    let _ = dismiss_popup.update(cx, |this, cx| {
                        this.popup_open = false;
                        cx.notify();
                    });
                })
                .child(div().p(px(10.0)).child(Text::new("Popup content"))),
        )
    }

    fn wide_content(&self, viewport_width: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        h_flex()
            .when(direction(cx).is_rtl(), |content| content.flex_row_reverse())
            .w(viewport_width + px(200.0))
            .justify_between()
            .items_center()
            .gap(spacing::X6)
            .p(spacing::X6)
            .child(Text::new("Wide modal content"))
            .child(
                Button::new("close-wide-modal")
                    .label("Close")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.close();
                        cx.notify();
                    })),
            )
    }

    fn nested_content(&self, width: Pixels, cx: &mut Context<Self>) -> impl IntoElement {
        let close_child = cx.weak_entity();
        padded_content(width)
            .child(
                Button::new("open-child-modal")
                    .label("Open modal")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.child_open = true;
                        cx.notify();
                    })),
            )
            .child(
                Modal::new("gallery-child-modal")
                    .accessibility_label("Nested modal")
                    .open(self.child_open)
                    .on_close(move |_, cx| {
                        let _ = close_child.update(cx, |this, cx| {
                            this.child_open = false;
                            cx.notify();
                        });
                    })
                    .child(div().p(px(10.0)).child(Text::new("Modal content"))),
            )
    }
}

impl Render for ModalDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut buttons = h_flex().gap(spacing::X2).flex_wrap();
        for (story, label) in [
            (ModalStory::Default, "Open modal"),
            (ModalStory::PageScroll, "Scroll the page"),
            (ModalStory::PanelScroll, "Scroll the panel"),
            (ModalStory::NestedScroll, "Scroll panel and overlay"),
            (ModalStory::WidePage, "Scroll wide overlay"),
            (ModalStory::WidePanel, "Scroll wide panel"),
            (ModalStory::Popup, "Show modal with popup"),
            (ModalStory::Nested, "Show modal with modal"),
            (ModalStory::Select, "Show modal with select"),
            (ModalStory::Instant, "Show modal without transition"),
            (ModalStory::RetainedDraft, "Open retained draft"),
            (ModalStory::Mobile, "Show mobile modal"),
            (ModalStory::BoundedMobile, "Show smaller mobile modal"),
        ] {
            buttons = buttons.child(Button::new(label).label(label).on_click(cx.listener(
                move |this, _, _, cx| {
                    this.story = story;
                    this.open = true;
                    cx.notify();
                },
            )));
        }

        let close = cx.weak_entity();
        let width = content_width(window, cx);
        let modal = Modal::new("gallery-modal")
            .accessibility_label(self.title())
            .open(self.open)
            .on_close(move |_, cx| {
                let _ = close.update(cx, |this, cx| {
                    this.close();
                    cx.notify();
                });
            });
        let modal = match self.story {
            ModalStory::Popup => modal.child(self.popup_content(width, cx)),
            ModalStory::Nested => modal.child(self.nested_content(width, cx)),
            ModalStory::NestedScroll => modal
                .width(px(420.0).min(width))
                .height(window.viewport_size().height + px(120.0))
                .max_height(window.viewport_size().height + px(120.0))
                .scrollable(true)
                .child(self.settings(cx)),
            ModalStory::WidePage | ModalStory::WidePanel => modal
                .scrollable(self.story == ModalStory::WidePanel)
                .child(self.wide_content(window.viewport_size().width, cx)),
            _ => modal
                .width(px(420.0).min(width))
                .when(
                    matches!(self.story, ModalStory::Mobile | ModalStory::BoundedMobile),
                    |modal| modal.mobile(true),
                )
                .when(self.story == ModalStory::BoundedMobile, |modal| {
                    modal
                        .max_width(px(270.0))
                        .max_height(px(220.0))
                        .margin(px(24.0))
                        .radius(px(5.0))
                })
                .scrollable(self.story == ModalStory::PanelScroll)
                .keep_mounted(self.story == ModalStory::RetainedDraft)
                .disable_transition(self.story == ModalStory::Instant)
                .child(self.settings(cx)),
        };
        div().child(buttons).child(modal)
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-modal", cx, |_, _| ModalDemo::new())
}

pub(super) const EXAMPLES: &[super::ExampleInfo] = &[super::ExampleInfo {
    id: "default",
    title: "Default",
}];

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    debug_assert_eq!(id, "default");
    window.use_keyed_state("modal-default-story", cx, |_, cx| ModalStories::new(cx))
}

#[derive(IntoElement)]
struct StoryParagraphs;

impl RenderOnce for StoryParagraphs {
    fn render(self, _: &mut Window, _: &mut App) -> impl IntoElement {
        v_flex()
            .flex_shrink_0()
            .w_full()
            .debug_selector(|| "large-modal-body".into())
            .children(
                include_str!("../../../../assets/gravity/modal-story-paragraphs.txt")
                    .lines()
                    .map(|paragraph| div().p(px(10.0)).child(Text::new(paragraph))),
            )
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum ModalPreview {
    Small,
    Large,
    Toast,
    Popup,
    Nested,
    Dynamic,
    Instant,
}

impl ModalPreview {
    fn title(self) -> &'static str {
        match self {
            Self::Small => "Small modal",
            Self::Large => "Large modal",
            Self::Toast => "Modal with toast",
            Self::Popup => "Modal with popup",
            Self::Nested => "Modal with nested dialog",
            Self::Dynamic => "Modal with dynamic content",
            Self::Instant => "Modal without transition",
        }
    }

    fn label(self) -> &'static str {
        match self {
            Self::Small => "Show small modal",
            Self::Large => "Show large modal",
            Self::Toast => "Show modal with toast",
            Self::Popup => "Show modal with popup",
            Self::Nested => "Show modal with modal",
            Self::Dynamic => "Show modal with dynamic content",
            Self::Instant => "Show modal without transition",
        }
    }
}

struct ModalStories {
    active: Option<ModalPreview>,
    child_open: bool,
    phase: u8,
    timer: Option<gpui::Task<()>>,
    toaster: gpui::Entity<ToasterHost>,
    next_toast: u64,
}

impl ModalStories {
    fn new(cx: &mut Context<Self>) -> Self {
        Self {
            active: None,
            child_open: false,
            phase: 0,
            timer: None,
            toaster: cx.new(|cx| ToasterHost::new(cx)),
            next_toast: 0,
        }
    }

    const ALL: [ModalPreview; 7] = [
        ModalPreview::Small,
        ModalPreview::Large,
        ModalPreview::Toast,
        ModalPreview::Popup,
        ModalPreview::Nested,
        ModalPreview::Dynamic,
        ModalPreview::Instant,
    ];

    fn open(&mut self, preview: ModalPreview, cx: &mut Context<Self>) {
        self.active = Some(preview);
        if preview == ModalPreview::Dynamic {
            self.phase = 0;
            self.timer = Some(cx.spawn(async |story, cx| {
                for phase in [1, 2] {
                    cx.background_executor()
                        .timer(std::time::Duration::from_secs(2))
                        .await;
                    if story
                        .update(cx, |story, cx| {
                            story.phase = phase;
                            cx.notify();
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            }));
        }
        cx.notify();
    }

    fn close(&mut self, cx: &mut Context<Self>) {
        self.active = None;
        self.child_open = false;
        self.timer = None;
        cx.notify();
    }

    fn dynamic_content(&self, width: Pixels) -> gpui::Div {
        v_flex()
            .w(px(280.0).min(width))
            .p(px(40.0))
            .gap(spacing::X6)
            .child(Text::new("This is a dynamic modal content"))
            .when(self.phase >= 1, |content| {
                content.children(
                    [
                        "Content loaded",
                        "This is the description",
                        "More content to come",
                    ]
                    .map(Text::new),
                )
            })
            .when(self.phase < 2, |content| {
                content.child(
                    h_flex()
                        .justify_center()
                        .child(Loader::new("modal-dynamic-loader")),
                )
            })
            .when(self.phase == 2, |content| {
                content.children(
                    [
                        "Second part loaded",
                        "This is the description part 1",
                        "This is the description part 2",
                        "This is the description part 3",
                        "No more content to load",
                    ]
                    .map(Text::new),
                )
            })
    }

    fn modal(&self, preview: ModalPreview, window: &Window, cx: &mut Context<Self>) -> Modal {
        let close = cx.entity();
        let width = content_width(window, cx);
        let modal = Modal::new(format!("modal-story-{}", preview.label()))
            .accessibility_label(preview.title())
            .open(self.active == Some(preview))
            .on_close(move |_, cx| close.update(cx, Self::close));
        let simple_content = || div().p(px(10.0)).child(Text::new("Modal content"));
        match preview {
            ModalPreview::Small => modal.child(simple_content()),
            ModalPreview::Large => modal
                .width(width)
                .child(StoryParagraphs),
            ModalPreview::Toast => modal.child(padded_content(width).child(
                Button::new("modal-story-create-toast")
                    .label("Create toast")
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.next_toast += 1;
                        let id = format!("modal-story-toast-{}", this.next_toast);
                        this.toaster.update(cx, |host, cx| {
                            host.push(
                                Toast::normal("Tempus statua adnuo")
                                    .id(id)
                                    .description("Vulgo thesaurus consuasor numquam claudeo. Dignissimos aetas adfero derideo alienus."),
                                cx,
                            );
                        });
                    })),
            )),
            ModalPreview::Popup => {
                let dismiss = cx.entity();
                modal.child(padded_content(width).child(
                    Popup::new("modal-story-inner-popup")
                        .open(self.active == Some(preview) && self.child_open)
                        .placement(PopupPlacement::Top)
                        .trigger(
                            Button::new("modal-story-open-popup")
                                .label("Open popup")
                                .on_click(cx.listener(|story, _, _, cx| {
                                    story.child_open = !story.child_open;
                                    cx.notify();
                                })),
                        )
                        .on_dismiss(move |_, cx| dismiss.update(cx, |story, cx| {
                            story.child_open = false;
                            cx.notify();
                        }))
                        .child(div().p(px(10.0)).child(Text::new("Popup content"))),
                ))
            }
            ModalPreview::Nested => {
                let dismiss = cx.entity();
                modal.child(
                    padded_content(width)
                        .child(
                            Button::new("modal-story-open-child")
                                .label("Open modal")
                                .on_click(cx.listener(|story, _, _, cx| {
                                    story.child_open = true;
                                    cx.notify();
                                })),
                        )
                        .child(
                            Modal::new("modal-story-inner-modal").accessibility_label("Nested modal")
                                .open(self.active == Some(preview) && self.child_open)
                                .on_close(move |_, cx| dismiss.update(cx, |story, cx| {
                                    story.child_open = false;
                                    cx.notify();
                                }))
                                .child(simple_content()),
                        ),
                )
            }
            ModalPreview::Dynamic => modal.child(self.dynamic_content(width)),
            ModalPreview::Instant => modal.disable_transition(true).child(
                v_flex()
                    .max_w(px(420.0).min(width))
                    .gap(spacing::X6)
                    .p(spacing::X6)
                    .child(Text::new(preview.title()).variant(TextVariant::Subheader3))
                    .child(Text::new(
                        "This modal opens and closes immediately. It contains a title, body text, and a close button.",
                    ))
                    .child(h_flex().justify_end().child(
                        Button::new("modal-story-close-instant")
                            .label("Close")
                            .size(ButtonSize::L)
                            .on_click(cx.listener(|story, _, _, cx| story.close(cx))),
                    )),
            ),
        }
    }
}

impl Render for ModalStories {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let mut content = v_flex().max_w_full().items_center().gap(spacing::X3);
        for preview in Self::ALL {
            content = content.child(
                Button::new(preview.label())
                    .max_width_full()
                    .label(preview.label())
                    .tooltip(move |window, cx| {
                        gravity_uikit::Tooltip::new(preview.label()).build(window, cx)
                    })
                    .on_click(cx.listener(move |story, _, _, cx| story.open(preview, cx))),
            );
        }
        div()
            .max_w_full()
            .child(content)
            .children(Self::ALL.map(|preview| self.modal(preview, window, cx)))
            .child(self.toaster.clone())
    }
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn modal_settings_resize_and_close(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (demo, cx) = cx.add_window_view(|_, _| ModalDemo::new());
    for width in [800., 320., 800., 320.] {
        cx.simulate_resize(gpui::size(px(width), px(530.)));
        cx.run_until_parked();
        let body = cx.debug_bounds("modal-settings").unwrap();
        assert_eq!(body.size.width, px((width - 40.).min(420.)));
        assert!((body.center().x - px(width / 2.)).abs() <= px(1.));
    }
    cx.executor()
        .advance_clock(std::time::Duration::from_millis(200));
    cx.update(|window, cx| window.simulate_next_frame(cx));
    cx.run_until_parked();
    let body = cx.debug_bounds("modal-settings").unwrap();
    cx.simulate_click(
        gpui::point(body.right() - px(46.), body.bottom() - px(36.)),
        Default::default(),
    );
    assert!(!cx.read(|cx| demo.read(cx).open));
}

#[cfg(test)]
fn settle_modal(cx: &mut gpui::VisualTestContext) {
    cx.run_until_parked();
    for _ in 0..3 {
        cx.executor()
            .advance_clock(std::time::Duration::from_millis(200));
        cx.update(|window, cx| window.simulate_next_frame(cx));
        cx.run_until_parked();
    }
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn modal_triggers_fit_and_open_in_narrow_previews(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (page, cx) = cx.add_window_view(|_, cx| ModalStories::new(cx));
    cx.simulate_resize(gpui::size(px(170.), px(530.)));
    settle_modal(cx);
    for (preview, selector) in ModalStories::ALL.into_iter().zip([
        "button-Show small modal",
        "button-Show large modal",
        "button-Show modal with toast",
        "button-Show modal with popup",
        "button-Show modal with modal",
        "button-Show modal with dynamic content",
        "button-Show modal without transition",
    ]) {
        let bounds = cx.debug_bounds(selector).unwrap();
        assert!(
            bounds.left() >= px(0.) && bounds.right() <= px(170.),
            "{selector} {bounds:?}"
        );
        cx.simulate_click(bounds.center(), Default::default());
        settle_modal(cx);
        assert!(
            cx.read(|cx| page.read(cx).active == Some(preview)),
            "{selector}"
        );
        cx.simulate_keystrokes("escape");
        settle_modal(cx);
    }
}

#[cfg(test)]
#[gpui::test]
fn modal_previews_dismiss_on_escape(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (page, cx) = cx.add_window_view(|_, cx| ModalStories::new(cx));
    cx.simulate_resize(gpui::size(px(320.), px(530.)));
    for preview in ModalStories::ALL {
        cx.update(|_, cx| page.update(cx, |page, cx| page.open(preview, cx)));
        settle_modal(cx);
        assert!(cx.read(|cx| page.read(cx).active == Some(preview)));
        cx.simulate_keystrokes("escape");
        settle_modal(cx);
        assert!(
            cx.read(|cx| page.read(cx).active.is_none() && page.read(cx).timer.is_none()),
            "{}",
            preview.label()
        );
    }
}

#[cfg(test)]
#[gpui::test]
#[ignore]
fn modal_closed_cost(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (page, cx) = cx.add_window_view(|_, cx| ModalStories::new(cx));
    cx.update(|window, cx| {
        page.update(cx, |page, cx| {
            let mut samples = Vec::new();
            for _ in 0..501 {
                let start = std::time::Instant::now();
                std::hint::black_box(page.render(window, cx));
                samples.push(start.elapsed());
            }
            samples.sort();
            eprintln!("closed median {:?} p95 {:?}", samples[250], samples[475]);
        })
    });
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn modal_large_story_scrolls_to_both_edges(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (page, cx) = cx.add_window_view(|_, cx| ModalStories::new(cx));
    cx.simulate_resize(gpui::size(px(320.), px(530.)));
    cx.run_until_parked();
    assert!(cx.debug_bounds("large-modal-body").is_none());
    cx.update(|_, cx| page.update(cx, |page, cx| page.open(ModalPreview::Large, cx)));
    cx.run_until_parked();
    settle_modal(cx);
    let body = cx.debug_bounds("large-modal-body").unwrap();
    assert_eq!(body.top(), px(20.));
    assert!(body.bottom() > px(530.));
    cx.simulate_keystrokes("end");
    cx.run_until_parked();
    assert_eq!(
        cx.debug_bounds("large-modal-body").unwrap().bottom(),
        px(510.)
    );
    cx.simulate_keystrokes("home");
    cx.run_until_parked();
    assert_eq!(cx.debug_bounds("large-modal-body").unwrap(), body);
}

#[cfg(test)]
#[gpui::test]
fn modal_nested_keyboard_restores_trigger_focus(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (page, cx) = cx.add_window_view(|_, cx| ModalStories::new(cx));
    cx.simulate_resize(gpui::size(px(320.), px(530.)));
    for preview in [ModalPreview::Nested, ModalPreview::Popup] {
        cx.update(|_, cx| page.update(cx, |page, cx| page.open(preview, cx)));
        settle_modal(cx);
        cx.update(|window, cx| gravity_uikit::overlay::traverse_focus(window, cx, false));
        cx.run_until_parked();
        let trigger = cx.update(|window, cx| window.focused(cx).unwrap());
        cx.simulate_keystrokes("enter");
        settle_modal(cx);
        assert!(
            cx.read(|cx| page.read(cx).child_open),
            "{}",
            preview.label()
        );
        cx.simulate_keystrokes("escape");
        settle_modal(cx);
        assert!(
            cx.read(|cx| !page.read(cx).child_open && page.read(cx).active == Some(preview)),
            "{}",
            preview.label()
        );
        assert!(
            cx.update(|window, _| trigger.is_focused(window)),
            "{}",
            preview.label()
        );
        cx.simulate_keystrokes("escape");
        settle_modal(cx);
        assert!(cx.read(|cx| page.read(cx).active.is_none()));
    }
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn modal_preview_accessible_names(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (page, cx) = cx.add_window_view(|_, cx| ModalStories::new(cx));
    cx.simulate_accessibility_activation();
    let tree = |cx: &mut gpui::VisualTestContext| {
        cx.update(|window, _| window.debug_a11y_tree_json())
            .unwrap()
    };
    for preview in ModalStories::ALL {
        cx.update(|_, cx| page.update(cx, |page, cx| page.open(preview, cx)));
        settle_modal(cx);
        let name = format!(r#""label": "{}""#, preview.title());
        assert!(tree(cx).contains(&name), "{name}");
        if preview == ModalPreview::Nested {
            cx.update(|window, cx| gravity_uikit::overlay::traverse_focus(window, cx, false));
            cx.simulate_keystrokes("enter");
            settle_modal(cx);
            let child = r#""label": "Nested modal""#;
            assert!(tree(cx).contains(child));
            cx.simulate_keystrokes("escape");
            settle_modal(cx);
            assert!(!tree(cx).contains(child));
            assert!(tree(cx).contains(&name));
        }
        cx.simulate_keystrokes("escape");
        settle_modal(cx);
        assert!(!tree(cx).contains(r#""role": "Dialog""#));
    }
}
