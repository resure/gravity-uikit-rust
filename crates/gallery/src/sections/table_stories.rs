use std::cmp::Ordering;

use gpui::{
    App, Context, ElementId, Entity, FocusHandle, IntoElement, Render, SharedString, Window, div,
    prelude::*, px,
};
use gravity_uikit::prelude::*;
use gravity_uikit::{
    ButtonIcon, ButtonSize, Checkbox, CheckboxSize, ClipboardButton, Dialog, DropdownMenu,
    MenuItem, MenuItemTheme, PopupPlacement, Select, SelectOption, SelectSize, Table, TableCell,
    TableCellAlign, TableColumn, TableColumnSetup, TableColumnSetupControls, TableColumnSetupItem,
    TableColumnSetupWidth, TableRow,
};

use crate::sections::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "empty-default",
        title: "Empty Default",
    },
    ExampleInfo {
        id: "empty-custom",
        title: "Empty Custom",
    },
    ExampleInfo {
        id: "on-row-click",
        title: "On Row Click",
    },
    ExampleInfo {
        id: "row-interactive",
        title: "Row Interactive",
    },
    ExampleInfo {
        id: "adaptive",
        title: "Adaptive",
    },
    ExampleInfo {
        id: "hoc-with-table-actions",
        title: "HOC With Table Actions",
    },
    ExampleInfo {
        id: "hoc-with-table-copy",
        title: "HOC With Table Copy",
    },
    ExampleInfo {
        id: "hoc-with-table-selection",
        title: "HOC With Table Selection",
    },
    ExampleInfo {
        id: "hoc-with-table-settings",
        title: "HOC With Table Settings",
    },
    ExampleInfo {
        id: "hoc-with-filterable-table-settings",
        title: "HOC With Filterable Table Settings",
    },
    ExampleInfo {
        id: "hoc-with-table-settings-factory",
        title: "HOC With Table Settings Factory",
    },
    ExampleInfo {
        id: "hoc-with-table-settings-with-reset",
        title: "HOC With Table Settings With Reset",
    },
    ExampleInfo {
        id: "hoc-with-table-settings-custom-actions",
        title: "HOC With Table Settings Custom Actions",
    },
    ExampleInfo {
        id: "hoc-with-table-sorting",
        title: "HOC With Table Sorting",
    },
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Column {
    Name,
    Region,
    City,
    Phone,
    Count,
    Date,
}

impl Column {
    const ALL: [Self; 6] = [
        Self::Name,
        Self::Region,
        Self::City,
        Self::Phone,
        Self::Count,
        Self::Date,
    ];

    fn id(self) -> &'static str {
        match self {
            Self::Name => "name",
            Self::Region => "location.region",
            Self::City => "location.city",
            Self::Phone => "phone",
            Self::Count => "count",
            Self::Date => "date",
        }
    }

    fn title(self) -> &'static str {
        match self {
            Self::Name => "Name",
            Self::Region => "Region",
            Self::City => "City",
            Self::Phone => "Phone",
            Self::Count => "Count",
            Self::Date => "Date created",
        }
    }

    fn content_width(self, empty: bool) -> f32 {
        match (self, empty) {
            (Self::Name, false) => 122.3,
            (Self::Region, false) => 171.4,
            (Self::City, false) => 121.0,
            (Self::Phone, false) => 127.0,
            (Self::Name, true) => 36.7,
            (Self::Region, true) => 43.4,
            (Self::City, true) => 25.5,
            (Self::Phone, true) => 39.9,
            (Self::Count, _) => 38.0,
            (Self::Date, _) => 80.3,
        }
    }

    fn compare(self, lhs: &Person, rhs: &Person) -> Ordering {
        match self {
            Self::Name => lhs.name.cmp(rhs.name),
            Self::City => lhs.city.cmp(&rhs.city),
            Self::Phone => lhs.phone.cmp(rhs.phone),
            Self::Count => lhs.date.cmp(rhs.date),
            _ => Ordering::Equal,
        }
    }
}

struct Person {
    name: &'static str,
    region: Option<&'static str>,
    city: Option<&'static str>,
    phone: &'static str,
    count: u32,
    date: &'static str,
}

const PEOPLE: [Person; 5] = [
    Person {
        name: "Nomlanga Compton",
        region: Some("Liguria"),
        city: Some("Erli"),
        phone: "+7 (923) 737-89-72",
        count: 82,
        date: "2019-03-15",
    },
    Person {
        name: "Paul Hatfield",
        region: Some("Trentino-Alto Adige/Südtirol"),
        city: Some("Campitello di Fassa"),
        phone: "+7 (900) 333-82-02",
        count: 51,
        date: "2019-11-23",
    },
    Person {
        name: "Phelan Daniel",
        region: Some("Piedmont"),
        city: Some("Meugliano"),
        phone: "+7 (925) 549-50-23",
        count: 10,
        date: "2019-05-14",
    },
    Person {
        name: "Hiram Mayer",
        region: Some("Calabria"),
        city: None,
        phone: "+7 (950) 372-56-84",
        count: 54,
        date: "2019-03-29",
    },
    Person {
        name: "Madeline Puckett",
        region: None,
        city: None,
        phone: "+7 (908) 582-05-91",
        count: 75,
        date: "2019-02-01",
    },
];

fn record_json(person: &Person) -> String {
    let mut value = serde_json::json!({
        "name": person.name,
        "phone": person.phone,
        "count": person.count,
        "date": person.date,
    });
    if let Some(region) = person.region {
        value["location"] = match person.city {
            Some(city) => serde_json::json!({"region": region, "city": city}),
            None => serde_json::json!({"region": region}),
        };
    } else {
        value["disabled"] = true.into();
    }
    value.to_string()
}

fn first_column(person: &Person, index: usize) -> TableCell {
    if index % 2 == 0 {
        return TableCell::text(person.name);
    }
    let (first, last) = person.name.split_once(' ').unwrap_or((person.name, ""));
    TableCell::element(v_flex().child(Text::new(first)).child(Text::new(last)))
}

fn person_cell(person: &Person, index: usize, column: Column) -> TableCell {
    match column {
        Column::Name => first_column(person, index),
        Column::Region => TableCell::text(person.region.unwrap_or("—")),
        Column::City => TableCell::text(person.city.unwrap_or("—")),
        Column::Phone => TableCell::text(person.phone),
        Column::Count => TableCell::text(person.count.to_string()),
        Column::Date => TableCell::text(person.date),
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum SortOrder {
    Ascending,
    Descending,
}

impl SortOrder {
    fn reverse(self) -> Self {
        match self {
            Self::Ascending => Self::Descending,
            Self::Descending => Self::Ascending,
        }
    }
}

struct StoryState {
    story: &'static str,
    selection: u8,
    selection_anchor: Option<usize>,
    sort: Vec<(Column, SortOrder)>,
    sort_focus: [FocusHandle; 4],
    copy_focus: [FocusHandle; 3],
    settings: Vec<TableColumnSetupItem>,
    alert: Option<SharedString>,
}

impl StoryState {
    fn new(story: &'static str, cx: &mut Context<Self>) -> Self {
        Self {
            story,
            selection: 0,
            selection_anchor: None,
            sort: Vec::new(),
            sort_focus: std::array::from_fn(|_| cx.focus_handle().tab_stop(true)),
            copy_focus: std::array::from_fn(|_| cx.focus_handle()),
            settings: Self::default_settings(story),
            alert: None,
        }
    }

    fn default_settings(story: &str) -> Vec<TableColumnSetupItem> {
        Column::ALL
            .into_iter()
            .map(|column| {
                TableColumnSetupItem::new(
                    column.id(),
                    if column == Column::Date {
                        "Foo"
                    } else {
                        column.title()
                    },
                )
                .selected(
                    story != "hoc-with-table-settings-custom-actions"
                        || !matches!(column, Column::Name | Column::City),
                )
                .required(
                    story == "hoc-with-table-settings"
                        && matches!(column, Column::City | Column::Phone),
                )
            })
            .collect()
    }

    fn select(&mut self, index: usize, checked: bool, shift: bool) {
        let anchor = self.selection_anchor.filter(|_| shift).unwrap_or(index);
        let (first, last) = if index < anchor {
            (index, anchor)
        } else {
            (anchor, index)
        };
        let mask = ((1u8 << (last + 1)) - 1) & !((1u8 << first) - 1);
        if checked {
            self.selection |= mask;
        } else {
            self.selection &= !mask;
        }
        self.selection_anchor = Some(index);
    }

    fn sort_column(&mut self, column: Column, multiple: bool) {
        let start = if column == Column::Count {
            SortOrder::Descending
        } else {
            SortOrder::Ascending
        };
        let current = self
            .sort
            .iter()
            .find(|(key, _)| *key == column)
            .map(|(_, order)| *order);
        self.sort.retain(|(key, _)| multiple && *key != column);
        match current {
            None => self.sort.push((column, start)),
            Some(order) if order == start => self.sort.push((column, start.reverse())),
            Some(_) => {}
        }
    }

    fn people_sorted(&self) -> Vec<usize> {
        let mut people: Vec<_> = (0..PEOPLE.len()).collect();
        people.sort_by(|lhs, rhs| {
            self.sort
                .iter()
                .find_map(|(column, direction)| {
                    let order = column.compare(&PEOPLE[*lhs], &PEOPLE[*rhs]);
                    (order != Ordering::Equal).then_some(match direction {
                        SortOrder::Ascending => order,
                        SortOrder::Descending => order.reverse(),
                    })
                })
                .unwrap_or(Ordering::Equal)
        });
        people
    }

    fn settings_control(&self, cx: &mut Context<Self>) -> TableColumnSetup {
        let story = self.story;
        let defaults = Self::default_settings(story);
        let changed = !self
            .settings
            .iter()
            .map(|item| (&item.id, item.selected))
            .eq(defaults.iter().map(|item| (&item.id, item.selected)));
        let filterable = story == "hoc-with-filterable-table-settings";
        let reset = story == "hoc-with-table-settings-with-reset";
        let custom = story == "hoc-with-table-settings-custom-actions";
        let select_all = self.settings.iter().any(|item| !item.selected);
        let state = cx.weak_entity();

        TableColumnSetup::new("legacy-table-settings")
            .items(self.settings.clone())
            .default_items(defaults)
            .show_reset_button(reset && changed)
            .sortable(story != "hoc-with-table-settings-factory")
            .filterable(filterable)
            .filter_placeholder("Filter list")
            .filter_empty_message("No results")
            .placement(PopupPlacement::BottomEnd)
            .switcher(
                Button::icon("legacy-table-settings-gear", IconName::Gear)
                    .view(ButtonView::FlatSecondary),
            )
            .when(filterable, |setup| {
                setup.width(TableColumnSetupWidth::Fixed(px(200.0)))
            })
            .when(custom, |setup| {
                setup.render_controls(move |controls: TableColumnSetupControls, _| {
                    v_flex()
                        .gap(px(4.0))
                        .when(select_all, |column| {
                            column.child(controls.select_all_button())
                        })
                        .when(changed, |column| column.child(controls.reset_button()))
                        .child(controls.apply_button())
                        .into_any_element()
                })
            })
            .on_update(move |items, _, cx| {
                let _ = state.update(cx, |story, cx| {
                    story.settings = items;
                    cx.notify();
                });
            })
    }

    fn selection_table(&self, cx: &mut Context<Self>) -> Table {
        let all_people = (1u8 << PEOPLE.len()) - 1;
        let selected = self.selection;
        let story = cx.weak_entity();
        let main = Checkbox::new("legacy-table-select-all")
            .accessibility_label("Select all rows")
            .size(CheckboxSize::L)
            .checked(selected == all_people)
            .indeterminate(selected != 0 && selected != all_people)
            .on_change(move |checked, _, cx| {
                let _ = story.update(cx, |story, cx| {
                    story.selection = if checked { all_people } else { 0 };
                    cx.notify();
                });
            });

        Table::new("legacy-selection")
            .hoverable(false)
            .fit_columns(true)
            .columns(std::iter::once(TableColumn::new("").width(px(37.0))).chain(
                Column::ALL.into_iter().enumerate().map(|(index, column)| {
                    data_column(column).width(px(column_width(column, false, index == 5, false)))
                }),
            ))
            .header_cell(0, fixed_height(main))
            .rows(PEOPLE.iter().enumerate().map(|(index, person)| {
                let story = cx.weak_entity();
                let checked = selected & (1u8 << index) != 0;
                let input = Checkbox::new(format!("legacy-table-select-{index}"))
                    .accessibility_label(format!("Select {}", person.name))
                    .size(CheckboxSize::L)
                    .checked(checked)
                    .on_change(move |checked, window, cx| {
                        let _ = story.update(cx, |story, cx| {
                            story.select(index, checked, window.modifiers().shift);
                            cx.notify();
                        });
                    });
                TableRow::new(person.name).selected(checked).cells(
                    std::iter::once(TableCell::element(fixed_height(input)))
                        .chain(Column::ALL.map(|column| person_cell(person, index, column))),
                )
            }))
    }

    fn sorting_table(&self, window: &Window, cx: &mut Context<Self>) -> Table {
        let mut result = plain_table("legacy-sorting", PEOPLE.len())
            .columns(Column::ALL.into_iter().enumerate().map(|(index, column)| {
                let extra = if column == Column::Count { 18.0 } else { 0.0 };
                data_column(column).width(px(
                    column_width(column, index == 0, index == 5, false) + extra
                ))
            }))
            .rows(
                self.people_sorted()
                    .into_iter()
                    .enumerate()
                    .map(|(index, original)| {
                        let person = &PEOPLE[original];
                        TableRow::new(person.name)
                            .cells(Column::ALL.map(|column| person_cell(person, index, column)))
                    }),
            );
        for (index, (position, column)) in [
            (0, Column::Name),
            (2, Column::City),
            (3, Column::Phone),
            (4, Column::Count),
        ]
        .into_iter()
        .enumerate()
        {
            let selected = self
                .sort
                .iter()
                .find(|(key, _)| *key == column)
                .map(|(_, order)| *order);
            result = result.header_cell(
                position,
                sort_header(column, selected, &self.sort_focus[index], window, cx),
            );
        }
        result
    }

    fn settings_table(&self, cx: &mut Context<Self>) -> Table {
        let columns: Vec<_> = self
            .settings
            .iter()
            .filter(|item| item.selected)
            .filter_map(|item| {
                Column::ALL
                    .into_iter()
                    .find(|column| item.id.as_ref() == column.id())
            })
            .collect();
        let table = Table::new("legacy-table-settings-demo")
            .hoverable(false)
            .fit_columns(true)
            .columns(columns.iter().enumerate().map(|(index, column)| {
                data_column(*column).width(px(column_width(*column, index == 0, false, false)))
            }))
            .rows(PEOPLE.iter().enumerate().map(|(index, person)| {
                TableRow::new(person.name).cells(
                    columns
                        .iter()
                        .map(|column| person_cell(person, index, *column)),
                )
            }));
        gear_cell(table, columns.len(), self.settings_control(cx))
    }
}

fn column_width(column: Column, first: bool, last: bool, empty: bool) -> f32 {
    column.content_width(empty) + if first { 12.0 } else { 8.0 } + if last { 12.0 } else { 8.0 }
}

fn data_column(column: Column) -> TableColumn {
    let align = if column == Column::Count {
        TableCellAlign::End
    } else {
        TableCellAlign::Start
    };
    TableColumn::new(column.title()).align(align)
}

fn plain_table(id: &'static str, rows: usize) -> Table {
    Table::new(id)
        .hoverable(false)
        .fit_columns(true)
        .columns(Column::ALL.into_iter().enumerate().map(|(index, column)| {
            data_column(column).width(px(column_width(column, index == 0, index == 5, rows == 0)))
        }))
        .rows(PEOPLE.iter().take(rows).enumerate().map(|(index, person)| {
            TableRow::new(person.name)
                .cells(Column::ALL.map(|column| person_cell(person, index, column)))
        }))
}

fn fixed_height(child: impl IntoElement) -> impl IntoElement {
    h_flex().items_center().h(px(18.0)).child(child)
}

fn adaptive() -> impl IntoElement {
    v_flex().children(
        [
            (
                "legacy-adaptive-region",
                [false, true, false, false, false, false],
            ),
            (
                "legacy-adaptive-pair",
                [false, true, true, false, false, false],
            ),
            (
                "legacy-adaptive-three",
                [true, true, true, false, false, false],
            ),
        ]
        .map(|(id, flexible)| {
            plain_table(id, 2).columns(Column::ALL.into_iter().enumerate().map(
                |(index, column)| {
                    let width = px(column_width(column, index == 0, index == 5, false));
                    let column = data_column(column);
                    if flexible[index] {
                        column.min_width(width)
                    } else {
                        column.width(width)
                    }
                },
            ))
        }),
    )
}

fn gear_cell(table: Table, position: usize, control: TableColumnSetup) -> Table {
    table
        .column(TableColumn::new("").width(px(48.0)))
        .header_cell(position, fixed_height(control))
}

fn sort_header(
    column: Column,
    selected: Option<SortOrder>,
    focus: &FocusHandle,
    window: &Window,
    cx: &mut Context<StoryState>,
) -> impl IntoElement {
    let rtl = gravity_uikit::theme::direction(cx).is_rtl();
    let indicator = match selected {
        Some(SortOrder::Ascending) => IconName::ArrowUp,
        Some(SortOrder::Descending) => IconName::ArrowDown,
        None => IconName::ArrowUpArrowDown,
    };
    let color = if selected.is_some() {
        cx.theme().color.text_primary
    } else {
        cx.theme().color.text_hint
    };
    let theme = cx.theme();
    let icon = Icon::new(indicator).size(px(14.0)).color(color);
    let label = Text::new(column.title())
        .variant(TextVariant::Subheader1)
        .selectable(false);
    let content = h_flex()
        .gap(px(4.0))
        .when(rtl ^ (column == Column::Count), |row| {
            row.flex_row_reverse()
        })
        .child(label)
        .child(icon);
    let header = div()
        .id(column.id())
        .track_focus(focus)
        .role(gpui::Role::Button)
        .aria_label(column.title())
        .aria_description(match selected {
            Some(SortOrder::Ascending) => "Sorted ascending",
            Some(SortOrder::Descending) => "Sorted descending",
            None => "Unsorted",
        })
        .rounded(theme.radius.xs)
        .cursor_pointer()
        .capture_key_down(
            cx.listener(move |story, event: &gpui::KeyDownEvent, window, cx| {
                let mods = event.keystroke.modifiers;
                if !mods.alt
                    && !mods.platform
                    && !mods.control
                    && !mods.function
                    && matches!(event.keystroke.key.as_str(), "enter" | "space")
                {
                    window.prevent_default();
                    cx.stop_propagation();
                    if !event.is_held {
                        story.sort_column(column, mods.shift);
                        cx.notify();
                    }
                }
            }),
        )
        .on_click(cx.listener(move |story, event: &gpui::ClickEvent, _, cx| {
            story.sort_column(column, event.modifiers().shift);
            cx.notify();
        }))
        .child(content);
    gravity_uikit::styling::keyboard_focus_ring(
        header,
        focus,
        theme.color.line_focus,
        px(0.),
        window,
        cx,
    )
}

fn copy_cell(person: &Person, index: usize, focus: &FocusHandle, focused: bool) -> TableCell {
    if index % 2 == 1 {
        return first_column(person, index);
    }
    TableCell::element(
        h_flex()
            .id(ElementId::Name(format!("legacy-copy-cell-{index}").into()))
            .track_focus(focus)
            .group("legacy-table-copy")
            .gap(px(5.0))
            .child(Text::new(person.name).nowrap())
            .child(
                div()
                    .opacity(if focused { 1.0 } else { 0.0 })
                    .group_hover("legacy-table-copy", |style| style.opacity(0.5))
                    .hover(|style| style.opacity(1.0))
                    .child(
                        ClipboardButton::new(format!("legacy-table-copy-{index}"), person.name)
                            .size(ButtonSize::Xs)
                            .automatic_feedback(),
                    ),
            ),
    )
}

fn copy_table(focus: &[FocusHandle; 3], window: &Window, cx: &App) -> Table {
    plain_table("legacy-table-copy", PEOPLE.len())
        .columns(Column::ALL.into_iter().enumerate().map(|(index, column)| {
            let extra = if column == Column::Name { 25.0 } else { 0.0 };
            data_column(column).width(px(
                column_width(column, index == 0, index == 5, false) + extra
            ))
        }))
        .rows(PEOPLE.iter().enumerate().map(|(index, person)| {
            TableRow::new(person.name).cells(Column::ALL.map(|column| {
                if column == Column::Name {
                    copy_cell(
                        person,
                        index,
                        &focus[index / 2],
                        focus[index / 2].contains_focused(window, cx),
                    )
                } else {
                    person_cell(person, index, column)
                }
            }))
        }))
}

#[derive(Clone, Copy)]
enum ActionSample {
    Menu,
    Select,
    Minus,
    Star,
    Chevron,
}

fn action_control(
    kind: ActionSample,
    index: usize,
    person: &Person,
    story: Entity<StoryState>,
) -> TableCell {
    let key = format!("legacy-table-action-{}-{index}", kind as u8);
    if matches!(kind, ActionSample::Select) {
        return if index % 2 == 0 {
            TableCell::element(
                Select::new(key)
                    .size(SelectSize::S)
                    .default_value([] as [&str; 0])
                    .options(
                        ["action 1", "action 2", "action 3"]
                            .map(|label| SelectOption::new(label, label)),
                    ),
            )
        } else {
            TableCell::text("")
        };
    }

    let icon = match kind {
        ActionSample::Menu => ButtonIcon::from(IconName::Ellipsis),
        ActionSample::Minus => ButtonIcon::from(Icon::new(IconName::Minus).size(px(16.0))),
        ActionSample::Star => ButtonIcon::Element(Text::new("⭐").into_any_element()),
        ActionSample::Chevron => {
            ButtonIcon::from(Icon::new(IconName::CircleChevronDownFill).size(px(12.0)))
        }
        ActionSample::Select => unreachable!(),
    };
    let row = record_json(person);
    TableCell::element(fixed_height(
        DropdownMenu::new(key.clone())
            .trigger_button(
                Button::new(key)
                    .size(ButtonSize::M)
                    .view(ButtonView::FlatSecondary)
                    .start_icon(icon)
                    .accessibility_label(format!("Actions for {}", person.name)),
            )
            .placement(PopupPlacement::BottomEnd)
            .items([
                MenuItem::new("default", "default"),
                MenuItem::new("icon", "with icon").icon(IconName::Pencil),
                MenuItem::new("disabled", "disabled").disabled(true),
                MenuItem::new("danger", "danger theme").theme(MenuItemTheme::Danger),
                MenuItem::new("link", "with href"),
            ])
            .on_select(move |value, _, cx| match value.as_ref() {
                "default" | "danger" => {
                    let message = if value.as_ref() == "default" {
                        row.clone()
                    } else {
                        index.to_string()
                    };
                    story.update(cx, |story, cx| {
                        story.alert = Some(message.into());
                        cx.notify();
                    });
                }
                "link" => cx.open_url("https://gravity-ui.com"),
                _ => {}
            }),
    ))
}

fn actions_story(cx: &mut Context<StoryState>) -> impl IntoElement {
    v_flex().gap(px(13.0)).children(
        [
            (
                "legacy-actions-menu",
                "with getRowActions property",
                ActionSample::Menu,
            ),
            (
                "legacy-actions-render",
                "with renderRowActions property",
                ActionSample::Select,
            ),
            (
                "legacy-actions-svg",
                "with rowActionsIcon property as an SVG",
                ActionSample::Minus,
            ),
            (
                "legacy-actions-star",
                "with rowActionsIcon property as a string",
                ActionSample::Star,
            ),
            (
                "legacy-actions-react",
                "with rowActionsIcon property as a react component",
                ActionSample::Chevron,
            ),
        ]
        .map(|(id, caption, kind)| {
            let table = Table::new(id)
                .hoverable(false)
                .fit_columns(true)
                .columns(Column::ALL.into_iter().enumerate().map(|(index, column)| {
                    data_column(column).width(px(column_width(column, index == 0, false, false)))
                }))
                .column(
                    TableColumn::new("").width(px(if matches!(kind, ActionSample::Select) {
                        54.0
                    } else {
                        48.0
                    })),
                )
                .rows(PEOPLE.iter().enumerate().map(|(index, person)| {
                    TableRow::new(person.name).interactive(true).cells(
                        Column::ALL
                            .map(|column| person_cell(person, index, column))
                            .into_iter()
                            .chain(std::iter::once(action_control(
                                kind,
                                index,
                                person,
                                cx.entity(),
                            ))),
                    )
                }));
            v_flex()
                .gap(px(16.0))
                .pt(px(12.0))
                .child(Text::new(caption).variant(TextVariant::Subheader2))
                .child(table)
        }),
    )
}

fn empty_table(custom: bool) -> Table {
    plain_table("legacy-empty-table", 0).when(custom, |table| {
        table.empty_label(r"No data at all ¯\_(ツ)_/¯")
    })
}

fn interactive_table() -> Table {
    plain_table("legacy-interactive-table", PEOPLE.len()).rows(PEOPLE.iter().enumerate().map(
        |(index, person)| {
            TableRow::new(person.name)
                .interactive(true)
                .cells(Column::ALL.map(|column| person_cell(person, index, column)))
        },
    ))
}

fn clickable_table(cx: &mut Context<StoryState>) -> Table {
    let story = cx.weak_entity();
    let alert = move |id: SharedString, _: &mut Window, cx: &mut App| {
        if let Some(person) = PEOPLE.iter().find(|person| person.name == id.as_ref()) {
            let _ = story.update(cx, |story, cx| {
                story.alert = Some(record_json(person).into());
                cx.notify();
            });
        }
    };
    plain_table("legacy-row-click-table", PEOPLE.len())
        .on_row_click(alert.clone())
        .on_row_middle_click(alert)
}

impl Render for StoryState {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let close = cx.weak_entity();
        let apply = close.clone();
        let content = match self.story {
            "default" => plain_table("legacy-default-table", PEOPLE.len()).into_any_element(),
            "empty-default" | "empty-custom" => {
                empty_table(self.story == "empty-custom").into_any_element()
            }
            "row-interactive" => interactive_table().into_any_element(),
            "on-row-click" => clickable_table(cx).into_any_element(),
            "adaptive" => adaptive().into_any_element(),
            "hoc-with-table-actions" => actions_story(cx).into_any_element(),
            "hoc-with-table-copy" => copy_table(&self.copy_focus, window, cx).into_any_element(),
            "hoc-with-table-selection" => self.selection_table(cx).into_any_element(),
            "hoc-with-table-sorting" => self.sorting_table(window, cx).into_any_element(),
            _ => self.settings_table(cx).into_any_element(),
        };
        v_flex()
            .w_full()
            .child(content)
            .when_some(self.alert.clone(), |story, message| {
                story.child(
                    Dialog::new("legacy-table-confirm")
                        .open(true)
                        .width(px(430.0))
                        .close_button(false)
                        .body(
                            Text::new(message).word_break(gravity_uikit::TextWordBreak::BreakWord),
                        )
                        .on_close(move |_, cx| {
                            let _ = close.update(cx, |story, cx| {
                                story.alert = None;
                                cx.notify();
                            });
                        })
                        .apply_button("OK", move |_, cx| {
                            let _ = apply.update(cx, |story, cx| {
                                story.alert = None;
                                cx.notify();
                            });
                        }),
                )
            })
    }
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state(
        gpui::ElementId::Name(format!("legacy-table-story-{id}").into()),
        cx,
        move |_, cx| StoryState::new(id, cx),
    )
}

#[gpui::test]
fn table_keyboard_sorting_preserves_shift_priority(cx: &mut gpui::TestAppContext) {
    cx.update(gravity_uikit::init);
    let (view, cx) = cx.add_window_view(|_, cx| StoryState::new("hoc-with-table-sorting", cx));
    use Column::{City, Count, Name};
    use SortOrder::{Ascending as Asc, Descending as Desc};
    for (header, keys, expected) in [
        (0, "enter", vec![(Name, Asc)]),
        (1, "shift-space", vec![(Name, Asc), (City, Asc)]),
        (0, "shift-enter", vec![(City, Asc), (Name, Desc)]),
        (0, "shift-space", vec![(City, Asc)]),
        (3, "space", vec![(Count, Desc)]),
    ] {
        cx.update(|window, cx| window.focus(&view.read(cx).sort_focus[header].clone(), cx));
        cx.run_until_parked();
        cx.simulate_keystrokes(keys);
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(view.read(cx).sort, expected, "{keys}"));
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse(keys).unwrap(),
        });
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(view.read(cx).sort, expected, "release {keys}"));
    }
    cx.update(|_, cx| assert_eq!(view.read(cx).people_sorted(), [1, 2, 3, 0, 4]));
}

#[gpui::test]
fn shift_selection_uses_last_changed_row_as_anchor(cx: &mut gpui::TestAppContext) {
    let story = cx.update(|cx| cx.new(|cx| StoryState::new("hoc-with-table-selection", cx)));
    cx.update(|cx| {
        story.update(cx, |story, _| {
            story.select(4, true, false);
            story.select(1, true, true);
            assert_eq!(story.selection, 0b11110);
            story.select(3, false, true);
            assert_eq!(story.selection, 0b10000);
        })
    });
}
