//! Gallery counterparts of Gravity UIKit 8.3.0 layout stories and their LayoutPresenter demo.

use gpui::{
    App, Div, EdgesRefinement, FlexDirection, IntoElement, Rgba, SharedString, Window, div,
};
use gravity_uikit::layout_breakpoints;
use gravity_uikit::prelude::*;
use gravity_uikit::theme::{Colors, direction, spacing};

use super::ExampleInfo;

pub const COL_EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "static",
        title: "Static",
    },
    ExampleInfo {
        id: "dynamic",
        title: "Dynamic",
    },
    ExampleInfo {
        id: "all-mods",
        title: "All Mods",
    },
];

pub const CONTAINER_EXAMPLES: &[ExampleInfo] = &[ExampleInfo {
    id: "default",
    title: "Default",
}];

pub const FLEX_EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "flex-gap",
        title: "Flex Gap",
    },
    ExampleInfo {
        id: "gap-and-row-gap",
        title: "Gap And Row Gap",
    },
    ExampleInfo {
        id: "children-with-bg-color",
        title: "Children With Bg Color",
    },
    ExampleInfo {
        id: "with-null-children",
        title: "With Null Children",
    },
];

pub const ROW_EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "default",
        title: "Default",
    },
    ExampleInfo {
        id: "zero-spacings",
        title: "Zero Spacings",
    },
    ExampleInfo {
        id: "full-width-columns",
        title: "Full Width Columns",
    },
];

fn presenter(window: &Window, cx: &App, title: Option<&str>, story: impl IntoElement) -> Div {
    let breakpoint = Breakpoint::current(window, cx);
    let width = f32::from(layout_breakpoints(cx).minimum(breakpoint));
    let rtl = direction(cx).is_rtl();
    let colors = Theme::light().color;
    let frame_border = colors.private_black_100_solid.blend(Rgba {
        a: 0.25,
        ..colors.private_black_400_solid
    });
    let border_width = Some(px(3.0).into());
    let mut frame = div().flex_1().border_dashed().border_color(frame_border);
    frame.style().border_widths = EdgesRefinement {
        top: border_width,
        right: border_width,
        bottom: border_width,
        left: border_width,
    };
    frame = frame.when_else(rtl, |frame| frame.ml(px(-6.0)), |frame| frame.mr(px(-6.0)));

    v_flex()
        .w_full()
        .gap(spacing::X5)
        .when(rtl, |view| view.text_right())
        .when_some(title, |view, title| {
            view.child(
                Text::new(title.to_owned())
                    .variant(TextVariant::Subheader2)
                    .white_space(TextWhiteSpace::Normal),
            )
        })
        .child(
            Text::new(format!(
                "Active media query: {}, breakpoint value: {width}",
                breakpoint.name()
            ))
            .color(TextColor::Secondary),
        )
        .child(Flex::row().w_full().child(frame.child(story)))
}

fn sample_box(label: impl Into<SharedString>, colors: &Colors) -> Div {
    div()
        .w_full()
        .p(px(5.0))
        .border_2()
        .border_dashed()
        .border_color(colors.private_red_300_solid.blend(Rgba {
            a: 1.0 / 3.0,
            ..colors.private_green_600_solid
        }))
        .bg(colors.private_purple_250_solid.blend(Rgba {
            a: 0.2,
            ..colors.private_orange_200_solid
        }))
        .child(
            Text::new(label)
                .variant(TextVariant::Code1)
                .color(TextColor::Complementary)
                .white_space(TextWhiteSpace::Normal),
        )
}

fn labeled_col(base: u16, overrides: &[(Breakpoint, u16)], colors: &Colors) -> Col {
    let span = overrides
        .iter()
        .fold(Responsive::new(base), |span, &(point, size)| {
            span.at(point, size)
        });
    let label = if overrides.is_empty() {
        base.to_string()
    } else {
        let sizes = overrides
            .iter()
            .map(|(point, size)| format!("{}={size}", point.name()))
            .collect::<Vec<_>>()
            .join(" ");
        format!("{base} [{sizes}]")
    };
    Col::new()
        .span(span)
        .child(sample_box(label, colors).h_full())
}

pub fn col(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let colors = Theme::light().color;
    let row = || Row::new().gap(spacing::X3);

    match id {
        "static" => {
            let spans = [1, 2, 3, 4, 6]
                .into_iter()
                .flat_map(|span| std::iter::repeat_n(span, 12 / usize::from(span)))
                .chain([7, 5, 8, 4, 9, 3, 10, 2, 11, 1, 12]);
            presenter(
                window,
                cx,
                None,
                row().children(spans.map(|span| labeled_col(span, &[], &colors))),
            )
        }
        "dynamic" => {
            let wide = [12, 12, 11, 1, 10, 2, 9, 3, 8, 4, 7, 5];
            let narrow = [7, 5, 8, 4, 9, 3, 10, 2, 11, 1, 12, 12];
            presenter(
                window,
                cx,
                None,
                Container::responsive()
                    .gutter(px(0.0))
                    .row_gap(spacing::X5)
                    .child(row().children(
                        wide.map(|span| labeled_col(1, &[(Breakpoint::L, span)], &colors)),
                    ))
                    .child(row().children(
                        narrow.map(|span| labeled_col(span, &[(Breakpoint::L, 1)], &colors)),
                    )),
            )
        }
        "all-mods" => {
            let sizes = [
                (Breakpoint::S, 6),
                (Breakpoint::M, 4),
                (Breakpoint::L, 3),
                (Breakpoint::Xl, 2),
                (Breakpoint::X2l, 1),
            ];
            presenter(
                window,
                cx,
                Some(
                    "Change size prop to see different behavior depending on different screen resolutions",
                ),
                row().children((0..12).map(|_| labeled_col(12, &sizes, &colors))),
            )
        }
        _ => unreachable!(),
    }
}

pub fn container(_id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let colors = Theme::light().color;
    let row = || {
        Row::new()
            .gap(spacing::X5)
            .child(Col::new().child(sample_box("Row", &colors)))
    };
    presenter(
        window,
        cx,
        Some("Change screen size to see different row spacing"),
        Container::responsive()
            .size(Breakpoint::L)
            .row_gap(
                Responsive::default()
                    .at(Breakpoint::S, spacing::X1)
                    .at(Breakpoint::M, spacing::X2)
                    .at(Breakpoint::L, spacing::X3),
            )
            .child(row())
            .child(row()),
    )
}

pub fn flex(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let colors = Theme::light().color;
    let box_size = |width, height| {
        sample_box(format!("{width}x{height}"), &colors)
            .w(px(width))
            .h(px(height))
    };
    let title = Some("Change screen size to 's' to see result");

    match id {
        "default" => presenter(
            window,
            cx,
            title,
            Flex::new(FlexDirection::Column)
                .responsive_direction(
                    Responsive::new(FlexDirection::Column).at(Breakpoint::M, FlexDirection::Row),
                )
                .responsive_gap(Responsive::new(spacing::X1).at(Breakpoint::M, spacing::X4))
                .items_center()
                .justify_center()
                .children(
                    [(50.0, 50.0), (100.0, 70.0), (200.0, 150.0), (100.0, 40.0)]
                        .map(|(width, height)| box_size(width, height)),
                ),
        ),
        "flex-gap" | "gap-and-row-gap" => {
            let mut flex = Flex::row()
                .wrap()
                .responsive_gap(Responsive::new(spacing::X1).at(Breakpoint::M, spacing::X6));
            if id == "gap-and-row-gap" {
                flex = flex.row_gap(Responsive::new(spacing::X6).at(Breakpoint::M, spacing::X1));
            }
            presenter(
                window,
                cx,
                title,
                flex.children((0..20).map(|_| box_size(100.0, 50.0))),
            )
        }
        "children-with-bg-color" => presenter(
            window,
            cx,
            title,
            Flex::row()
                .wrap()
                .gap(spacing::X5)
                .children(["first", "second"].map(|key| {
                    Button::new(format!("flex-story-{key}")).label("Some element with background")
                })),
        ),
        "with-null-children" => presenter(
            window,
            cx,
            Some("Null elements don't affect spacings"),
            Flex::column()
                .gap(spacing::X5)
                .children((0..3).map(|_| sample_box("Box", &colors))),
        ),
        _ => unreachable!(),
    }
}

pub fn row(id: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let colors = Theme::light().color;
    let row = if id == "full-width-columns" {
        Row::new()
            .gap(spacing::X3)
            .children((0..2).map(|_| labeled_col(6, &[], &colors)))
            .children((0..2).map(|_| Col::new().child(sample_box("12", &colors).h_full())))
    } else {
        let (gap, row_gap) = if id == "zero-spacings" {
            (
                Responsive::new(px(0.0)).at(Breakpoint::M, spacing::X2),
                Responsive::new(spacing::X5).at(Breakpoint::M, px(0.0)),
            )
        } else {
            (
                Responsive::new(spacing::X1).at(Breakpoint::M, spacing::X5),
                Responsive::new(spacing::X5).at(Breakpoint::M, spacing::X1),
            )
        };
        Row::new().gap(gap).row_gap(row_gap).children([
            labeled_col(
                12,
                &[(Breakpoint::S, 6), (Breakpoint::L, 8), (Breakpoint::Xl, 3)],
                &colors,
            ),
            labeled_col(
                12,
                &[(Breakpoint::S, 6), (Breakpoint::L, 4), (Breakpoint::Xl, 3)],
                &colors,
            ),
            labeled_col(6, &[(Breakpoint::M, 12), (Breakpoint::Xl, 3)], &colors),
            labeled_col(6, &[(Breakpoint::M, 12), (Breakpoint::Xl, 3)], &colors),
        ])
    };
    presenter(window, cx, Some("Change screen size to see changes"), row)
}
