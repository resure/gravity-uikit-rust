use gpui::{App, IntoElement, Window, prelude::*, px};

use gravity_uikit::{
    List, ListItemView, ListVirtualizer, Select, SelectOption, VirtualRowKind, prelude::*,
    theme::spacing,
};

fn archive(id: &'static str, count: usize) -> List {
    List::new(id)
        .max_height(px(220.0))
        .keyboard_navigation(true)
        .items((1..=count).map(|number| {
            let row =
                ListItemView::new(format!("track-{number}")).title(format!("Track {number:03}"));
            if number % 4 == 0 {
                row.description("Remastered recording")
            } else {
                row
            }
        }))
}

pub fn section(_: &mut Window, _: &mut App) -> impl IntoElement {
    ListVirtualizer::new()
        .min_items_count(20)
        .estimate_item_size(|row| {
            (row.kind == VirtualRowKind::Item).then(|| {
                if row.description.is_some() {
                    px(46.0)
                } else {
                    px(28.0)
                }
            })
        })
        .child(
            v_flex()
                .gap(spacing::X5)
                .child(Text::new(
                    "Render only visible rows for lists with 20 or more items",
                ))
                .child(
                    h_flex()
                        .flex_wrap()
                        .items_start()
                        .gap(spacing::X6)
                        .child(
                            v_flex()
                                .w(px(240.0))
                                .gap(spacing::X2)
                                .child(Text::new("4 tracks").variant(TextVariant::Subheader2))
                                .child(archive("virtualizer-short", 4)),
                        )
                        .child(
                            ListVirtualizer::new().overscan(2).w(px(240.0)).child(
                                v_flex()
                                    .gap(spacing::X2)
                                    .child(
                                        Text::new("1,000 tracks").variant(TextVariant::Subheader2),
                                    )
                                    .child(archive("virtualizer-long", 1000)),
                            ),
                        ),
                )
                .child(
                    v_flex()
                        .gap(spacing::X2)
                        .items_start()
                        .child(Text::new("100 options").variant(TextVariant::Subheader2))
                        .child(
                            Select::new("virtualizer-select")
                                .placeholder("Find a track")
                                .filterable(true)
                                .default_value(["track-80"])
                                .options((1..=100).map(|number| {
                                    SelectOption::new(
                                        format!("track-{number}"),
                                        format!("Track {number:03}"),
                                    )
                                })),
                        ),
                ),
        )
}
