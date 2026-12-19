use gpui::{
    Bounds, Edges, Hsla, IntoElement, PathBuilder, PathStyle, Pixels, Point, StrokeOptions, Styled,
    canvas, point, px, size,
};
use lyon::{
    geom::{Angle, SvgArc},
    math::vector,
    path::{ArcFlags, LineCap},
};

use crate::styling::{CornerRadii, scale_from_center};

use super::button::ButtonBorderStyle;

#[derive(Clone, Copy)]
pub(super) struct RoundedFace {
    pub background: Hsla,
    pub corners: CornerRadii,
    pub border: Option<Hsla>,
}

impl RoundedFace {
    pub fn element_with_border(self, border_width: Pixels, scale: f32) -> impl IntoElement {
        self.element_with_edges(
            border_width.into(),
            border_width,
            ButtonBorderStyle::Solid,
            scale,
        )
    }

    pub fn element_with_edges(
        self,
        layout: Edges<Pixels>,
        border_width: Pixels,
        border_style: ButtonBorderStyle,
        scale: f32,
    ) -> impl IntoElement {
        canvas(
            |_, _, _| {},
            move |bounds, (), window, _| {
                if bounds.size.width <= Pixels::ZERO || bounds.size.height <= Pixels::ZERO {
                    return;
                }
                let corners =
                    fitted_corners(bounds, offset_corners(self.corners, scale, Pixels::ZERO));
                if let Ok(path) = rounded_path(PathBuilder::fill(), bounds, corners).build() {
                    window.paint_path(path, self.background);
                }
                if let Some(color) = self.border {
                    let width = (border_width * scale)
                        .min(bounds.size.width / 2.0)
                        .min(bounds.size.height / 2.0);
                    if width >= px(0.5) {
                        let left = layout.left > Pixels::ZERO;
                        let right = layout.right > Pixels::ZERO;
                        let inset =
                            border_inset(border_width, border_style, scale).min(width / 2.0);
                        if let Ok(path) =
                            border_path(bounds, corners, left, right, width, inset, border_style)
                                .build()
                        {
                            let clip =
                                (inset < width / 2.0).then_some(gpui::ContentMask { bounds });
                            window.with_content_mask(clip, |window| window.paint_path(path, color));
                        }
                    }
                }
            },
        )
        .absolute()
        .top(-layout.top * scale)
        .right(-layout.right * scale)
        .bottom(-layout.bottom * scale)
        .left(-layout.left * scale)
    }
}

pub(super) struct FocusOutline {
    pub color: Hsla,
    pub width: Pixels,
    pub offset: Pixels,
    pub style: ButtonBorderStyle,
}

impl FocusOutline {
    pub fn element(
        self,
        layout: Edges<Pixels>,
        corners: CornerRadii,
        scale: f32,
    ) -> impl IntoElement {
        canvas(
            |_, _, _| (),
            move |bounds, (), window, _| {
                let bounds = scale_from_center(bounds, scale);
                let corners = fitted_corners(bounds, offset_corners(corners, scale, Pixels::ZERO));
                let width = self.width * scale;
                let offset = self.offset * scale + width / 2.0;
                let outline = bounds.dilate(offset);
                if outline.size.width <= Pixels::ZERO || outline.size.height <= Pixels::ZERO {
                    return;
                }
                let corners = fitted_corners(outline, offset_corners(corners, 1.0, offset));
                if let Ok(path) =
                    stroke_path(outline, corners, true, true, width, self.style).build()
                {
                    window.paint_path(path, self.color);
                }
            },
        )
        .absolute()
        .top(-layout.top)
        .right(-layout.right)
        .bottom(-layout.bottom)
        .left(-layout.left)
    }
}

fn border_inset(width: Pixels, style: ButtonBorderStyle, scale: f32) -> Pixels {
    let half = width / 2.0;
    // Snap whole CSS pixel dotted borders before the press transform changes their scale.
    if style == ButtonBorderStyle::Dotted && width >= px(2.0) && width.floor() == width {
        half.floor() * scale
    } else {
        half * scale
    }
}

fn border_path(
    bounds: Bounds<Pixels>,
    corners: CornerRadii,
    left: bool,
    right: bool,
    width: Pixels,
    inset: Pixels,
    style: ButtonBorderStyle,
) -> PathBuilder {
    let left_inset = if left { inset } else { Pixels::ZERO };
    let right_inset = if right { inset } else { Pixels::ZERO };
    let bounds = Bounds::new(
        point(bounds.left() + left_inset, bounds.top() + inset),
        size(
            bounds.size.width - left_inset - right_inset,
            bounds.size.height - inset * 2.0,
        ),
    );
    let corners = offset_corners(corners, 1.0, -inset);
    stroke_path(bounds, corners, left, right, width, style)
}

fn border_perimeter(
    bounds: Bounds<Pixels>,
    corners: CornerRadii,
    left: bool,
    right: bool,
) -> Pixels {
    let radius_sum =
        corners.top_left + corners.top_right + corners.bottom_left + corners.bottom_right;
    let vertical_edges = u8::from(left) + u8::from(right);
    bounds.size.width * 2.0 + bounds.size.height * f32::from(vertical_edges)
        - radius_sum * (2.0 - std::f32::consts::FRAC_PI_2)
}

fn dot_count(perimeter: Pixels, width: Pixels) -> f32 {
    (f32::from(perimeter) / f32::from(width * 2.0))
        .round()
        .max(1.0)
}

fn stroke_path(
    bounds: Bounds<Pixels>,
    corners: CornerRadii,
    left: bool,
    right: bool,
    width: Pixels,
    style: ButtonBorderStyle,
) -> PathBuilder {
    let stroke = StrokeOptions {
        line_width: f32::from(width),
        line_cap: LineCap::Round,
        ..Default::default()
    };
    let mut path = match style {
        ButtonBorderStyle::Dotted => {
            let perimeter = border_perimeter(bounds, corners, left, right);
            let dots = dot_count(perimeter, width);
            let dash = px(0.05);
            PathBuilder::stroke(width)
                .with_style(PathStyle::Stroke(stroke))
                .dash_array(&[dash, perimeter / dots - dash])
        }
        ButtonBorderStyle::Dashed => {
            PathBuilder::stroke(width).dash_array(&[width * 3.0, width * 2.0])
        }
        _ => PathBuilder::stroke(width),
    };
    match (left, right) {
        (true, true) => return rounded_path(path, bounds, corners),
        (false, false) => {
            path.move_to(bounds.origin);
            path.line_to(point(bounds.right(), bounds.top()));
            path.move_to(point(bounds.left(), bounds.bottom()));
            path.line_to(bounds.bottom_right());
        }
        (left, _) => {
            let (start, end, index) = if left {
                (
                    bounds.bottom_right(),
                    point(bounds.right(), bounds.top()),
                    2,
                )
            } else {
                (bounds.origin, point(bounds.left(), bounds.bottom()), 0)
            };
            path.move_to(start);
            for &(radius, from, to) in &corner_arcs(bounds, corners)[index..index + 2] {
                path.line_to(from);
                if radius > Pixels::ZERO {
                    path.arc_to(point(radius, radius), Pixels::ZERO, false, true, to);
                }
            }
            path.line_to(end);
        }
    }
    path
}

pub(super) fn fitted_corners(bounds: Bounds<Pixels>, corners: CornerRadii) -> CornerRadii {
    let mut scale = 1.0_f32;
    for (span, radius_sum) in [
        (bounds.size.width, corners.top_left + corners.top_right),
        (
            bounds.size.width,
            corners.bottom_left + corners.bottom_right,
        ),
        (bounds.size.height, corners.top_left + corners.bottom_left),
        (bounds.size.height, corners.top_right + corners.bottom_right),
    ] {
        if radius_sum > span {
            scale = scale.min(f32::from(span) / f32::from(radius_sum));
        }
    }
    offset_corners(corners, scale, Pixels::ZERO)
}

pub(super) fn offset_corners(corners: CornerRadii, scale: f32, offset: Pixels) -> CornerRadii {
    let radius = |value: Pixels| (value * scale + offset).max(Pixels::ZERO);
    CornerRadii {
        top_left: radius(corners.top_left),
        top_right: radius(corners.top_right),
        bottom_right: radius(corners.bottom_right),
        bottom_left: radius(corners.bottom_left),
    }
}

fn rounded_path(
    mut path: PathBuilder,
    bounds: Bounds<Pixels>,
    corners: CornerRadii,
) -> PathBuilder {
    path.move_to(point(bounds.left() + corners.top_left, bounds.top()));
    for (radius, from, to) in corner_arcs(bounds, corners) {
        path.line_to(from);
        if radius > Pixels::ZERO {
            path.arc_to(point(radius, radius), Pixels::ZERO, false, true, to);
        }
    }
    path.close();
    path
}

pub(super) fn rounded_outline(bounds: Bounds<Pixels>, corners: CornerRadii) -> Vec<Point<Pixels>> {
    let mut outline = Vec::with_capacity(36);
    for (radius, from, to) in corner_arcs(bounds, corners) {
        outline.push(from);
        if radius > Pixels::ZERO {
            let radius = f32::from(radius);
            SvgArc {
                from: from.into(),
                to: to.into(),
                radii: vector(radius, radius),
                x_rotation: Angle::zero(),
                flags: ArcFlags {
                    large_arc: false,
                    sweep: true,
                },
            }
            .for_each_flattened(0.1, &mut |segment| outline.push(segment.to.into()));
        }
    }
    outline
}

fn corner_arcs(
    bounds: Bounds<Pixels>,
    corners: CornerRadii,
) -> [(Pixels, Point<Pixels>, Point<Pixels>); 4] {
    let left = bounds.left();
    let right = bounds.right();
    let top = bounds.top();
    let bottom = bounds.bottom();
    [
        (
            corners.top_right,
            point(right - corners.top_right, top),
            point(right, top + corners.top_right),
        ),
        (
            corners.bottom_right,
            point(right, bottom - corners.bottom_right),
            point(right - corners.bottom_right, bottom),
        ),
        (
            corners.bottom_left,
            point(left + corners.bottom_left, bottom),
            point(left, bottom - corners.bottom_left),
        ),
        (
            corners.top_left,
            point(left, top + corners.top_left),
            point(left + corners.top_left, top),
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{Point, size};

    #[test]
    fn custom_button_keeps_its_dot_count_when_pressed() {
        for scale in [1.0, 0.96] {
            let width = px(5.0);
            let inset = border_inset(width, ButtonBorderStyle::Dotted, scale);
            let bounds = Bounds::new(Point::default(), size(px(196.0) * scale, px(60.0) * scale))
                .dilate(-inset);
            let corners = CornerRadii {
                top_left: px(40.0),
                top_right: px(20.0),
                bottom_left: px(20.0),
                bottom_right: px(40.0),
            };
            let perimeter =
                border_perimeter(bounds, offset_corners(corners, scale, -inset), true, true);
            assert_eq!(dot_count(perimeter, width * scale), 45.0);
        }
        assert_eq!(
            border_inset(px(1.0), ButtonBorderStyle::Dotted, 1.0),
            px(0.5)
        );
        assert_eq!(
            border_inset(px(5.0), ButtonBorderStyle::Solid, 1.0),
            px(2.5)
        );
        assert_eq!(
            border_inset(px(4.0), ButtonBorderStyle::Dotted, 0.96),
            px(1.92)
        );
    }

    #[test]
    fn asymmetric_corners_only_shrink_when_their_combined_radii_exceed_an_edge() {
        let corners = CornerRadii {
            top_left: px(40.0),
            top_right: px(20.0),
            bottom_left: px(20.0),
            bottom_right: px(40.0),
        };
        let bounds = Bounds::new(Point::default(), size(px(192.0), px(60.0)));
        assert_eq!(fitted_corners(bounds, corners), corners);
        let shorter = Bounds::new(Point::default(), size(px(192.0), px(30.0)));
        assert_eq!(fitted_corners(shorter, corners).top_left, px(20.0));
    }
}
