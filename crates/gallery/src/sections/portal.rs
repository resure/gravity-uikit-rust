use std::{cell::Cell, rc::Rc};

use gpui::{
    App, Bounds, Context, IntoElement, Pixels, Render, Window, canvas, div, prelude::*, px,
};

use gravity_uikit::{ButtonView, Portal, ThemeMode, prelude::*, theme::spacing};

use super::ExampleInfo;

pub const EXAMPLES: &[ExampleInfo] = &[ExampleInfo {
    id: "default",
    title: "Default",
}];

pub fn example(_: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let measured =
        window.use_keyed_state("portal-story-bounds", cx, |_, _| Rc::new(Cell::new(None)));
    let destination = measured.read(cx).clone();
    let bounds = destination.get();
    div()
        .w_full()
        .h(px(18.0))
        .child(
            canvas(
                move |bounds, window, cx| {
                    if destination.replace(Some(bounds)) != Some(bounds) {
                        window.defer(cx, |window, _| window.refresh());
                    }
                },
                |_, _, _, _| {},
            )
            .absolute()
            .inset_0(),
        )
        .when_some(bounds, |story, bounds| {
            story.child(
                Portal::new("portal-story")
                    .container(bounds)
                    .child(Text::new("I am inside the document.body")),
            )
        })
}

#[derive(Default)]
struct PortalDemo {
    inline: bool,
    activations: usize,
    destination: Rc<Cell<Option<Bounds<Pixels>>>>,
}

impl Render for PortalDemo {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let line = cx.theme().color.line_generic;
        let destination = self.destination.clone();
        let mut source = div()
            .w_full()
            .h(px(48.0))
            .overflow_hidden()
            .border_1()
            .border_color(line)
            .p(spacing::X3)
            .child(Text::new("Clipped source"));
        if self.inline || destination.get().is_some() {
            let mut portal = Portal::new("portal-example").disable_portal(self.inline);
            if let Some(bounds) = destination.get() {
                portal = portal.container(bounds);
            }
            source = source.child(
                ThemeProvider::mode(ThemeMode::DarkHighContrast).child(
                    portal.child(
                        h_flex().child(
                            Button::new("portal-action")
                                .view(ButtonView::Action)
                                .label(format!("Portaled action ({})", self.activations))
                                .on_click(cx.listener(|demo, _, _, cx| {
                                    demo.activations += 1;
                                    cx.notify();
                                })),
                        ),
                    ),
                ),
            );
        }

        v_flex()
            .max_w(px(640.0))
            .gap(spacing::X4)
            .child(
                h_flex().child(
                    Button::new("toggle-inline-portal")
                        .label(if self.inline {
                            "Enable portal"
                        } else {
                            "Render inline"
                        })
                        .on_click(cx.listener(|demo, _, _, cx| {
                            demo.inline = !demo.inline;
                            cx.notify();
                        })),
                ),
            )
            .child(source)
            .child(Text::new("Destination").variant(TextVariant::Subheader2))
            .child(
                div()
                    .relative()
                    .w_full()
                    .h(px(92.0))
                    .border_1()
                    .border_color(line)
                    .child(
                        canvas(
                            move |bounds, window, cx| {
                                if destination.replace(Some(bounds)) != Some(bounds) {
                                    window.defer(cx, |window, _| window.refresh());
                                }
                            },
                            |_, _, _, _| {},
                        )
                        .absolute()
                        .inset(spacing::X3),
                    ),
            )
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-portal", cx, |_, _| PortalDemo::default())
}
