//! Gallery section: Select.
//!
//! Mirrors the Gravity UI Storybook "Select" stories: sizes, single selection with a clear
//! button, labels, the `clear` view, disabled/error states, multiple selection with a counter, a
//! filterable select and a popup with option groups, icons and descriptions. Two of the selects
//! start open so the screenshot captures the popup; the selection is controlled by this section's
//! demo entity.

use gpui::{App, Context, IntoElement, Render, SharedString, Window, div, prelude::*, px};

use gravity_uikit::prelude::*;
use gravity_uikit::popup::PopupPlacement;
use gravity_uikit::{
    Select, SelectGroup, SelectOption, SelectSize, SelectView, SelectWidth,
};

/// The state of the section: the selected values of the controlled selects.
struct SelectDemo {
    country: Vec<SharedString>,
    languages: Vec<SharedString>,
    open_country: Vec<SharedString>,
    open_fruit: Vec<SharedString>,
}

impl SelectDemo {
    fn new() -> Self {
        Self {
            country: vec!["ru".into()],
            languages: vec!["rust".into(), "go".into()],
            open_country: vec!["france".into()],
            open_fruit: vec!["apple".into()],
        }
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

impl Render for SelectDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let country = self.country.clone();
        let languages = self.languages.clone();
        let open_country = self.open_country.clone();
        let open_fruit = self.open_fruit.clone();

        // -- sizes -------------------------------------------------------------------------
        let mut sizes_row = h_flex().items_end().gap(px(16.0));
        for size in SelectSize::ALL {
            sizes_row = sizes_row.child(
                v_flex().gap(px(6.0)).child(caption(size.name())).child(
                    Select::new(format!("select-size-{}", size.name()))
                        .size(size)
                        .placeholder("Country")
                        .options(country_options())
                        .value(country.clone())
                        .on_change(cx.listener(
                            |this, values: &[SharedString], _window, cx| {
                                this.country = values.to_vec();
                                cx.notify();
                            },
                        )),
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
                    .on_change(cx.listener(
                        |this, values: &[SharedString], _window, cx| {
                            this.country = values.to_vec();
                            cx.notify();
                        },
                    )),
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
                        .on_change(cx.listener(
                            |_this, _values: &[SharedString], _window, _cx| {},
                        )),
                ),
            )
            .child(
                v_flex().gap(px(6.0)).child(caption("Disabled")).child(
                    Select::new("select-disabled")
                        .disabled(true)
                        .placeholder("Disabled")
                        .options(country_options())
                        .value(Vec::<SharedString>::new())
                        .on_change(cx.listener(
                            |_this, _values: &[SharedString], _window, _cx| {},
                        )),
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
                        .on_change(cx.listener(
                            |_this, _values: &[SharedString], _window, _cx| {},
                        )),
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
                            .on_change(cx.listener(
                                |_this, _values: &[SharedString], _window, _cx| {},
                            )),
                    ),
                ),
            );

        // -- multiple selection ------------------------------------------------------------
        let multiple_row = h_flex().items_end().gap(px(20.0))
            .child(
                v_flex().gap(px(6.0)).child(caption("Multiple · counter · clear")).child(
                    Select::new("select-multiple")
                        .multiple(true)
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
                v_flex().gap(px(6.0)).child(caption("Multiple (empty)")).child(
                    Select::new("select-multiple-empty")
                        .multiple(true)
                        .placeholder("Pick languages")
                        .options(language_options())
                        .value(Vec::<SharedString>::new())
                        .on_change(cx.listener(
                            |_this, _values: &[SharedString], _window, _cx| {},
                        )),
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
                        .on_change(cx.listener(
                            |_this, _values: &[SharedString], _window, _cx| {},
                        )),
                ),
            );

        // -- open popups -------------------------------------------------------------------
        let open_row = h_flex().items_start().gap(px(40.0))
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption("Groups (open)"))
                    .child(
                        Select::new("select-open-groups")
                            .default_open(true)
                            .placeholder("Country")
                            .groups(grouped_country_options())
                            .value(open_country.clone())
                            .on_change(cx.listener(
                                |this, values: &[SharedString], _window, cx| {
                                    this.open_country = values.to_vec();
                                    cx.notify();
                                },
                            )),
                    ),
            )
            .child(
                v_flex()
                    .gap(px(6.0))
                    .child(caption("Multiple (open)"))
                    .child(
                        Select::new("select-open-multiple")
                            .multiple(true)
                            .default_open(true)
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
                    .child(caption("Filterable (open)"))
                    .child(
                        Select::new("select-open-filterable")
                            .filterable(true)
                            .default_open(true)
                            .filter_placeholder("Search fruit")
                            .placeholder("Fruit")
                            .placement(PopupPlacement::BottomStart)
                            .options(fruit_options())
                            .value(open_fruit.clone())
                            .on_change(cx.listener(
                                |this, values: &[SharedString], _window, cx| {
                                    this.open_fruit = values.to_vec();
                                    cx.notify();
                                },
                            )),
                    ),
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
            .child(open_row)
            .child(div().h(px(250.0)))
    }
}

/// Renders the section content (the gallery wraps it with the section header).
pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    // The filterable selects embed the library `TextInput`; its key bindings are installed once.
    gravity_uikit::text_input::init(cx);
    window.use_keyed_state("section-select", cx, |_window, _cx| SelectDemo::new())
}
