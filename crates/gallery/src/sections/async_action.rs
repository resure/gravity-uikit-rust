use std::{hash::BuildHasher, hash::RandomState, time::Duration};

use gpui::{App, Context, IntoElement, Render, Window, div, prelude::*, px};
use gravity_uikit::{
    Button, Text,
    prelude::*,
    theme::{direction, spacing},
};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[ExampleInfo {
    id: "showcase",
    title: "Showcase",
}];

#[derive(Default)]
struct AsyncActionDemo {
    loading: bool,
    items: Vec<u64>,
}

impl AsyncActionDemo {
    fn load(&mut self, cx: &mut Context<Self>) {
        if self.loading {
            return;
        }
        self.loading = true;
        cx.notify();
        cx.spawn(async |demo, cx| {
            cx.background_executor().timer(Duration::from_secs(1)).await;
            let random = RandomState::new();
            let _ = demo.update(cx, |demo, cx| {
                demo.items = (1..=10)
                    .map(|index| random.hash_one(index) % (index * 100 + 1))
                    .collect();
                demo.loading = false;
                cx.notify();
            });
        })
        .detach();
    }
}

impl Render for AsyncActionDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = cx.theme();
        let rtl = direction(cx).is_rtl();
        let bullet_color = theme.color.text_primary;
        v_flex()
            .when_else(rtl, Styled::items_end, Styled::items_start)
            .gap(spacing::X4)
            .child(
                Button::new("load-items")
                    .label("Load items")
                    .loading(self.loading)
                    .on_click(cx.listener(|demo, _, _, cx| demo.load(cx))),
            )
            .when(!self.items.is_empty(), |story| {
                story.child(
                    v_flex()
                        .mt(px(13.0))
                        .children(self.items.iter().map(|item| {
                            h_flex()
                                .items_center()
                                .when(rtl, |row| row.flex_row_reverse().pr(px(25.0)))
                                .when(!rtl, |row| row.pl(px(25.0)))
                                .gap(px(11.0))
                                .child(
                                    div()
                                        .relative()
                                        .top(px(1.0))
                                        .size(spacing::X1)
                                        .rounded_full()
                                        .bg(bullet_color),
                                )
                                .child(Text::new(format!("Item {item}")))
                        })),
                )
            })
    }
}

pub fn example(_: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("hook-async-action", cx, |_, _| AsyncActionDemo::default())
}
