//! Gallery section: Select.
//!
//! Mirrors the Gravity UI Storybook "Select" stories: sizes, single selection with a clear
//! button, labels, the `clear` view, disabled/error states, multiple selection with a counter, a
//! filterable select, grouped options, and the mobile bottom sheet.

#[path = "select_stories.rs"]
mod stories;
pub(super) use stories::{EXAMPLES, example};

use std::time::Duration;

use gpui::{
    App, Context, IntoElement, Render, SharedString, Task, TextAlign, Window, div, prelude::*, px,
};

use gravity_uikit::popup::PopupPlacement;
use gravity_uikit::prelude::*;
use gravity_uikit::theme::direction;
use gravity_uikit::{
    Direction, Select, SelectErrorPlacement, SelectGroup, SelectOption, SelectSize, SelectView,
    SelectVirtualization, SelectWidth, TextInputPin,
};

/// The state of the section: the selected values of the controlled selects.
struct SelectDemo {
    country: Vec<SharedString>,
    languages: Vec<SharedString>,
    open_country: Vec<SharedString>,
    open_fruit: Vec<SharedString>,
    workspace: Vec<SharedString>,
    loaded_workspaces: u32,
    workspace_page: Option<Task<()>>,
}

const PAGED_WORKSPACE_COUNT: u32 = 144;

impl SelectDemo {
    fn new() -> Self {
        Self {
            country: vec!["ru".into()],
            languages: vec!["rust".into(), "go".into()],
            open_country: vec!["france".into()],
            open_fruit: vec!["apple".into()],
            workspace: vec!["Workspace 232".into()],
            loaded_workspaces: 0,
            workspace_page: None,
        }
    }

    fn load_workspace_page(&mut self, cx: &mut Context<Self>) {
        if self.workspace_page.is_some() || self.loaded_workspaces == PAGED_WORKSPACE_COUNT {
            return;
        }

        self.workspace_page = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(550))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.loaded_workspaces = (this.loaded_workspaces + 36).min(PAGED_WORKSPACE_COUNT);
                this.workspace_page = None;
                cx.notify();
            });
        }));
    }
}

fn caption(text: &'static str) -> Text {
    Text::new(text)
        .variant(TextVariant::Subheader3)
        .color(TextColor::Secondary)
}

fn country_options() -> Vec<SelectOption> {
    vec![
        SelectOption::new("ru", "Russia").icon(IconName::Globe),
        SelectOption::new("kz", "Kazakhstan").icon(IconName::Globe),
        SelectOption::new("us", "United States")
            .icon(IconName::Globe)
            .disabled(true),
    ]
}

fn language_options() -> Vec<SelectOption> {
    vec![
        SelectOption::new("rust", "Rust"),
        SelectOption::new("go", "Go"),
        SelectOption::new("ts", "TypeScript"),
        SelectOption::new("python", "Python"),
    ]
}

fn language_typeahead_groups() -> [SelectGroup; 2] {
    [
        SelectGroup::new("Languages").options([
            SelectOption::new("go", "Go"),
            SelectOption::new("python", "Python"),
        ]),
        SelectGroup::new("Other languages").options([
            SelectOption::new("r", "R").disabled(true),
            SelectOption::new("ruby", "Ruby"),
            SelectOption::new("rust", "Rust"),
        ]),
    ]
}

fn grouped_country_options() -> Vec<SelectGroup> {
    vec![
        SelectGroup::new("Europe").options([
            SelectOption::new("germany", "Germany"),
            SelectOption::new("france", "France"),
            SelectOption::new("italy", "Italy").disabled(true),
        ]),
        SelectGroup::new("Asia").options([
            SelectOption::new("japan", "Japan"),
            SelectOption::new("china", "China"),
        ]),
    ]
}

fn fruit_options() -> Vec<SelectOption> {
    vec![
        SelectOption::new("apple", "Apple").description("A crisp pomaceous fruit"),
        SelectOption::new("orange", "Orange").description("A citrus fruit"),
        SelectOption::new("banana", "Banana").description("A long yellow berry"),
        SelectOption::new("grape", "Grape").description("A small sweet fruit"),
    ]
}

fn workspace_options(range: std::ops::RangeInclusive<u32>) -> impl Iterator<Item = SelectOption> {
    range.map(|index| {
        let name = format!("Workspace {index}");
        let option = SelectOption::new(name.clone(), name).disabled(index == 231);
        if index % 5 == 0 {
            option.description("With project notes").height(px(48.0))
        } else {
            option
        }
    })
}

impl Render for SelectDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let country = self.country.clone();
        let languages = self.languages.clone();
        let open_country = self.open_country.clone();
        let open_fruit = self.open_fruit.clone();

        // -- sizes -------------------------------------------------------------------------
        let mut sizes_row = h_flex().flex_wrap().items_end().gap(px(16.0));
        for size in SelectSize::ALL {
            sizes_row = sizes_row.child(
                v_flex().gap(px(6.0)).child(caption(size.name())).child(
                    Select::new(format!("select-size-{}", size.name()))
                        .size(size)
                        .placeholder("Country")
                        .options(country_options())
                        .value(country.clone())
                        .on_change(cx.listener(|this, values: &[SharedString], _window, cx| {
                            this.country = values.to_vec();
                            cx.notify();
                        })),
                ),
            );
        }

        // -- states ------------------------------------------------------------------------
        let states_row = h_flex().flex_wrap().items_end().gap(px(20.0)).child(
            v_flex().gap(px(6.0)).child(caption("Clear + label")).child(
                Select::new("select-clear")
                    .label("Country")
                    .placeholder("Country")
                    .has_clear(true)
                    .options(country_options())
                    .value(country.clone())
                    .on_change(cx.listener(|this, values: &[SharedString], _window, cx| {
                        this.country = values.to_vec();
                        cx.notify();
                    })),
            ),
        );
        let states_row = states_row
            .child(
                v_flex().gap(px(6.0)).child(caption("View clear")).child(
                    Select::new("select-view-clear")
                        .view(SelectView::Clear)
                        .placeholder("No border")
                        .options(language_options())
                        .value(Vec::<SharedString>::new())
                        .on_change(cx.listener(|_this, _values: &[SharedString], _window, _cx| {})),
                ),
            )
            .child(
                v_flex().gap(px(6.0)).child(caption("Disabled")).child(
                    Select::new("select-disabled")
                        .disabled(true)
                        .placeholder("Disabled")
                        .options(country_options())
                        .value(Vec::<SharedString>::new())
                        .on_change(cx.listener(|_this, _values: &[SharedString], _window, _cx| {})),
                ),
            )
            .child(
                v_flex().gap(px(6.0)).child(caption("Error + hint")).child(
                    Select::new("select-error")
                        .error("Choose a country")
                        .hint("Required field")
                        .placeholder("Country")
                        .options(country_options())
                        .value(Vec::<SharedString>::new())
                        .on_change(cx.listener(|_this, _values: &[SharedString], _window, _cx| {})),
                ),
            )
            .child(
                v_flex().gap(px(6.0)).child(caption("Width max")).child(
                    div().w(px(180.0)).child(
                        Select::new("select-width-max")
                            .width(SelectWidth::Max)
                            .placeholder("Full width")
                            .options(language_options())
                            .value(Vec::<SharedString>::new())
                            .on_change(
                                cx.listener(|_this, _values: &[SharedString], _window, _cx| {}),
                            ),
                    ),
                ),
            );

        // -- multiple selection ------------------------------------------------------------
        let multiple_row = h_flex()
            .flex_wrap()
            .items_end()
            .gap(px(20.0))
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption("Multiple · filter · clear"))
                    .child(
                        Select::new("select-multiple")
                            .multiple(true)
                            .filterable(true)
                            .has_counter(true)
                            .has_clear(true)
                            .label("Languages")
                            .placeholder("Pick languages")
                            .options(language_options())
                            .value(languages.clone())
                            .on_change(cx.listener(
                                |this, values: &[SharedString], _window, cx| {
                                    this.languages = values.to_vec();
                                    cx.notify();
                                },
                            )),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption("Type “rus” to find Rust"))
                    .child(
                        Select::new("select-typeahead")
                            .multiple(true)
                            .placeholder("Pick languages")
                            .groups(language_typeahead_groups()),
                    ),
            )
            .child(
                v_flex().gap(px(6.0)).child(caption("Filterable")).child(
                    Select::new("select-filterable")
                        .filterable(true)
                        .filter_placeholder("Search languages")
                        .placeholder("Pick languages")
                        .options(language_options())
                        .value(Vec::<SharedString>::new())
                        .on_change(cx.listener(|_this, _values: &[SharedString], _window, _cx| {})),
                ),
            );

        // -- open popups -------------------------------------------------------------------
        let option_examples = h_flex()
            .flex_wrap()
            .items_start()
            .gap(px(40.0))
            .child(
                v_flex().gap(px(6.0)).child(caption("Groups")).child(
                    Select::new("select-open-groups")
                        .placeholder("Country")
                        .groups(grouped_country_options())
                        .value(open_country.clone())
                        .on_change(cx.listener(|this, values: &[SharedString], _window, cx| {
                            this.open_country = values.to_vec();
                            cx.notify();
                        })),
                ),
            )
            .child(
                v_flex().gap(px(6.0)).child(caption("Multiple")).child(
                    Select::new("select-open-multiple")
                        .multiple(true)
                        .placeholder("Pick languages")
                        .options(language_options())
                        .value(languages.clone())
                        .on_change(cx.listener(|this, values: &[SharedString], _window, cx| {
                            this.languages = values.to_vec();
                            cx.notify();
                        })),
                ),
            )
            .child(
                v_flex().gap(px(6.0)).child(caption("Filterable")).child(
                    Select::new("select-open-filterable")
                        .filterable(true)
                        .filter_placeholder("Search fruit")
                        .placeholder("Fruit")
                        .placement(PopupPlacement::BottomStart)
                        .options(fruit_options())
                        .value(open_fruit.clone())
                        .on_change(cx.listener(|this, values: &[SharedString], _window, cx| {
                            this.open_fruit = values.to_vec();
                            cx.notify();
                        })),
                ),
            );

        let load_next = cx.listener(|this, _: &(), _, cx| this.load_workspace_page(cx));
        let load_first = cx.listener(|this, open: &bool, _, cx| {
            if *open && this.loaded_workspaces == 0 {
                this.load_workspace_page(cx);
            }
        });
        let paged_workspaces = Select::new("select-paged-workspaces")
            .placeholder("Workspace")
            .virtualization(SelectVirtualization::default())
            .options(workspace_options(1..=self.loaded_workspaces))
            .loading(self.loaded_workspaces < PAGED_WORKSPACE_COUNT)
            .on_load_more(move |window, cx| load_next(&(), window, cx))
            .on_open_change(move |open, window, cx| load_first(&open, window, cx));

        let theme = cx.theme();
        let rtl = direction(cx) == Direction::Rtl;
        let popup_clipping = h_flex().flex_wrap().gap(px(16.0)).children(
            [("Window popup", false), ("Inline popup", true)].map(|(label, inline)| {
                v_flex().gap(px(6.0)).child(caption(label)).child(
                    div()
                        .relative()
                        .w(px(220.0))
                        .max_w_full()
                        .h(px(86.0))
                        .p(px(8.0))
                        .overflow_hidden()
                        .border_1()
                        .border_color(theme.color.line_generic)
                        .rounded(theme.radius.s)
                        .flex()
                        .when(rtl, |frame| frame.justify_end())
                        .child(
                            Select::new(if inline {
                                "select-inline-popup"
                            } else {
                                "select-window-popup"
                            })
                            .mobile(false)
                            .inline(inline)
                            .placeholder("Choose a language")
                            .width(SelectWidth::Fixed(px(160.0)))
                            .popup_width(px(158.0))
                            .options(language_options()),
                        ),
                )
            }),
        );

        v_flex()
            .gap(px(20.0))
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption("Sizes s / m / l / xl"))
                    .child(sizes_row),
            )
            .child(states_row)
            .child(multiple_row)
            .child(popup_clipping)
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption("Virtualized list"))
                    .child(
                        Select::new("select-workspace")
                            .virtualization(SelectVirtualization::default())
                            .filterable(true)
                            .placeholder("Workspace")
                            .filter_placeholder("Find a workspace")
                            .render_empty_options(|query, _| {
                                div()
                                    .child(format!("No workspaces match “{query}”"))
                                    .into_any_element()
                            })
                            .groups([
                                SelectGroup::new("Personal").options(workspace_options(1..=180)),
                                SelectGroup::new("Shared").options(workspace_options(181..=360)),
                            ])
                            .value(self.workspace.clone())
                            .on_change(cx.listener(
                                |this, values: &[SharedString], _window, cx| {
                                    this.workspace = values.to_vec();
                                    cx.notify();
                                },
                            )),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption("Load more"))
                    .child(paged_workspaces),
            )
            .child(
                v_flex().gap(px(6.0)).child(caption("Mobile sheet")).child(
                    h_flex()
                        .flex_wrap()
                        .gap(px(12.0))
                        .child(
                            Select::new("select-mobile-language")
                                .label("Language")
                                .mobile(true)
                                .has_clear(true)
                                .default_value(["go"])
                                .groups(language_typeahead_groups()),
                        )
                        .child(
                            Select::new("select-mobile-multiple")
                                .label("Languages")
                                .mobile(true)
                                .multiple(true)
                                .has_counter(true)
                                .filterable(true)
                                .default_value(["python"])
                                .options(language_options()),
                        ),
                ),
            )
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption("Joined controls"))
                    .child(
                        h_flex()
                            .child(
                                Select::new("select-pin-first")
                                    .pin(TextInputPin::RoundBrick)
                                    .options(country_options())
                                    .default_value(["ru"]),
                            )
                            .child(
                                Select::new("select-pin-last")
                                    .pin(TextInputPin::ClearRound)
                                    .options(language_options())
                                    .default_value(["rust"]),
                            ),
                    ),
            )
            .child(
                Select::new("select-error-inside")
                    .label("Language")
                    .options(language_options())
                    .default_value(["rust"])
                    .error("A validation error has occurred")
                    .error_placement(SelectErrorPlacement::Inside),
            )
            .child(option_examples)
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption("Right to left").align(TextAlign::Right))
                    .child(
                        ThemeProvider::new(cx.theme().clone())
                            .id("select-rtl-scope")
                            .direction(Direction::Rtl)
                            .flex()
                            .justify_end()
                            .child(
                                Select::new("select-rtl")
                                    .width(SelectWidth::Fixed(px(220.0)))
                                    .label("اللغة")
                                    .placeholder("اختر اللغات")
                                    .multiple(true)
                                    .has_clear(true)
                                    .has_counter(true)
                                    .default_value(["ar"])
                                    .groups([SelectGroup::new("اللغات").options([
                                        SelectOption::new("ar", "العربية").icon(IconName::Globe),
                                        SelectOption::new("he", "עברית").icon(IconName::Globe),
                                        SelectOption::new("en", "English").icon(IconName::Globe),
                                    ])]),
                            ),
                    ),
            )
    }
}

/// Renders the section content (the gallery wraps it with the section header).
pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // The filterable selects embed the library `TextInput`; its key bindings are installed once.
    gravity_uikit::text_input::init(cx);
    window.use_keyed_state("section-select", cx, |_window, _cx| SelectDemo::new())
}
