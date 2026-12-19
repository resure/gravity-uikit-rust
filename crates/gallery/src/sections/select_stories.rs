use gpui::{
    App, Div, ElementId, Entity, Hsla, IntoElement, Pixels, SharedString, Window, div, prelude::*,
    px,
};
use gravity_uikit::prelude::*;
use gravity_uikit::theme::spacing;
use gravity_uikit::{
    Button, ButtonSize, ButtonView, ButtonWidth, Dialog, Icon, PopupPlacement, Select,
    SelectErrorPlacement, SelectGroup, SelectOption, SelectVirtualization, SelectWidth, Tooltip,
};

use crate::imported_theme::ImportedTheme;
use crate::sections::ExampleInfo;

pub(in crate::sections) const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "popup-width",
        title: "Popup Width",
    },
    ExampleInfo {
        id: "use-select-options",
        title: "Use Select Options",
    },
    ExampleInfo {
        id: "form",
        title: "Form",
    },
    ExampleInfo {
        id: "with-action-buttons",
        title: "With Action Buttons",
    },
    ExampleInfo {
        id: "simple",
        title: "Simple",
    },
    ExampleInfo {
        id: "nullable-values",
        title: "Nullable Values",
    },
    ExampleInfo {
        id: "with-groups",
        title: "With Groups",
    },
    ExampleInfo {
        id: "with-disabled-options",
        title: "With Disabled Options",
    },
    ExampleInfo {
        id: "with-user-options",
        title: "With User Options",
    },
    ExampleInfo {
        id: "with-mobile-custom-options",
        title: "With Mobile Custom Options",
    },
    ExampleInfo {
        id: "with-user-selected-options",
        title: "With User Selected Options",
    },
    ExampleInfo {
        id: "with-selection-summary",
        title: "With Selection Summary",
    },
    ExampleInfo {
        id: "with-user-control-and-native-custom-icon",
        title: "With User Control And Native Custom Icon",
    },
    ExampleInfo {
        id: "with-user-control-and-custom-placement",
        title: "With User Control And Custom Placement",
    },
    ExampleInfo {
        id: "with-virtualized-list",
        title: "With Virtualized List",
    },
    ExampleInfo {
        id: "with-custom-renderer-and-tooltip-at-disabled-item",
        title: "With Custom Renderer And Tooltip At Disabled Item",
    },
    ExampleInfo {
        id: "with-custom-filter-section",
        title: "With Custom Filter Section",
    },
    ExampleInfo {
        id: "with-custom-popup",
        title: "With Custom Popup",
    },
    ExampleInfo {
        id: "with-outside-error",
        title: "With Outside Error",
    },
    ExampleInfo {
        id: "with-inside-error",
        title: "With Inside Error",
    },
    ExampleInfo {
        id: "with-counter",
        title: "With Counter",
    },
    ExampleInfo {
        id: "with-custom-counter",
        title: "With Custom Counter",
    },
];

const VALIDATION_ERROR: &str = "A validation error has occurred";
const CUSTOM_PALETTE: &str = include_str!("../../../../assets/gravity/select-custom.css");

fn row(cx: &App, gap: Pixels) -> Div {
    h_flex()
        .when(gravity_uikit::theme::direction(cx).is_rtl(), |row| {
            row.flex_row_reverse()
        })
        .items_start()
        .gap(gap)
}

fn local<T: Default + 'static>(id: &str, window: &mut Window, cx: &mut App) -> Entity<T> {
    window.use_keyed_state(ElementId::Name(id.to_owned().into()), cx, |_, _| {
        T::default()
    })
}

fn update_selection(state: &Entity<Vec<SharedString>>, selection: &[SharedString], cx: &mut App) {
    state.update(cx, |current, cx| {
        current.clear();
        current.extend_from_slice(selection);
        cx.notify();
    });
}

fn numbered(
    range: std::ops::RangeInclusive<u32>,
    spaced: bool,
) -> impl Iterator<Item = SelectOption> {
    range.map(move |i| {
        let label = if spaced {
            format!("Value {i}")
        } else {
            format!("Value{i}")
        };
        SelectOption::new(format!("val{i}"), label)
    })
}

fn select_dialog(result: Entity<Option<String>>, cx: &App) -> Dialog {
    let message = result.read(cx).clone();
    Dialog::new("select-result")
        .open(message.is_some())
        .caption("Select")
        .body(Text::new(message.unwrap_or_default()))
        .on_close(move |_, cx| {
            result.update(cx, |value, cx| {
                *value = None;
                cx.notify();
            });
        })
}

fn submit(result: &Entity<Option<String>>, message: String, cx: &mut App) {
    result.update(cx, |value, cx| {
        *value = Some(message);
        cx.notify();
    });
}

fn form(window: &mut Window, cx: &mut App) -> Div {
    let value = local::<Vec<SharedString>>("select-form-value", window, cx);
    let result = local::<Option<String>>("select-form-result", window, cx);
    let select = Select::new("select-form-field")
        .options(numbered(1..=4, false))
        .value(value.read(cx).clone())
        .on_change({
            let value = value.clone();
            move |selection, _, cx| update_selection(&value, selection, cx)
        });
    let dialog = select_dialog(result.clone(), cx);
    v_flex()
        .items_start()
        .gap(px(13.0))
        .child(
            row(cx, spacing::X2)
                .items_center()
                .child(Text::new("Value:"))
                .child(select),
        )
        .child(
            row(cx, spacing::X2)
                .child(
                    Button::new("select-submit")
                        .label("Submit")
                        .view(ButtonView::Action)
                        .on_click({
                            let value = value.clone();
                            move |_, _, cx| {
                                let payload = value
                                    .read(cx)
                                    .iter()
                                    .map(|entry| ("value", entry.as_ref()))
                                    .collect::<Vec<_>>();
                                submit(&result, serde_json::to_string(&payload).unwrap(), cx);
                            }
                        }),
                )
                .child(
                    Button::new("select-reset")
                        .label("Reset")
                        .on_click(move |_, _, cx| update_selection(&value, &[], cx)),
                ),
        )
        .child(dialog)
}

fn use_select_options(window: &mut Window, cx: &mut App) -> Select {
    let state = local::<Vec<SharedString>>("select-all-values", window, cx);
    let query = local::<String>("select-all-filter", window, cx);
    let selected = state.read(cx).clone();
    let entries = (1..=8)
        .map(|i| format!("val{i}").into())
        .collect::<Vec<SharedString>>();
    let needle = query.read(cx).to_lowercase();
    let visible = entries
        .iter()
        .enumerate()
        .filter(|(i, _)| format!("value {}", i + 1).contains(&needle))
        .map(|(_, entry)| entry.clone())
        .collect::<Vec<_>>();
    let all = selected.len() == entries.len();
    let all_visible = !selected.is_empty() && visible.iter().all(|entry| selected.contains(entry));
    Select::new("select-all")
        .filter(query.read(cx).clone())
        .multiple(true)
        .filterable(true)
        .filter_placeholder("")
        .groups([
            SelectGroup::new("Group 1").options(numbered(1..=4, true)),
            SelectGroup::new("Group 2").options(numbered(5..=8, true)),
        ])
        .value(selected.clone())
        .on_filter_change({
            let query = query.clone();
            move |text, _, cx| {
                query.update(cx, |value, cx| {
                    value.clear();
                    value.push_str(text);
                    cx.notify();
                });
            }
        })
        .on_open_change(move |open, _, cx| {
            if !open {
                query.update(cx, |value, cx| {
                    value.clear();
                    cx.notify();
                });
            }
        })
        .on_change({
            let state = state.clone();
            move |selection, _, cx| update_selection(&state, selection, cx)
        })
        .render_popup(move |parts, _| {
            let select_visible = Button::new("select-all-visible")
                .label(if all_visible {
                    "Deselect all visible"
                } else {
                    "Select all visible"
                })
                .disabled(visible.is_empty())
                .width(ButtonWidth::Max)
                .on_click({
                    let state = state.clone();
                    move |_, _, cx| {
                        let next = if all_visible {
                            selected
                                .iter()
                                .filter(|entry| !visible.contains(entry))
                                .cloned()
                                .collect::<Vec<_>>()
                        } else {
                            visible.clone()
                        };
                        update_selection(&state, &next, cx);
                    }
                });
            let select_all = Button::new("select-all-toggle")
                .label(if all { "Deselect all" } else { "Select all" })
                .width(ButtonWidth::Max)
                .on_click(move |_, _, cx| {
                    update_selection(&state, if all { &[] } else { &entries }, cx);
                });
            v_flex()
                .gap(spacing::X1)
                .children(parts.filter)
                .child(
                    v_flex()
                        .px(spacing::X1)
                        .gap(spacing::X1)
                        .child(select_visible)
                        .child(select_all),
                )
                .child(parts.list)
                .into_any_element()
        })
}

#[derive(Default)]
struct ActionSelection {
    open: bool,
    committed: Vec<SharedString>,
    pending: Vec<SharedString>,
}

fn action_select(
    id: &str,
    cancel: bool,
    result: Entity<Option<String>>,
    window: &mut Window,
    cx: &mut App,
) -> Select {
    let state = local::<ActionSelection>(id, window, cx);
    Select::new(id.to_owned())
        .options(numbered(1..=4, true))
        .width(SelectWidth::Fixed(px(300.0)))
        .match_popup_width()
        .filterable(true)
        .filter_placeholder("")
        .multiple(true)
        .open(state.read(cx).open)
        .value(state.read(cx).pending.clone())
        .on_change({
            let state = state.clone();
            move |selection, _, cx| {
                state.update(cx, |value, cx| {
                    value.pending = selection.to_vec();
                    cx.notify();
                });
            }
        })
        .on_open_change({
            let state = state.clone();
            move |open, _, cx| {
                state.update(cx, |state, cx| {
                    state.open = open;
                    if !open {
                        state.pending.clone_from(&state.committed);
                    }
                    cx.notify();
                });
            }
        })
        .render_popup({
            let id = id.to_owned();
            move |parts, cx| {
                let dismiss = parts.dismiss_handler();
                let close = parts.dismiss_handler();
                let apply = Button::new(format!("{id}-apply"))
                    .label("Apply")
                    .view(ButtonView::Action)
                    .size(ButtonSize::L)
                    .width(ButtonWidth::Max)
                    .on_click(move |_, window, cx| {
                        let payload = state.update(cx, |state, cx| {
                            state.committed.clone_from(&state.pending);
                            cx.notify();
                            state
                                .committed
                                .iter()
                                .map(|entry| entry.to_string())
                                .collect::<Vec<_>>()
                        });
                        dismiss(window, cx);
                        submit(&result, serde_json::to_string(&payload).unwrap(), cx);
                    });
                let footer = row(cx, spacing::X2)
                    .debug_selector(|| format!("{id}-footer"))
                    .p(spacing::X2)
                    .border_t_1()
                    .border_color(cx.theme().color.line_generic)
                    .when(cancel, |footer| {
                        footer.child(
                            div().flex_1().child(
                                Button::new(format!("{id}-cancel"))
                                    .label("Cancel")
                                    .size(ButtonSize::L)
                                    .width(ButtonWidth::Max)
                                    .on_click(move |_, window, cx| close(window, cx)),
                            ),
                        )
                    })
                    .child(div().flex_1().child(apply));
                v_flex()
                    .children(parts.filter)
                    .child(parts.list)
                    .child(footer)
                    .into_any_element()
            }
        })
}

fn actions(window: &mut Window, cx: &mut App) -> Div {
    let result = local::<Option<String>>("select-actions-result", window, cx);
    let first = action_select("select-actions-apply", false, result.clone(), window, cx);
    let second = action_select("select-actions-cancel", true, result.clone(), window, cx);
    row(cx, spacing::X10)
        .flex_wrap()
        .py(px(5.0))
        .child(first)
        .child(second)
        .child(select_dialog(result, cx))
}

fn nullable(cx: &App) -> Div {
    let cases = [
        ("'' with an option: a value", Some(""), true),
        ("'' without an option: no value", None, false),
        ("null without an option: no value", None, false),
        ("0 without an option: a value", Some("0"), false),
        ("['', 'a']: the counter shows 1", Some("a"), false),
    ];
    v_flex()
        .gap(spacing::X2)
        .children(
            cases
                .into_iter()
                .enumerate()
                .map(|(index, (label, value, any))| {
                    let control = Select::new(format!("nullable-{index}"))
                        .multiple(true)
                        .has_counter(true)
                        .has_clear(true)
                        .placeholder("Letter")
                        .width(SelectWidth::Fixed(px(200.0)))
                        .options(any.then(|| SelectOption::new("", "Any")))
                        .options([SelectOption::new("a", "A"), SelectOption::new("b", "B")])
                        .default_value(value);
                    row(cx, spacing::X2)
                        .items_center()
                        .child(control)
                        .child(Text::new(label).color(TextColor::Secondary))
                }),
        )
}

fn palette(window: &mut Window, cx: &mut App) -> [Hsla; 8] {
    let palette = window.use_keyed_state("select-story-palette", cx, |_, _| {
        ImportedTheme::parse(CUSTOM_PALETTE, &[]).expect("bundled Select palette")
    });
    let colors = palette.read(cx).theme(cx.theme().mode).color;
    [
        colors.text_positive,
        colors.text_danger,
        colors.text_misc,
        colors.text_utility,
        colors.text_warning,
        colors.text_brand,
        colors.text_secondary,
        colors.text_info,
    ]
    .map(Into::into)
}

fn colored_options(
    range: std::ops::RangeInclusive<u32>,
    colors: [Hsla; 8],
) -> impl Iterator<Item = SelectOption> {
    range.map(move |i| {
        let label = format!("Value{}", if i > 4 { i - 2 } else { i });
        let option = SelectOption::new(format!("val{i}"), label.clone()).height(px(22.0));
        option.content(div().text_color(colors[i as usize - 1]).child(label))
    })
}

fn user_options(window: &mut Window, cx: &mut App) -> Select {
    let colors = palette(window, cx);
    Select::new("with-user-options")
        .placeholder("Values")
        .options(colored_options(1..=4, colors))
        .group(
            SelectGroup::new("Group")
                .height(px(32.))
                .options(colored_options(5..=6, colors)),
        )
}

fn user_selected_options(window: &mut Window, cx: &mut App) -> Select {
    let colors = palette(window, cx);
    Select::new("with-user-selected-options")
        .placeholder("Values")
        .options(colored_options(1..=4, colors))
        .render_selection(move |values, labels, cx| {
            row(cx, px(6.0))
                .children(values.iter().zip(labels).map(|(value, label)| {
                    let index = value
                        .strip_prefix("val")
                        .and_then(|suffix| suffix.parse::<usize>().ok())
                        .unwrap_or(1)
                        - 1;
                    div().text_color(colors[index]).child(label.clone())
                }))
                .into_any_element()
        })
}

fn mobile_custom_options(window: &mut Window, cx: &mut App) -> Div {
    let selects = [false, true].map(|multiple| {
        let id = if multiple {
            "select-mobile-multi"
        } else {
            "select-mobile-single"
        };
        let value = local::<Vec<SharedString>>(id, window, cx);
        let current = value.read(cx).clone();
        let colors = &cx.theme().color;
        let options = [
            ("js", "JavaScript"),
            ("python", "Python"),
            ("ruby", "Ruby"),
            ("rust", "Rust"),
        ]
        .map(|(language, label)| {
            let selected = current.iter().any(|value| value.as_ref() == language);
            let indicator = div()
                .size(px(14.0))
                .flex_shrink_0()
                .rounded(if multiple { px(4.0) } else { px(7.0) })
                .flex()
                .items_center()
                .justify_center()
                .border_1()
                .border_color(colors.line_generic)
                .when(selected, |indicator| {
                    indicator
                        .bg(colors.base_brand)
                        .border_color(colors.base_brand)
                })
                .when(selected && multiple, |indicator| {
                    indicator.child(
                        Icon::new(IconName::Check)
                            .size(px(12.0))
                            .color(colors.text_brand_contrast),
                    )
                })
                .when(selected && !multiple, |indicator| {
                    indicator.child(
                        div()
                            .size(px(4.0))
                            .rounded(px(2.0))
                            .bg(colors.text_brand_contrast),
                    )
                });
            SelectOption::new(language, label).height(px(48.0)).content(
                row(cx, spacing::X2)
                    .items_center()
                    .child(indicator)
                    .child(label),
            )
        });
        Select::new(id)
            .placeholder("Values")
            .label("Language")
            .multiple(multiple)
            .mobile(true)
            .hide_option_selection(true)
            .options(options)
            .value(current)
            .on_change(move |selection, _, cx| update_selection(&value, selection, cx))
    });
    row(cx, spacing::X2).children(selects)
}

fn custom_icon() -> Select {
    let control = Button::new("select-user-control").label("User control");
    Select::new("with-user-control-and-native-custom-icon")
        .trigger(control.view(ButtonView::Action).focusable(false))
        .default_value(["val2"])
        .has_clear(true)
        .clear_icon(IconName::TrashBin)
        .options(numbered(1..=2, false))
        .option(SelectOption::new("val3", "\\"))
        .option(SelectOption::new("val4", "Value4"))
}

fn custom_placement() -> Select {
    let control = Button::icon("select-user-placement", IconName::Plus);
    Select::new("with-user-control-and-custom-placement")
        .trigger(control.view(ButtonView::Action).focusable(false))
        .placement(PopupPlacement::Bottom)
        .options(numbered(1..=4, false))
        .option(SelectOption::new("val5", "Some long value"))
}

#[derive(Default)]
struct MatchOptions {
    case_sensitive: bool,
    whole_word: bool,
    matcher: std::rc::Rc<std::cell::RefCell<OptionMatcher>>,
}

#[derive(Default)]
struct OptionMatcher {
    query: String,
    case_sensitive: bool,
    whole_word: bool,
    regex: Option<regex::Regex>,
}

impl OptionMatcher {
    fn matches(
        &mut self,
        label: &str,
        query: &str,
        case_sensitive: bool,
        whole_word: bool,
    ) -> bool {
        if query.is_empty() {
            return true;
        }
        if self.query != query
            || self.case_sensitive != case_sensitive
            || self.whole_word != whole_word
        {
            query.clone_into(&mut self.query);
            self.case_sensitive = case_sensitive;
            self.whole_word = whole_word;
            let literal = regex::escape(query);
            let pattern = if whole_word {
                format!(r"\b{literal}\b")
            } else {
                literal
            };
            self.regex = regex::RegexBuilder::new(&pattern)
                .case_insensitive(!case_sensitive)
                .build()
                .ok();
        }
        self.regex
            .as_ref()
            .is_some_and(|regex| regex.is_match(label))
    }
}

#[test]
fn custom_matcher_tracks_query_case_and_word_boundaries() {
    let mut matcher = OptionMatcher::default();
    assert!(matcher.matches("Value 1", "val", false, false));
    assert!(!matcher.matches("Value 1", "val", true, false));
    assert!(matcher.matches("value", "val", true, false));
    assert!(!matcher.matches("value", "val", true, true));
    assert!(matcher.matches("val 1", "val", true, true));
    assert!(!matcher.matches("val", "v.l", true, true));
    assert!(matcher.matches("val", "", true, true));
}

fn custom_filter(window: &mut Window, cx: &mut App) -> Select {
    let config = local::<MatchOptions>("select-match-options", window, cx);
    let matcher = config.read(cx).matcher.clone();
    let case_sensitive = config.read(cx).case_sensitive;
    let whole_word = config.read(cx).whole_word;
    Select::new("select-custom-filter")
        .placeholder("Values")
        .filterable(true)
        .filter_placeholder("")
        .options([
            SelectOption::new("val1", "Value 1"),
            SelectOption::new("val2", "val"),
            SelectOption::new("val3", "Value"),
            SelectOption::new("val4", "value"),
        ])
        .filter_option(move |option, filter| {
            matcher
                .borrow_mut()
                .matches(option.label(), filter, case_sensitive, whole_word)
        })
        .render_popup(move |parts, cx| {
            let match_case = Button::new("select-match-case")
                .label("Ab")
                .selected(case_sensitive)
                .on_click({
                    let config = config.clone();
                    move |_, _, cx| {
                        config.update(cx, |value, cx| {
                            value.case_sensitive = !value.case_sensitive;
                            cx.notify();
                        });
                    }
                });
            let whole_word = Button::new("select-match-word")
                .label("ab")
                .selected(whole_word)
                .on_click(move |_, _, cx| {
                    config.update(cx, |value, cx| {
                        value.whole_word = !value.whole_word;
                        cx.notify();
                    });
                });
            v_flex()
                .gap(spacing::X1)
                .children(parts.filter)
                .child(
                    row(cx, px(2.0))
                        .px(spacing::X1)
                        .child(match_case)
                        .child(whole_word),
                )
                .child(parts.list)
                .into_any_element()
        })
}

fn heading(title: &'static str) -> impl IntoElement {
    Text::new(title).variant(TextVariant::Header1)
}

fn width_select(id: &str, long: bool, virtualized: bool, width: SelectWidth) -> Select {
    let count = if virtualized { 100 } else { 4 };
    Select::new(id.to_owned())
        .width(width)
        .options((0..count).map(|i| {
            let label = if long {
                ["Value"; 50].join(&i.to_string())
            } else {
                format!("V{i}")
            };
            SelectOption::new(label.clone(), label)
        }))
        .when(virtualized, |select| {
            select.virtualization(SelectVirtualization::default())
        })
}

fn width_showcase(cx: &App) -> Div {
    let narrow = SelectWidth::Fixed(px(50.0));
    let broad = SelectWidth::Fixed(px(300.0));
    let max = SelectWidth::Max;
    let width_pair = |left_label, left: Select, right_label, right: Select| {
        row(cx, spacing::X10)
            .flex_wrap()
            .child(v_flex().child(Text::new(left_label)).child(left))
            .child(v_flex().child(Text::new(right_label)).child(right))
    };
    v_flex()
        .gap(px(8.0))
        .child(
            div()
                .my(px(12.0))
                .child(heading("Static width (props.popupWidth)")),
        )
        .child(width_select("width-static-small", true, false, narrow).popup_width(px(200.0)))
        .child(width_select("width-static-full", true, false, max).popup_width(px(200.0)))
        .child(
            div()
                .my(px(12.0))
                .child(heading("Short values. Adjust to Control width")),
        )
        .child(width_select("width-short-broad", false, false, broad))
        .child(width_select("width-short-full", false, false, max))
        .child(div().my(px(12.0)).child(heading("Modes default/fit")))
        .child(width_pair(
            "Extra long values. DEFAULT (apply max-width: 90vw)",
            width_select("width-long-default", true, false, broad),
            "Short values. DEFAULT",
            width_select("width-short-default", false, false, narrow),
        ))
        .child(
            v_flex()
                .child(Text::new("Extra long values. DEFAULT Fullscreen"))
                .child(width_select("width-long-full", true, false, max)),
        )
        .child(
            div()
                .mt(px(12.0))
                .text_center()
                .child("Enclosed with 100px margin container"),
        )
        .child(
            div()
                .mx(px(100.0))
                .bg(cx.theme().color.base_generic)
                .child(width_pair(
                    "Extra long values. FIT",
                    width_select("width-long-fit", true, false, broad).match_popup_width(),
                    "Short values. FIT",
                    width_select("width-short-fit", false, false, narrow).match_popup_width(),
                )),
        )
        .child(
            v_flex()
                .child(Text::new("Extra long values. FIT. Fullscreen"))
                .child(width_select("width-fit-full", true, false, max).match_popup_width()),
        )
        .child(div().my(px(12.0)).child(heading("Virtualized")))
        .child(width_pair(
            "Extra long values. DEFAULT. Not works for virtualized.",
            width_select("width-virtual-long", true, true, broad),
            "Short values. DEFAULT. Virtualized (use predefined width: 100px)",
            width_select("width-virtual-short", false, true, narrow),
        ))
        .child(width_pair(
            "Extra long values. FIT. Virtualized",
            width_select("width-virtual-long-fit", true, true, broad).match_popup_width(),
            "Short values. FIT. Virtualized",
            width_select("width-virtual-short-fit", false, true, narrow).match_popup_width(),
        ))
        .child(div().my(px(12.0)).child(heading("Multi")))
        .child(div().child(Text::new("Keep popup width while picking")))
        .child(width_select("width-multi", false, false, SelectWidth::Auto).multiple(true))
}

fn default_select() -> Select {
    Select::new("default")
        .options((1..=4).map(|i| SelectOption::new(format!("val{i}"), format!("Value{i}"))))
}

fn simple_select() -> Select {
    Select::new("simple")
        .placeholder("Values")
        .options((1..=4).map(|i| SelectOption::new(format!("val{i}"), format!("Value{i}"))))
}

fn grouped_select() -> Select {
    Select::new("with-groups")
        .placeholder("Values")
        .groups((1..=3).map(|i| {
            SelectGroup::new(format!("Group {i}")).options(numbered(i * 2 - 1..=i * 2, false))
        }))
}

fn disabled_options() -> Select {
    Select::new("with-disabled-options")
        .placeholder("Values")
        .options(
            numbered(1..=4, false)
                .enumerate()
                .map(|(i, option)| option.disabled(i % 2 == 0)),
        )
}

fn selection_summary() -> Select {
    Select::new("with-selection-summary")
        .multiple(true)
        .placeholder("Ticket types")
        .options([
            SelectOption::new("bug", "Bug"),
            SelectOption::new("task", "Task"),
            SelectOption::new("epic", "Epic"),
        ])
        .render_selection(|_, labels, _| {
            if labels.len() == 3 {
                "All ticket types".into_any_element()
            } else {
                labels.join(" and ").into_any_element()
            }
        })
}

fn virtualized_select() -> Select {
    Select::new("with-virtualized-list")
        .placeholder("Values")
        .virtualization(SelectVirtualization::default())
        .options((1..=100).map(|i| SelectOption::new(format!("val{i}"), format!("Value {i}"))))
}

fn disabled_tooltip(window: &mut Window, cx: &mut App) -> Select {
    let gray = palette(window, cx)[6];
    Select::new("with-custom-renderer-and-tooltip-at-disabled-item")
        .placeholder("Values")
        .option(SelectOption::new("1", "1"))
        .option(
            SelectOption::new("2", "Hover here").disabled(true).content(
                Tooltip::new("Tooltip").attach(
                    div()
                        .id("select-disabled-tooltip")
                        .text_color(gray)
                        .child("Hover here"),
                ),
            ),
        )
}

fn custom_popup() -> Select {
    Select::new("with-custom-popup")
        .placeholder("Values")
        .filterable(true)
        .filter_placeholder("")
        .options(numbered(1..=4, false))
        .render_popup(|parts, _| {
            v_flex()
                .child("---- Before Filter ----")
                .children(parts.filter)
                .child("---- After Filter, Before List ----")
                .child(parts.list)
                .child("---- After List ----")
                .into_any_element()
        })
}

fn outside_error() -> Select {
    Select::new("with-outside-error")
        .placeholder("Values")
        .error(VALIDATION_ERROR)
        .error_placement(SelectErrorPlacement::Outside)
        .options(numbered(1..=4, false))
}

fn inside_error() -> Select {
    Select::new("with-inside-error")
        .placeholder("Values")
        .error(VALIDATION_ERROR)
        .error_placement(SelectErrorPlacement::Inside)
        .options(numbered(1..=4, false))
}

fn counter_select() -> Select {
    Select::new("with-counter")
        .placeholder("Values")
        .multiple(true)
        .has_counter(true)
        .default_value(["val1", "val2"])
        .options(numbered(1..=4, false))
}

fn custom_counter(window: &mut Window, cx: &mut App) -> Select {
    let colors = palette(window, cx);
    Select::new("with-custom-counter")
        .placeholder("Values")
        .multiple(true)
        .has_counter(true)
        .default_value(["val1", "val2", "val3"])
        .options(numbered(1..=4, false))
        .render_counter(move |count, disabled, _| match count {
            0 => None,
            1 => Some(div().child(count.to_string()).into_any_element()),
            _ => Some(
                div()
                    .px(spacing::X2)
                    .font_weight(gpui::FontWeight::BOLD)
                    .text_color(if disabled { colors[6] } else { colors[7] })
                    .child(format!("+{count}"))
                    .into_any_element(),
            ),
        })
}

pub(in crate::sections) fn example(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let title = EXAMPLES
        .iter()
        .find(|example| example.id == id)
        .unwrap()
        .title;
    let content = match id {
        "default" => return row(cx, spacing::X2).child(default_select()),
        "popup-width" => return width_showcase(cx),
        "use-select-options" => return row(cx, spacing::X2).child(use_select_options(window, cx)),
        "form" => return form(window, cx),
        "with-action-buttons" => return actions(window, cx),
        "simple" => row(cx, spacing::X2).child(simple_select()),
        "nullable-values" => nullable(cx),
        "with-groups" => row(cx, spacing::X2).child(grouped_select()),
        "with-disabled-options" => row(cx, spacing::X2).child(disabled_options()),
        "with-user-options" => row(cx, spacing::X2).child(user_options(window, cx)),
        "with-user-selected-options" => {
            row(cx, spacing::X2).child(user_selected_options(window, cx))
        }
        "with-mobile-custom-options" => mobile_custom_options(window, cx),
        "with-selection-summary" => row(cx, spacing::X2).child(selection_summary()),
        "with-user-control-and-native-custom-icon" => row(cx, spacing::X2).child(custom_icon()),
        "with-user-control-and-custom-placement" => {
            row(cx, spacing::X2).px(px(100.0)).child(custom_placement())
        }
        "with-virtualized-list" => row(cx, spacing::X2).child(virtualized_select()),
        "with-custom-renderer-and-tooltip-at-disabled-item" => {
            row(cx, spacing::X2).child(disabled_tooltip(window, cx))
        }
        "with-custom-filter-section" => {
            let select = custom_filter(window, cx);
            row(cx, spacing::X2).child(select)
        }
        "with-custom-popup" => row(cx, spacing::X2).child(custom_popup()),
        "with-outside-error" => row(cx, spacing::X2).child(outside_error()),
        "with-inside-error" => row(cx, spacing::X2).child(inside_error()),
        "with-counter" => row(cx, spacing::X2).child(counter_select()),
        "with-custom-counter" => row(cx, spacing::X2).child(custom_counter(window, cx)),
        _ => unreachable!(),
    };
    v_flex()
        .gap(spacing::X1)
        .child(Text::new(title).variant(TextVariant::Subheader3))
        .child(content)
}

#[cfg(all(test, debug_assertions))]
#[gpui::test]
fn action_select_only_submits_applied_changes(cx: &mut gpui::TestAppContext) {
    struct Story(Entity<Option<String>>);
    impl gpui::Render for Story {
        fn render(
            &mut self,
            window: &mut Window,
            cx: &mut gpui::Context<Self>,
        ) -> impl IntoElement {
            div()
                .size_full()
                .child(action_select("actions", true, self.0.clone(), window, cx))
        }
    }
    cx.update(gravity_uikit::init);
    cx.update(gravity_uikit::text_input::init);
    cx.update(|cx| {
        gravity_uikit::set_motion_preference(cx, gravity_uikit::MotionPreference::Reduced)
    });
    let (story, cx) = cx.add_window_view(|_, cx| Story(cx.new(|_| None)));
    cx.simulate_resize(gpui::size(px(640.), px(640.)));
    cx.run_until_parked();
    let click = |cx: &mut gpui::VisualTestContext, position| {
        cx.simulate_click(position, Default::default());
        cx.run_until_parked();
    };
    for apply in [false, true] {
        let trigger = cx.debug_bounds("select-control-actions").unwrap().center();
        click(cx, trigger);
        let option = cx.debug_bounds("select-option-val2").unwrap().center();
        click(cx, option);
        let footer = cx.debug_bounds("actions-footer").unwrap();
        let x = if apply {
            footer.right() - px(48.)
        } else {
            footer.left() + px(48.)
        };
        click(cx, gpui::point(x, footer.center().y));
        assert!(cx.debug_bounds("actions-footer").is_none());
        cx.update(|_, cx| {
            assert_eq!(
                story.read(cx).0.read(cx).as_deref(),
                apply.then_some(r#"["val2"]"#)
            )
        });
    }
}
