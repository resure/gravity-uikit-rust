use gpui::{App, FlexDirection, IntoElement, RenderOnce, Window, div, prelude::*, px};

use gravity_uikit::{
    GridAreas, LayoutProvider, h_flex, layout_breakpoints, prelude::*, theme::spacing, v_flex,
};

fn cell(label: &'static str, cx: &App) -> LayoutBox {
    let theme = cx.theme();
    LayoutBox::new()
        .min_h(px(32.0))
        .p(px(5.0))
        .border_2()
        .border_dashed()
        .border_color(theme.color.line_misc)
        .bg(theme.color.base_misc_light)
        .child(Text::new(label).variant(TextVariant::Code1))
}

fn responsive_col(label: &'static str, span: Responsive<u16>, cx: &App) -> Col {
    Col::new().span(span).child(cell(label, cx))
}

#[derive(IntoElement)]
struct BreakpointLabel(&'static str);

impl RenderOnce for BreakpointLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        Text::new(format!(
            "{} · {}",
            self.0,
            Breakpoint::current(window, cx).name()
        ))
    }
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    let breakpoint = Breakpoint::current(window, cx);
    let width = f32::from(layout_breakpoints(cx).minimum(breakpoint));
    v_flex()
        .gap(spacing::X5)
        .child(
            v_flex()
                .gap(spacing::X2)
                .child(Text::new("LayoutProvider").variant(TextVariant::Subheader2))
                .child(BreakpointLabel("Window"))
                .child(
                    LayoutProvider::new()
                        .id("layout-gallery-wide")
                        .breakpoint(Breakpoint::M, 960)
                        .pl(spacing::X4)
                        .child(BreakpointLabel("Medium starts at 960 px"))
                        .child(
                            LayoutProvider::new()
                                .id("layout-gallery-nested")
                                .breakpoint(Breakpoint::M, 720)
                                .pl(spacing::X4)
                                .child(BreakpointLabel("Nested medium starts at 720 px")),
                        ),
                ),
        )
        .child(
            v_flex()
                .gap(spacing::X3)
                .child(Text::new("Named grid areas").variant(TextVariant::Subheader2))
                .child(
                    Grid::new()
                        .h(if matches!(breakpoint, Breakpoint::Xs | Breakpoint::S) {
                            px(112.0)
                        } else {
                            px(72.0)
                        })
                        .areas(
                            Responsive::new(
                                GridAreas::new(["header", "navigation", "main"]).unwrap(),
                            )
                            .at(
                                Breakpoint::M,
                                GridAreas::new(["header header header", "navigation main main"])
                                    .unwrap(),
                            ),
                        )
                        .gap(spacing::X2)
                        .area("header", cell("Header", cx).h_full())
                        .area("navigation", cell("Navigation", cx).h_full())
                        .area("main", cell("Main", cx).h_full()),
                ),
        )
        .child(mixed_tracks(cx))
        .child(intrinsic_tracks(cx))
        .child(bounded_tracks(cx))
        .child(implicit_tracks(cx))
        .child(aligned_items(cx))
        .child(rtl_grid(cx))
        .child(
            v_flex()
                .gap(spacing::X3)
                .child(Text::new("12-track row").variant(TextVariant::Subheader2))
                .child(
                    Text::new(format!(
                        "Active media query: {}, breakpoint value: {width}",
                        breakpoint.name(),
                    ))
                    .color(TextColor::Secondary),
                )
                .child(
                    Row::new()
                        .gap(Responsive::new(spacing::X1).at(Breakpoint::M, spacing::X5))
                        .row_gap(Responsive::new(spacing::X5).at(Breakpoint::M, spacing::X1))
                        .child(responsive_col(
                            "12 [s=6 l=8 xl=3]",
                            Responsive::new(12)
                                .at(Breakpoint::S, 6)
                                .at(Breakpoint::L, 8)
                                .at(Breakpoint::Xl, 3),
                            cx,
                        ))
                        .child(responsive_col(
                            "12 [s=6 l=4 xl=3]",
                            Responsive::new(12)
                                .at(Breakpoint::S, 6)
                                .at(Breakpoint::L, 4)
                                .at(Breakpoint::Xl, 3),
                            cx,
                        ))
                        .children([0, 1].map(|_| {
                            responsive_col(
                                "6 [m=12 xl=3]",
                                Responsive::new(6)
                                    .at(Breakpoint::M, 12)
                                    .at(Breakpoint::Xl, 3),
                                cx,
                            )
                        })),
                ),
        )
        .child(
            v_flex()
                .gap(spacing::X3)
                .child(Text::new("Container").variant(TextVariant::Subheader2))
                .child(
                    Container::responsive()
                        .size(Breakpoint::L)
                        .row_gap(
                            Responsive::default()
                                .at(Breakpoint::S, spacing::X1)
                                .at(Breakpoint::M, spacing::X2)
                                .at(Breakpoint::L, spacing::X3),
                        )
                        .child(Row::new().child(Col::new().child(cell("Row", cx))))
                        .child(Row::new().child(Col::new().child(cell("Row", cx)))),
                ),
        )
        .child(
            v_flex()
                .gap(spacing::X3)
                .child(Text::new("Responsive grid").variant(TextVariant::Subheader2))
                .child(
                    Grid::new()
                        .columns(Responsive::new(1).at(Breakpoint::M, 3))
                        .gap(spacing::X2)
                        .children(["One", "Two", "Three"].map(|label| cell(label, cx))),
                ),
        )
        .child(
            v_flex()
                .gap(spacing::X3)
                .child(Text::new("Responsive flex").variant(TextVariant::Subheader2))
                .child(
                    Flex::new(FlexDirection::Column)
                        .responsive_direction(
                            Responsive::new(FlexDirection::Column)
                                .at(Breakpoint::S, FlexDirection::Row),
                        )
                        .gap(spacing::X2)
                        .children(["First", "Second"].map(|label| cell(label, cx))),
                ),
        )
        .child(scoped_spacing(cx))
}

fn aligned_items(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let ink = |label| {
        h_flex()
            .justify_center()
            .items_center()
            .rounded(theme.radius.s)
            .bg(theme.color.base_info_light)
            .child(Text::new(label))
    };
    let fixed = |pixels| GridTrack::Fixed(px(pixels));
    v_flex()
        .gap(spacing::X3)
        .child(Text::new("Responsive cell alignment").variant(TextVariant::Subheader2))
        .child(
            Grid::new()
                .w(px(316.0))
                .bg(theme.color.base_generic_ultralight)
                .gap(spacing::X2)
                .column_tracks(vec![fixed(100.0); 3])
                .row_tracks(vec![fixed(60.0), fixed(52.0), fixed(48.0)])
                .areas(
                    GridAreas::new(["short large large", "tall note .", "tall action ."]).unwrap(),
                )
                .justify_items(
                    Responsive::new(GridItemAlignment::Start)
                        .at(Breakpoint::M, GridItemAlignment::Center),
                )
                .align_items(
                    Responsive::new(GridItemAlignment::End)
                        .at(Breakpoint::M, GridItemAlignment::Center),
                )
                .area("short", ink("Short").w(px(40.0)).h(px(20.0)))
                .area("large", ink("Large").w(px(64.0)).h(px(26.0)))
                .area("tall", ink("Tall").w(px(30.0)).h(px(60.0)))
                .area("note", ink("Note").w(px(50.0)).h(px(18.0)))
                .area("action", ink("Action").w(px(70.0)).h(px(26.0))),
        )
        .child(Text::new("Block center and inline stretch").variant(TextVariant::Subheader2))
        .child(
            Grid::new()
                .w(px(220.0))
                .bg(theme.color.base_generic_ultralight)
                .gap(px(10.0))
                .column_tracks(vec![fixed(100.0), fixed(110.0)])
                .row_tracks(vec![fixed(56.0)])
                .align_items(GridItemAlignment::Center)
                .child(ink("Stretch").h(px(20.0)))
                .child(ink("Fixed").w(px(36.0)).h(px(24.0))),
        )
        .child(Text::new("Inline end").variant(TextVariant::Subheader2))
        .child(
            Grid::new()
                .w(px(100.0))
                .h(px(56.0))
                .bg(theme.color.base_generic_ultralight)
                .columns(1)
                .rows(1)
                .justify_items(GridItemAlignment::End)
                .child(ink("End").w(px(24.0))),
        )
}

fn implicit_tracks(cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    let cell = |label| {
        h_flex()
            .items_center()
            .justify_center()
            .rounded(theme.radius.s)
            .bg(if label == "Priority" {
                theme.color.base_info_light
            } else {
                theme.color.base_generic
            })
            .child(Text::new(label))
    };
    v_flex()
        .gap(spacing::X3)
        .child(Text::new("Column flow around a named area").variant(TextVariant::Subheader2))
        .child(
            Grid::new()
                .column_tracks(vec![GridTrack::Fixed(px(60.0))])
                .row_tracks(vec![GridTrack::Fixed(px(32.0)), GridTrack::Fixed(px(48.0))])
                .areas(GridAreas::new([". priority", ". priority"]).unwrap())
                .auto_flow(GridAutoFlow::Column)
                .auto_columns(GridTrack::Fixed(px(84.0)))
                .gap(spacing::X2)
                .child(cell("One"))
                .child(cell("Two"))
                .area("priority", cell("Priority"))
                .children(["Three", "Four", "Five"].map(cell)),
        )
        .child(Text::new("Responsive implicit tracks").variant(TextVariant::Subheader2))
        .child(
            Grid::new()
                .column_tracks(vec![GridTrack::Fixed(px(55.0)); 2])
                .row_tracks(vec![GridTrack::Fixed(px(32.0))])
                .auto_rows(GridTrack::Fixed(px(28.0)))
                .auto_columns(GridTrack::Fixed(px(72.0)))
                .auto_flow(
                    Responsive::new(GridAutoFlow::Row).at(Breakpoint::M, GridAutoFlow::Column),
                )
                .gap(px(6.0))
                .children(["One", "Two", "Three", "Four", "Five"].map(cell)),
        )
        .child(Text::new("Percentage implicit columns").variant(TextVariant::Subheader2))
        .child(
            Grid::new()
                .w(px(320.0))
                .row_tracks(vec![GridTrack::Fixed(px(28.0))])
                .auto_columns(GridTrack::Percent(25.0))
                .auto_flow(GridAutoFlow::Column)
                .gap(spacing::X2)
                .children(["One", "Two", "Three"].map(cell)),
        )
        .child(Text::new("Responsive dense placement").variant(TextVariant::Subheader2))
        .child(
            Grid::new()
                .column_tracks(vec![GridTrack::Fixed(px(60.0)); 3])
                .auto_rows(GridTrack::Fixed(px(32.0)))
                .auto_flow(
                    Responsive::new(GridAutoFlow::Row).at(Breakpoint::M, GridAutoFlow::RowDense),
                )
                .gap(px(6.0))
                .spanning(1, 2, cell("One"))
                .spanning(1, 2, cell("Two"))
                .child(cell("Three")),
        )
}

fn rtl_grid(cx: &App) -> impl IntoElement {
    let areas = || GridAreas::new(["aside main main", "aside aux ."]).unwrap();
    v_flex()
        .gap(spacing::X3)
        .child(Text::new("Right-to-left grid and row").variant(TextVariant::Subheader2))
        .child(
            ThemeProvider::new(cx.theme().clone())
                .id("layout-rtl")
                .direction(Direction::Rtl)
                .child(
                    v_flex()
                        .w_full()
                        .max_w(px(348.0))
                        .gap(spacing::X3)
                        .child(
                            Grid::new()
                                .areas(areas())
                                .gap(spacing::X2)
                                .area("aside", cell("Aside", cx))
                                .area("main", cell("Main", cx))
                                .area("aux", cell("Aux", cx))
                                .child(cell("Auto", cx)),
                        )
                        .child(
                            Grid::new()
                                .areas(areas())
                                .gap(spacing::X2)
                                .column_tracks(vec![
                                    GridTrack::Fixed(px(70.0)),
                                    GridTrack::Fraction(1.0),
                                    GridTrack::Fraction(2.0),
                                ])
                                .row_tracks(vec![GridTrack::Fixed(px(36.0)); 2])
                                .area("aside", cell("Aside", cx).h_full())
                                .area("main", cell("Main", cx))
                                .area("aux", cell("Aux", cx))
                                .child(cell("Auto", cx)),
                        )
                        .child(
                            Row::new()
                                .gap(spacing::X2)
                                .child(responsive_col("Three", Responsive::new(3), cx))
                                .child(Col::new().span(2))
                                .child(responsive_col("Four", Responsive::new(4), cx))
                                .child(responsive_col("Wrap five", Responsive::new(5), cx))
                                .child(responsive_col("Full width", Responsive::new(12), cx)),
                        ),
                ),
        )
}

fn mixed_tracks(cx: &App) -> impl IntoElement {
    v_flex()
        .gap(spacing::X3)
        .child(Text::new("Fixed and fractional grid tracks").variant(TextVariant::Subheader2))
        .child(
            Grid::new()
                .w_full()
                .max_w(px(780.0))
                .h(px(228.0))
                .spacing_gap(LayoutSpacing::units(2.0))
                .column_tracks(Responsive::new(vec![GridTrack::Fraction(1.0)]).at(
                    Breakpoint::M,
                    vec![
                        GridTrack::Fixed(px(128.0)),
                        GridTrack::Fraction(1.0),
                        GridTrack::Fraction(2.0),
                    ],
                ))
                .row_tracks(
                    Responsive::new(vec![
                        GridTrack::Fixed(px(36.0)),
                        GridTrack::Fixed(px(36.0)),
                        GridTrack::Fraction(2.0),
                        GridTrack::Fraction(1.0),
                    ])
                    .at(
                        Breakpoint::M,
                        vec![
                            GridTrack::Fixed(px(36.0)),
                            GridTrack::Fraction(1.0),
                            GridTrack::Fraction(2.0),
                        ],
                    ),
                )
                .areas(
                    Responsive::new(
                        GridAreas::new(["header", "navigation", "main", "footer"]).unwrap(),
                    )
                    .at(
                        Breakpoint::M,
                        GridAreas::new([
                            "header header header",
                            "navigation main footer",
                            "navigation main footer",
                        ])
                        .unwrap(),
                    ),
                )
                .area("header", cell("Header", cx).h_full())
                .area("navigation", cell("Navigation", cx).h_full())
                .area("main", cell("Main", cx).h_full())
                .area("footer", cell("Footer", cx).h_full()),
        )
}

fn intrinsic_tracks(cx: &App) -> impl IntoElement {
    let color = &cx.theme().color;
    let content = |widths: &[f32]| {
        h_flex()
            .flex_wrap()
            .gap(px(6.0))
            .bg(color.base_misc_light)
            .children(widths.iter().map(|&width| {
                div()
                    .flex_shrink_0()
                    .w(px(width))
                    .h(px(16.0))
                    .bg(color.base_brand)
            }))
    };
    v_flex()
        .gap(spacing::X3)
        .child(Text::new("Intrinsic grid tracks").variant(TextVariant::Subheader2))
        .child(Text::new(
            "Min-content, max-content, fit-content (60 px), and fractional remainder",
        ))
        .child(
            h_flex()
                .flex_wrap()
                .items_start()
                .gap(spacing::X4)
                .children([185.0, 360.0].map(|width| {
                    v_flex()
                        .gap(spacing::X1)
                        .child(Text::new(format!("{width} px")).color(TextColor::Secondary))
                        .child(
                            Grid::new()
                                .w(px(width))
                                .gap(px(10.0))
                                .column_tracks(vec![
                                    GridTrack::MinContent,
                                    GridTrack::MaxContent,
                                    GridTrack::FitContent(px(60.0)),
                                    GridTrack::Fraction(1.0),
                                ])
                                .areas(GridAreas::new(["minimum maximum fit remainder"]).unwrap())
                                .area("minimum", content(&[50.0, 40.0]))
                                .area("maximum", content(&[32.0, 9.0]))
                                .area("fit", content(&[40.0, 36.0]))
                                .area("remainder", div().bg(color.base_misc_light)),
                        )
                })),
        )
        .child(Text::new("A spanning sidebar sizes the fractional rows"))
        .child(
            Grid::new()
                .w(px(360.0))
                .gap(px(8.0))
                .column_tracks(vec![GridTrack::Fixed(px(120.0)), GridTrack::Fraction(1.0)])
                .row_tracks(vec![
                    GridTrack::Fixed(px(32.0)),
                    GridTrack::Fraction(1.0),
                    GridTrack::Fraction(2.0),
                ])
                .areas(GridAreas::new(["header header", "sidebar main", "sidebar footer"]).unwrap())
                .area("header", cell("Header", cx))
                .area("sidebar", cell("Sidebar", cx).h(px(145.0)))
                .area("main", cell("Main", cx))
                .area("footer", cell("Footer", cx)),
        )
}

fn bounded_tracks(cx: &App) -> impl IntoElement {
    let columns = vec![
        GridTrack::Percent(25.0),
        GridTrack::minmax(
            GridTrackBreadth::Fixed(px(140.0)),
            GridTrackMax::Fraction(1.0),
        ),
        GridTrack::Fraction(2.0),
    ];
    v_flex()
        .gap(spacing::X3)
        .child(Text::new("Percentage and minmax tracks").variant(TextVariant::Subheader2))
        .children([420.0, 560.0].map(|width| {
            v_flex()
                .w(px(width))
                .max_w_full()
                .gap(spacing::X1)
                .child(Text::new(format!("Up to {width} px")).color(TextColor::Secondary))
                .child(
                    Grid::new()
                        .w_full()
                        .h(px(72.0))
                        .gap(px(8.0))
                        .column_tracks(columns.clone())
                        .row_tracks(vec![GridTrack::Fixed(px(32.0)); 2])
                        .areas(
                            GridAreas::new(["percent minimum shares", "span span aside"]).unwrap(),
                        )
                        .area("percent", cell("25%", cx))
                        .area("minimum", cell("140 px minimum", cx))
                        .area("shares", cell("2 shares", cx))
                        .area("span", cell("Spans two tracks", cx))
                        .area("aside", cell("Aside", cx)),
                )
        }))
}

fn scoped_spacing(cx: &App) -> impl IntoElement {
    v_flex()
        .gap(spacing::X3)
        .child(Text::new("Scoped spacing").variant(TextVariant::Subheader2))
        .child(spaced_cells("Default spacing", cx))
        .child(
            LayoutProvider::new()
                .id("layout-gallery-spacing")
                .spacing_base(px(6.0))
                .container_gutter(LayoutSpacing::units(2.0))
                .container_gutter_at(Breakpoint::M, LayoutSpacing::units(4.0))
                .container_row_gap(LayoutSpacing::units(1.0))
                .flex()
                .flex_col()
                .gap(spacing::X3)
                .child(spaced_cells("6 px base", cx))
                .child(
                    LayoutProvider::new()
                        .id("layout-gallery-nested-spacing")
                        .spacing_base(px(10.0))
                        .child(spaced_cells("Nested 10 px base", cx)),
                ),
        )
}

fn spaced_cells(label: &'static str, cx: &App) -> impl IntoElement {
    let theme = cx.theme();
    Container::responsive()
        .border_1()
        .border_color(theme.color.line_generic)
        .child(
            Row::new().child(
                Col::new().child(
                    Flex::row()
                        .padding(LayoutSpacing::HALF)
                        .spacing_gap(LayoutSpacing::units(2.0))
                        .child(cell(label, cx))
                        .child(cell("Sibling", cx)),
                ),
            ),
        )
        .child(
            Row::new().child(
                Col::new().child(
                    LayoutBox::new()
                        .padding_inline(
                            Responsive::new(LayoutSpacing::HALF)
                                .at(Breakpoint::M, LayoutSpacing::units(1.0)),
                        )
                        .child(cell("Responsive padding", cx)),
                ),
            ),
        )
}
