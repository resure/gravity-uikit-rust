use std::{sync::LazyLock, time::Duration};

use gpui::{App, Context, Entity, IntoElement, Render, Styled, Task, Window, div, prelude::*, px};
use gpui::{Focusable as _, SharedString};
use gravity_uikit::{
    ListVirtualization, Suggest, SuggestOption, SuggestWidth, Text, TextArea, TextColor,
    TextInputSize, TextInputState, TextVariant, TextWhiteSpace, TextWordBreak, prelude::*,
};

use super::ExampleInfo;

const PLANETS: [(&str, &str); 12] = [
    ("Earth", "Our home planet"),
    ("Europa", "Icy moon of Jupiter"),
    ("Jupiter", "Largest planet in the Solar System"),
    ("Mars", "The red planet"),
    ("Mercury", "Closest planet to the Sun"),
    ("Moon", "Earth's natural satellite"),
    ("Neptune", "Farthest known planet"),
    ("Pluto", "Dwarf planet in the Kuiper belt"),
    ("Saturn", "Famous for its ring system"),
    ("Sun", "G-type main-sequence star"),
    ("Uranus", "Ice giant with tilted axis"),
    ("Venus", "Hottest planet in the Solar System"),
];

const SUPPORT_REPLIES: [&str; 3] = [
    "Please describe the steps that led to the error, the result you expected, and what appeared instead.",
    "Try signing in from a private browser window. If the error returns, include your browser version and the time it happened.",
    "Check your spam folder for the reset email. If it is missing, confirm that you are using the address associated with your account.",
];

#[derive(Clone, Copy)]
enum Story {
    Default,
    Custom,
    Virtual,
    Long,
}

struct Search {
    input: Entity<TextInputState>,
    story: Story,
    rows: usize,
    page: Option<Task<()>>,
}

impl Search {
    fn new(story: Story, cx: &mut Context<Self>) -> Self {
        Self {
            input: cx.new(TextInputState::empty),
            story,
            rows: 80,
            page: None,
        }
    }

    fn options(&self, query: &str) -> Vec<SuggestOption> {
        match self.story {
            Story::Long => SUPPORT_REPLIES
                .into_iter()
                .filter(|reply| reply.to_lowercase().contains(query))
                .map(SuggestOption::new)
                .collect(),
            Story::Virtual => (1..=self.rows)
                .map(|index| format!("Option {index:03}"))
                .filter(|label| label.to_lowercase().contains(query))
                .map(|option| SuggestOption::new(option))
                .collect(),
            _ => planet_options(query, true),
        }
    }
}

impl Render for Search {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let query = self.input.read(cx).value().trim().to_lowercase();
        let options = self.options(&query);
        let option_count = options.len();
        let input = self.input.clone();
        let changed = cx.weak_entity();
        let selected = changed.clone();
        let more = changed.clone();
        let suggest = Suggest::new("search", input.clone())
            .options(options)
            .configure_input(|input| {
                input
                    .placeholder("Search astronomical bodies…")
                    .clearable(true)
            })
            .on_update(move |_, _, cx| {
                let _ = changed.update(cx, |_, cx| cx.notify());
            })
            .on_option_action(move |value, _, _, cx| {
                input.update(cx, |input, cx| input.set_value(value.as_ref(), cx));
                let _ = selected.update(cx, |_, cx| cx.notify());
            });

        match self.story {
            Story::Default => suggest,
            Story::Long => suggest
                .popup_width(SuggestWidth::Fit)
                .configure_input(|input| {
                    input
                        .placeholder("Choose a support reply…")
                        .label("Reply")
                        .hint("Required")
                        .clearable(true)
                }),
            Story::Custom => suggest
                .popup_width(SuggestWidth::Fit)
                .render_control(|control| {
                    TextArea::new("custom", control.input.clone())
                        .rows(2)
                        .placeholder("Search with a multiline input…")
                        .clearable(true)
                        .disabled(control.disabled)
                        .on_change(move |value, window, cx| control.update(value, window, cx))
                        .into_any_element()
                })
                .render_empty(|_| {
                    Some(
                        Text::new("No matching bodies")
                            .color(gravity_uikit::TextColor::Secondary)
                            .variant(TextVariant::Body1)
                            .into_any_element(),
                    )
                })
                .render_popup(move |body| {
                    body.map(|body| {
                        v_flex()
                            .min_h(px(0.0))
                            .gap(px(4.0))
                            .p(px(4.0))
                            .child(div().flex_shrink_0().child(
                                Text::new("Astronomical bodies").variant(TextVariant::Subheader2),
                            ))
                            .child(body)
                            .child(
                                div().flex_shrink_0().child(
                                    Text::new(if option_count == 1 {
                                        "1 result".to_owned()
                                    } else {
                                        format!("{option_count} results")
                                    })
                                    .variant(TextVariant::Caption2)
                                    .color(TextColor::Hint),
                                ),
                            )
                            .into_any_element()
                    })
                }),
            Story::Virtual => suggest
                .configure_input(|input| {
                    input
                        .placeholder("Search numbered options…")
                        .clearable(true)
                })
                .virtualization(ListVirtualization::default())
                .loading(self.rows < 320 && query.is_empty())
                .on_load_more(move |window, cx| {
                    let _ = more.update(cx, |search, cx| {
                        if search.page.is_some() {
                            return;
                        }
                        search.page = Some(cx.spawn_in(window, async move |search, cx| {
                            cx.background_executor()
                                .timer(Duration::from_millis(300))
                                .await;
                            let _ = search.update(cx, |search, cx| {
                                search.rows = (search.rows + 80).min(320);
                                search.page = None;
                                cx.notify();
                            });
                        }));
                    });
                }),
        }
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let examples = [
        ("suggest-default", "Search", Story::Default),
        ("suggest-custom", "Custom input and results", Story::Custom),
        ("suggest-long", "Wrapping options", Story::Long),
        (
            "suggest-virtual",
            "Virtualized results with loading",
            Story::Virtual,
        ),
    ];
    v_flex()
        .gap(px(20.0))
        .w(px(368.0))
        .max_w_full()
        .children(examples.map(|(id, label, story)| {
            let search = window.use_keyed_state(id, cx, |_, cx| Search::new(story, cx));
            v_flex()
                .gap(px(6.0))
                .child(Text::new(label).variant(TextVariant::Subheader1))
                .child(search)
        }))
}

pub(super) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "sizes",
        title: "Sizes",
    },
    ExampleInfo {
        id: "popup-width",
        title: "Popup Width",
    },
    ExampleInfo {
        id: "disabled",
        title: "Disabled",
    },
    ExampleInfo {
        id: "with-clear-button",
        title: "With Clear Button",
    },
    ExampleInfo {
        id: "with-loading",
        title: "With Loading",
    },
    ExampleInfo {
        id: "loading-states",
        title: "Loading States",
    },
    ExampleInfo {
        id: "custom-popup-content",
        title: "Custom Popup Content",
    },
    ExampleInfo {
        id: "virtualized",
        title: "Virtualized",
    },
    ExampleInfo {
        id: "long-options",
        title: "Long Options",
    },
    ExampleInfo {
        id: "custom-input",
        title: "Custom Input",
    },
];

const REPLIES: [&str; 10] = [
    "Thank you for the detailed description. We will review the information and get back to you with the next steps.\n\nPlease let us know if anything changes in the meantime.",
    "The issue has been resolved. Please try again and let us know whether everything works as expected.",
    "Thank you for your patience. Our team is investigating the issue.\n\nWe will share an update as soon as we have more information.",
    "Thank you for your feedback. We have shared your suggestions with the product team and will consider them when planning future improvements.",
    "Thank you for contacting us. Your request has been received and assigned to our support team.\n\nYou can reply to this message to add more details.",
    "Could you provide more details about your request? Please include the steps you followed, the result you expected, and what happened instead.",
    "Please attach a screenshot of the error message and tell us which browser you are using. Make sure to hide any personal information before sharing it.",
    "If you cannot access your account, please reset your password using the sign-in page.\n\nIf the reset email does not arrive, check your spam folder or contact our support team.",
    "You can update your account details in Settings. Open your profile, make the necessary changes, and select Save to apply them.",
    "As a temporary workaround, please refresh the page and try again in a private browser window. Your saved work will remain available in your account.",
];

const LONG_LAYOUTS: [(&str, ReplyLayout); 3] = [
    ("Default: wrap at spaces", ReplyLayout::Wrapped),
    ("Custom: single line with ellipsis", ReplyLayout::Ellipsis),
    (
        "Custom: preserve paragraphs and wrap long words",
        ReplyLayout::Paragraphs,
    ),
];

#[derive(Clone, Copy)]
enum ReplyLayout {
    Wrapped,
    Ellipsis,
    Paragraphs,
}

#[derive(Clone, Copy)]
enum Fixture {
    Default,
    Size(TextInputSize),
    Width(SuggestWidth, &'static str),
    Disabled,
    Clear,
    Fetch,
    Loading { more: bool },
    CustomPopup,
    Virtual,
    Long(ReplyLayout),
    CustomInput,
}

fn virtual_options(value: &str) -> Vec<SuggestOption> {
    let query = value.to_lowercase();
    VIRTUAL_OPTIONS
        .iter()
        .filter(|(_, key)| query.is_empty() || key.contains(&query))
        .map(|(label, _)| SuggestOption::new(label.clone()))
        .collect()
}

static VIRTUAL_OPTIONS: LazyLock<Vec<(SharedString, String)>> = LazyLock::new(|| {
    (0..10_000)
        .map(|index| {
            let label = format!("Option {index}");
            let key = label.to_lowercase();
            (label.into(), key)
        })
        .collect()
});

fn planet_options(query: &str, rich: bool) -> Vec<SuggestOption> {
    PLANETS
        .iter()
        .filter(|(name, note)| format!("{name} {note}").to_lowercase().contains(query))
        .map(|&(name, note)| {
            let option = SuggestOption::new(name);
            if rich {
                option.content(
                    v_flex()
                        .gap(px(2.0))
                        .p(px(4.0))
                        .child(Text::new(name))
                        .child(Text::new(note).color(TextColor::Secondary)),
                )
            } else {
                option
            }
        })
        .collect()
}

fn reply_options(query: &str, layout: ReplyLayout) -> Vec<SuggestOption> {
    REPLIES
        .into_iter()
        .filter(|reply| reply.to_lowercase().contains(query))
        .map(|reply| {
            let option = SuggestOption::new(reply);
            match layout {
                ReplyLayout::Wrapped => option,
                ReplyLayout::Ellipsis => option.content(Text::new(reply).ellipsis()),
                ReplyLayout::Paragraphs => option.content(
                    Text::new(reply)
                        .white_space(TextWhiteSpace::BreakSpaces)
                        .word_break(TextWordBreak::BreakWord),
                ),
            }
        })
        .collect()
}

struct SuggestFixture {
    fixture: Fixture,
    input: Entity<TextInputState>,
    fetch: Option<Task<()>>,
    loaded: bool,
    open: bool,
    focused: bool,
}

impl SuggestFixture {
    fn new(fixture: Fixture, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let input = cx.new(|cx| {
            let initial = if matches!(fixture, Fixture::Disabled | Fixture::Clear) {
                "Earth"
            } else {
                ""
            };
            TextInputState::new(cx, initial)
        });
        if matches!(fixture, Fixture::Default) {
            let input = input.clone();
            window.defer(cx, move |window, cx| {
                input.read(cx).focus_handle(cx).focus(window, cx)
            });
        }
        Self {
            fixture,
            input,
            fetch: None,
            loaded: false,
            open: false,
            focused: false,
        }
    }

    fn fetch(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.loaded = false;
        self.fetch = Some(cx.spawn_in(window, async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(800))
                .await;
            let _ = this.update(cx, |fixture, cx| {
                fixture.loaded = true;
                fixture.fetch = None;
                cx.notify();
            });
        }));
    }

    fn suggest(&self, cx: &Context<Self>) -> Suggest {
        let update = cx.weak_entity();
        let select = cx.weak_entity();
        Suggest::new("field", self.input.clone())
            .on_update(move |_, _, cx| {
                let _ = update.update(cx, |_, cx| cx.notify());
            })
            .on_option_action(move |value, _, _, cx| {
                let _ = select.update(cx, |this, cx| {
                    this.input
                        .update(cx, |input, cx| input.set_value(value.as_ref(), cx));
                    cx.notify();
                });
            })
    }

    fn query(&self, cx: &App) -> String {
        self.input.read(cx).value().trim().to_lowercase()
    }

    fn default_field(&self, cx: &Context<Self>) -> Suggest {
        self.suggest(cx)
            .options(planet_options(&self.query(cx), true))
            .configure_input(|input| input.placeholder("Search astronomical bodies…"))
    }

    fn sizes(&self, size: TextInputSize, cx: &Context<Self>) -> Suggest {
        self.suggest(cx)
            .size(size)
            .options(planet_options(&self.query(cx), false))
            .configure_input(|input| input.placeholder("Search…"))
    }

    fn popup_width(
        &self,
        width: SuggestWidth,
        placeholder: &'static str,
        cx: &Context<Self>,
    ) -> Suggest {
        self.suggest(cx)
            .popup_width(width)
            .options(planet_options(&self.query(cx), false))
            .configure_input(move |input| input.placeholder(placeholder))
    }

    fn disabled(&self, cx: &Context<Self>) -> Suggest {
        self.suggest(cx)
            .disabled(true)
            .configure_input(|input| input.placeholder("Disabled…"))
    }

    fn with_clear_button(&self, cx: &Context<Self>) -> Suggest {
        self.suggest(cx)
            .options(planet_options(&self.query(cx), false))
            .configure_input(|input| input.placeholder("Search…").clearable(true))
    }

    fn with_loading(&self, cx: &Context<Self>) -> Suggest {
        let story = cx.weak_entity();
        let options = if self.loaded {
            planet_options(&self.query(cx), true)
        } else {
            Vec::new()
        };
        self.suggest(cx)
            .options(options)
            .loading(self.fetch.is_some())
            .configure_input(|input| input.placeholder("Type to trigger simulated fetch…"))
            .on_update(move |_, window, cx| {
                let _ = story.update(cx, |this, cx| {
                    this.fetch(window, cx);
                    cx.notify();
                });
            })
    }

    fn loading_states(&self, more: bool, cx: &Context<Self>) -> Suggest {
        let (label, count) = if more {
            ("Loading more", 3)
        } else {
            ("Initial loading", 0)
        };
        self.suggest(cx)
            .open(true)
            .loading(true)
            .configure_input(move |input| input.accessibility_label(label))
            .options(
                PLANETS[..count]
                    .iter()
                    .map(|(name, _)| SuggestOption::new(*name)),
            )
    }

    fn custom_popup_content(&self, cx: &Context<Self>) -> Suggest {
        let options = planet_options(&self.query(cx), false);
        let option_count = options.len();
        self.suggest(cx)
            .options(options)
            .configure_input(|input| input.placeholder("Search with custom popup…"))
            .render_empty(|query| {
                Some(
                    Text::new(format!("Nothing matched “{query}”"))
                        .color(TextColor::Secondary)
                        .into_any_element(),
                )
            })
            .render_popup(move |list| {
                Some(
                    v_flex()
                        .min_h(px(0.0))
                        .gap(px(4.0))
                        .p(px(4.0))
                        .child(div().flex_shrink_0().child(
                            Text::new("Astronomical bodies").variant(TextVariant::Subheader2),
                        ))
                        .children(list)
                        .child(
                            div().flex_shrink_0().child(
                                Text::new(format!(
                                    "{option_count} result{}",
                                    if option_count == 1 { "" } else { "s" }
                                ))
                                .variant(TextVariant::Caption2)
                                .color(TextColor::Hint),
                            ),
                        )
                        .into_any_element(),
                )
            })
    }

    fn virtualized(&mut self, window: &Window, cx: &Context<Self>) -> Suggest {
        let focused = self.input.read(cx).is_focused(window);
        if focused && !self.focused {
            self.open = true;
        }
        self.focused = focused;
        let story = cx.weak_entity();
        self.suggest(cx)
            .options(virtual_options(self.input.read(cx).value()))
            .configure_input(|input| input.placeholder("Search 10,000 options…"))
            .virtualization(ListVirtualization::default())
            .open(self.open)
            .on_open_change(move |open, _, _, cx| {
                let _ = story.update(cx, |fixture, cx| {
                    fixture.open = open;
                    cx.notify();
                });
            })
    }

    fn long_options(&self, layout: ReplyLayout, cx: &Context<Self>) -> Suggest {
        self.suggest(cx)
            .popup_width(SuggestWidth::Fit)
            .options(reply_options("", layout))
            .configure_input(|input| input.placeholder("Click to compare long options"))
    }

    fn custom_input(&self, cx: &Context<Self>) -> Suggest {
        self.suggest(cx)
            .options(reply_options(&self.query(cx), ReplyLayout::Paragraphs))
            .popup_width(SuggestWidth::Fit)
            .alt_navigation(true)
            .render_control(|control| {
                TextArea::new("reply", control.input.clone())
                    .min_rows(4)
                    .max_rows(12)
                    .disabled(control.disabled)
                    .on_change(move |value, window, cx| control.update(value, window, cx))
                    .into_any_element()
            })
            .render_empty(|_| {
                Some(
                    div()
                        .p(px(8.0))
                        .child(Text::new("No matching replies").color(TextColor::Secondary))
                        .into_any_element(),
                )
            })
    }
}

impl Render for SuggestFixture {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        match self.fixture {
            Fixture::Default => self.default_field(cx),
            Fixture::Size(size) => self.sizes(size, cx),
            Fixture::Width(width, placeholder) => self.popup_width(width, placeholder, cx),
            Fixture::Disabled => self.disabled(cx),
            Fixture::Clear => self.with_clear_button(cx),
            Fixture::Fetch => self.with_loading(cx),
            Fixture::Loading { more } => self.loading_states(more, cx),
            Fixture::CustomPopup => self.custom_popup_content(cx),
            Fixture::Virtual => self.virtualized(window, cx),
            Fixture::Long(layout) => self.long_options(layout, cx),
            Fixture::CustomInput => self.custom_input(cx),
        }
    }
}

fn field(
    id: impl Into<gpui::ElementId>,
    fixture: Fixture,
    window: &mut Window,
    cx: &mut App,
) -> Entity<SuggestFixture> {
    window.use_keyed_state(id, cx, |window, cx| {
        SuggestFixture::new(fixture, window, cx)
    })
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    let row = || h_flex().when(rtl, Styled::flex_row_reverse);
    let column = v_flex().w_full();
    match id {
        "default" => column.child(field(id, Fixture::Default, window, cx)),
        "sizes" => column.gap(px(16.0)).children(TextInputSize::ALL[1..].iter().map(|&size| {
            row()
                .items_center()
                .gap(px(8.0))
                .child(div().flex_shrink_0().w(px(60.0)).child(Text::new(format!("Size: {}", size.name()))))
                .child(div().flex_1().min_w_0().child(field(("suggest-size", size as usize), Fixture::Size(size), window, cx)))
        })),
        "popup-width" => column.gap(px(16.0)).children([
            (r#"popupWidth="fit""#, SuggestWidth::Fit, "Width matches input…"),
            ("Default popup width", SuggestWidth::Natural, "Width is natural…"),
            ("popupWidth={300}", SuggestWidth::Fixed(px(300.0)), "Width is 300px…"),
        ].into_iter().enumerate().flat_map(|(index, (title, width, placeholder))| [
            Text::new(title).variant(TextVariant::Subheader2).into_any_element(),
            field(("suggest-width", index), Fixture::Width(width, placeholder), window, cx).into_any_element(),
        ])),
        "disabled" => column.child(field(id, Fixture::Disabled, window, cx)),
        "with-clear-button" => column.child(field(id, Fixture::Clear, window, cx)),
        "with-loading" => column.gap(px(8.0))
            .child(Text::new("Simulates async loading — results appear after 800 ms.").color(TextColor::Secondary))
            .child(field(id, Fixture::Fetch, window, cx)),
        "loading-states" => column.child(
            row().flex_wrap().items_start().gap(px(24.0)).min_h(px(260.0)).children([
                ("Initial loading: no options yet", false),
                ("Loading more: existing options stay visible", true),
            ].map(|(title, more)| {
                v_flex()
                    .debug_selector(move || format!("suggest-loading-{more}"))
                    .gap(px(8.0))
                    .w(px(280.0))
                    .max_w_full()
                    .flex_none()
                    .pb(px(if more { 128.0 } else { 40.0 }))
                    .child(Text::new(title))
                    .child(field(("suggest-loading", usize::from(more)), Fixture::Loading { more }, window, cx))
            })),
        ),
        "custom-popup-content" => column.child(field(id, Fixture::CustomPopup, window, cx)),
        "virtualized" => column.child(field(id, Fixture::Virtual, window, cx)),
        "long-options" => column.child(row().flex_wrap().items_start().gap(px(16.0)).children(
            LONG_LAYOUTS.into_iter().enumerate().map(|(index, (title, layout))| {
                v_flex().gap(px(8.0)).w(px(320.0)).max_w_full().child(Text::new(title))
                    .child(field(("suggest-long", index), Fixture::Long(layout), window, cx))
            }),
        )),
        "custom-input" => column.w(px(480.0)).max_w_full().gap(px(8.0))
            .child(Text::new("Click to show replies or type to filter them by their text. Alt+↑/↓ (Mac: Option+↑/↓): navigate. Alt+Enter (Mac: Option+Return): replace the entire text. Plain arrows and Enter/Return edit the text. Escape closes suggestions."))
            .child(field(id, Fixture::CustomInput, window, cx)),
        _ => unreachable!(),
    }
}

#[test]
fn virtual_suggestions_match_case_insensitively_and_preserve_spaces() {
    let matches = |query| virtual_options(query).len();
    assert_eq!(matches(""), 10_000);
    assert_eq!(matches("oPTioN 999"), 11);
    assert_eq!(matches(" 0"), 1);
    assert_eq!(matches("Option 0 "), 0);
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn loading_popups_have_space_after_resize(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    let options = crate::Options {
        section: Some("suggest".into()),
        example: Some("loading-states".into()),
        bare: true,
        ..Default::default()
    };
    let (_, cx) = cx.add_window_view(|window, cx| crate::Gallery::new(options, window, cx));
    for width in [900., 380., 300., 900.] {
        cx.simulate_resize(gpui::size(px(width), px(640.)));
        cx.run_until_parked();
        let initial = cx.debug_bounds("suggest-loading-false").unwrap();
        let more = cx.debug_bounds("suggest-loading-true").unwrap();
        assert!(more.right() <= px(width));
        if width < 400. {
            assert!(more.top() >= initial.bottom() + px(24.));
            assert!(initial.size.height >= px(90.));
        } else {
            assert_eq!(initial.top(), more.top());
            assert_eq!(more.left() - initial.right(), px(24.));
            assert_eq!(initial.size.width, px(280.));
        }
    }
}
