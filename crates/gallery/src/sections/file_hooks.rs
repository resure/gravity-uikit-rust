use std::{collections::VecDeque, path::Path};

use gpui::{
    App, Context, DragMoveEvent, ExternalPaths, FocusHandle, IntoElement, PathPromptOptions,
    Window, div, prelude::*, px,
};
use gravity_uikit::{
    Button, Dialog, DialogInitialFocus, Text, components::file_drop_zone::mime_for_path,
    prelude::*, theme::spacing,
};

use super::ExampleInfo;

pub const DROP_EXAMPLES: &[ExampleInfo] = &[ExampleInfo {
    id: "default",
    title: "Default",
}];

pub const INPUT_EXAMPLES: &[ExampleInfo] = DROP_EXAMPLES;

struct DropDemo {
    focus: FocusHandle,
    dragging: bool,
    messages: VecDeque<String>,
}

impl DropDemo {
    fn acknowledge(&mut self, cx: &mut Context<Self>) {
        self.messages.pop_front();
        cx.notify();
    }
}

impl Render for DropDemo {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.dragging &= cx.has_active_drag();
        if self.dragging {
            window.request_animation_frame();
        }
        let theme = cx.theme();
        let colors = &theme.color;
        let (border, label) = if self.dragging {
            (colors.line_info, colors.text_primary)
        } else {
            (colors.line_misc, colors.text_secondary)
        };
        let zone = v_flex()
            .id("drop-hook-target")
            .size(px(408.0))
            .flex_shrink_0()
            .items_center()
            .justify_center()
            .gap(spacing::X4)
            .text_variant(TextVariant::Body1, theme)
            .text_color(label)
            .border(spacing::X1)
            .border_dashed()
            .border_color(border)
            .track_focus(&self.focus)
            .focus(|style| style.shadow(theme.shadows.focus_ring.clone()))
            .child(div().child("Drop Something Here"))
            .child(
                Icon::new(IconName::FileArrowDown)
                    .size(px(32.0))
                    .color(colors.text_primary),
            )
            .on_drag_move(
                cx.listener(|demo, event: &DragMoveEvent<ExternalPaths>, _, cx| {
                    let inside = event.bounds.contains(&event.event.position);
                    if demo.dragging != inside {
                        demo.dragging = inside;
                        cx.notify();
                    }
                }),
            )
            .on_drop(cx.listener(|demo, paths: &ExternalPaths, _, cx| {
                demo.dragging = false;
                cx.notify();
                let paths = paths.paths().to_vec();
                let messages = cx.background_spawn(async move {
                    paths
                        .iter()
                        .map(|path| file_message(path))
                        .collect::<Vec<_>>()
                });
                cx.spawn(async move |demo, cx| {
                    let messages = messages.await;
                    let _ = demo.update(cx, |demo, cx| {
                        demo.messages.extend(messages);
                        cx.notify();
                    });
                })
                .detach();
            }));

        let message = self.messages.front();
        let demo = cx.weak_entity();
        let dismiss = move |_: &mut Window, cx: &mut App| {
            let _ = demo.update(cx, DropDemo::acknowledge);
        };
        div().child(zone).child(
            Dialog::new("drop-hook-alert")
                .open(message.is_some())
                .dismissible(false)
                .disable_transition(true)
                .initial_focus(DialogInitialFocus::Apply)
                .close_button(false)
                .width(px(384.0))
                .body(Text::new(message.cloned().unwrap_or_default()))
                .on_close(dismiss.clone())
                .apply_button("OK", dismiss),
        )
    }
}

fn file_message(path: &Path) -> String {
    let name = path.file_name().unwrap_or_default().to_string_lossy();
    let size = path
        .metadata()
        .map(|metadata| metadata.len())
        .unwrap_or_default();
    let mime = mime_for_path(path).unwrap_or_default();
    format!("File: name: {name}, size: {size}, type: {mime}")
}

pub fn drop_example(_: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("hook-drop-zone", cx, |_, cx| DropDemo {
        focus: cx.focus_handle().tab_stop(true),
        dragging: false,
        messages: VecDeque::new(),
    })
}

pub fn input_example(_: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let pending = window.use_keyed_state("hook-file-input", cx, |_, _| false);
    h_flex().child(
        Button::new("hook-upload")
            .label("Upload")
            .on_click(move |_, _, cx| {
                let opened = pending.update(cx, |pending, _| std::mem::replace(pending, true));
                if opened {
                    return;
                }
                let selection = cx.prompt_for_paths(PathPromptOptions {
                    files: true,
                    directories: false,
                    multiple: false,
                    prompt: Some("Upload".into()),
                });
                let pending = pending.downgrade();
                cx.spawn(async move |cx| {
                    let result = selection.await;
                    let _ = pending.update(cx, |pending, _| *pending = false);
                    if let Ok(Ok(Some(paths))) = result {
                        let names: Vec<_> =
                            paths.iter().filter_map(|path| path.file_name()).collect();
                        println!("{names:?}");
                    }
                })
                .detach();
            }),
    )
}
