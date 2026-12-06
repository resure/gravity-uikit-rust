use std::ops::Range;

use gpui::{Pixels, px};

use super::{GridTrack, GridTrackBreadth, GridTrackMax, sum_pixels};

pub(super) struct Contribution {
    pub span: Range<usize>,
    pub minimum: Pixels,
    pub preferred: Pixels,
}

#[derive(Clone, Copy)]
pub(super) struct TrackSize {
    pub minimum: Pixels,
    pub preferred: Pixels,
    pub fraction: f32,
    pub stretch: bool,
    pub percentage: Option<TrackPercentage>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) enum TrackPercentage {
    Fixed(f32),
    Minimum(f32),
}

impl TrackSize {
    pub fn fixed(size: Pixels) -> Self {
        Self {
            minimum: size,
            preferred: size,
            fraction: 0.0,
            stretch: false,
            percentage: None,
        }
    }

    fn relative(percent: f32) -> Self {
        Self {
            percentage: Some(TrackPercentage::Fixed(percent)),
            ..Self::fixed(Pixels::ZERO)
        }
    }
}

#[derive(Clone, Copy)]
enum Breadth {
    Fixed(Pixels),
    Auto,
    MinContent,
    MaxContent,
    FitContent(Pixels),
    Fraction(f32),
}

impl Breadth {
    fn resolve(breadth: GridTrackBreadth, available: Option<Pixels>) -> Self {
        match breadth {
            GridTrackBreadth::Fixed(size) => Self::Fixed(size.max(Pixels::ZERO)),
            GridTrackBreadth::Percent(percent) => available
                .map(|size| Self::Fixed(size * percentage(percent)))
                .unwrap_or(Self::Auto),
            GridTrackBreadth::Auto => Self::Auto,
            GridTrackBreadth::MinContent => Self::MinContent,
            GridTrackBreadth::MaxContent => Self::MaxContent,
        }
    }

    fn fixed(self) -> Option<Pixels> {
        match self {
            Self::Fixed(size) => Some(size),
            _ => None,
        }
    }

    fn contribution(self, item: &Contribution) -> Pixels {
        match self {
            Self::Fixed(size) => size,
            Self::MinContent => item.minimum,
            Self::Auto | Self::MaxContent => item.preferred,
            Self::FitContent(limit) => item.preferred.min(limit),
            Self::Fraction(_) => Pixels::ZERO,
        }
    }
}

#[derive(Clone, Copy)]
struct TrackDefinition {
    minimum: Breadth,
    maximum: Breadth,
    percentage: Option<TrackPercentage>,
}

impl TrackDefinition {
    fn new(track: GridTrack, available: Option<Pixels>) -> Self {
        use Breadth::{Auto, FitContent, Fixed, Fraction, MaxContent, MinContent};

        let (minimum, maximum) = match track {
            GridTrack::Fixed(size) => {
                let fixed = Fixed(size.max(Pixels::ZERO));
                (fixed, fixed)
            }
            GridTrack::Percent(percent) => {
                let breadth = Breadth::resolve(GridTrackBreadth::Percent(percent), available);
                (breadth, breadth)
            }
            GridTrack::Fraction(factor) => (Fixed(Pixels::ZERO), Fraction(normalize(factor))),
            GridTrack::Auto => (Auto, Auto),
            GridTrack::MinContent => (MinContent, MinContent),
            GridTrack::MaxContent => (MaxContent, MaxContent),
            GridTrack::FitContent(limit) => (Auto, FitContent(limit)),
            GridTrack::MinMax(minimum, maximum) => (
                Breadth::resolve(minimum, available),
                match maximum {
                    GridTrackMax::Breadth(breadth) => Breadth::resolve(breadth, available),
                    GridTrackMax::Fraction(factor) => Fraction(normalize(factor)),
                },
            ),
        };
        Self {
            minimum,
            maximum,
            percentage: match (track, available) {
                (GridTrack::Percent(percent), None) => {
                    Some(TrackPercentage::Fixed(percentage(percent)))
                }
                (
                    GridTrack::MinMax(
                        GridTrackBreadth::Percent(percent),
                        GridTrackMax::Fraction(_),
                    ),
                    None,
                ) => Some(TrackPercentage::Minimum(percentage(percent))),
                _ => None,
            },
        }
    }

    fn initial_size(self) -> TrackSize {
        let minimum = self.minimum.fixed().unwrap_or(Pixels::ZERO);
        let preferred = self.maximum.fixed().unwrap_or(minimum).max(minimum);
        TrackSize {
            minimum,
            preferred,
            fraction: match self.maximum {
                Breadth::Fraction(factor) => factor,
                _ => 0.0,
            },
            stretch: matches!(self.maximum, Breadth::Auto) && self.percentage.is_none(),
            percentage: self.percentage,
        }
    }

    fn minimum_contribution(self, item: &Contribution) -> Pixels {
        match self.minimum {
            Breadth::Auto => item.minimum,
            breadth => breadth.contribution(item),
        }
    }
}

fn normalize(value: f32) -> f32 {
    if value.is_finite() {
        value.max(0.0)
    } else {
        0.0
    }
}

pub(super) fn percentage(value: f32) -> f32 {
    normalize(value) / 100.0
}

pub(super) fn needs_intrinsic_size(track: GridTrack, available: Option<Pixels>) -> bool {
    let definition = TrackDefinition::new(track, available);
    definition.minimum.fixed().is_none()
        || !matches!(definition.maximum, Breadth::Fixed(_) | Breadth::Fraction(_))
}

pub(super) fn track_sizes(
    tracks: &[GridTrack],
    available: Option<Pixels>,
    gap: Pixels,
    contributions: &[Contribution],
) -> Vec<TrackSize> {
    let definitions: Vec<_> = tracks
        .iter()
        .map(|&track| TrackDefinition::new(track, available))
        .collect();
    let mut sizes: Vec<_> = definitions
        .iter()
        .map(|track| track.initial_size())
        .collect();
    for item in contributions.iter().filter(|item| item.span.len() == 1) {
        let index = item.span.start;
        let definition = definitions[index];
        let size = &mut sizes[index];
        size.minimum = size.minimum.max(definition.minimum_contribution(item));
        size.preferred = size
            .preferred
            .max(definition.maximum.contribution(item))
            .max(size.minimum);
    }
    let mut spanning: Vec<_> = contributions
        .iter()
        .filter(|item| item.span.len() > 1)
        .collect();
    spanning.sort_by_key(|item| item.span.len());
    for item in spanning {
        let flexible = sizes[item.span.clone()]
            .iter()
            .any(|track| track.fraction > 0.0);
        let gap = gap * item.span.len().saturating_sub(1) as f32;
        let mut minimum: Vec<_> = sizes[item.span.clone()]
            .iter()
            .map(|track| track.minimum)
            .collect();
        let minimum_limits: Vec<_> = item
            .span
            .clone()
            .map(|i| {
                if definitions[i].minimum.fixed().is_none()
                    && (!flexible || sizes[i].fraction > 0.0)
                {
                    px(f32::MAX)
                } else {
                    sizes[i].minimum
                }
            })
            .collect();
        let needed = if item.span.clone().all(|i| {
            matches!(
                definitions[i].minimum,
                Breadth::Fixed(_) | Breadth::MaxContent
            )
        }) {
            item.preferred
        } else {
            item.minimum
        };
        grow_to_fit(
            &mut minimum,
            &minimum_limits,
            (needed - gap).max(Pixels::ZERO),
        );
        let mut preferred: Vec<_> = item
            .span
            .clone()
            .zip(&minimum)
            .map(|(i, minimum)| sizes[i].preferred.max(*minimum))
            .collect();
        if !flexible {
            let preferred_limits: Vec<_> = item
                .span
                .clone()
                .zip(&preferred)
                .map(|(i, &current)| match definitions[i].maximum {
                    Breadth::Auto | Breadth::MaxContent => px(f32::MAX),
                    Breadth::FitContent(limit) => limit.max(current),
                    _ => current,
                })
                .collect();
            grow_to_fit(
                &mut preferred,
                &preferred_limits,
                (item.preferred - gap).max(Pixels::ZERO),
            );
        }
        for ((i, minimum), preferred) in item.span.clone().zip(minimum).zip(preferred) {
            sizes[i].minimum = minimum;
            sizes[i].preferred = preferred;
        }
    }
    sizes
}

fn grow_to_fit(values: &mut [Pixels], limits: &[Pixels], target: Pixels) {
    let mut remaining = target - sum_pixels(values.iter().copied());
    while remaining > px(0.001) {
        let count = values
            .iter()
            .zip(limits)
            .filter(|&(value, limit)| value < limit)
            .count();
        if count == 0 {
            break;
        }
        let share = remaining / count as f32;
        let mut added = Pixels::ZERO;
        for (value, limit) in values.iter_mut().zip(limits) {
            let step = share.min(*limit - *value);
            *value += step;
            added += step;
        }
        if added <= px(0.001) {
            break;
        }
        remaining -= added;
    }
}

fn fraction_unit(tracks: &[TrackSize], available: Pixels) -> Pixels {
    let mut free = available;
    let mut flexible: Vec<_> = tracks
        .iter()
        .filter(|track| {
            if track.fraction == 0.0 {
                free -= track.preferred;
                false
            } else {
                true
            }
        })
        .collect();
    loop {
        let factors: f32 = flexible.iter().map(|track| track.fraction).sum();
        if factors == 0.0 {
            return Pixels::ZERO;
        }
        let unit = free.max(Pixels::ZERO) / factors.max(1.0);
        let count = flexible.len();
        flexible.retain(|track| {
            if unit * track.fraction < track.minimum {
                free -= track.minimum;
                false
            } else {
                true
            }
        });
        if flexible.len() == count {
            return unit;
        }
    }
}

pub(super) fn definite_sizes(
    tracks: &[TrackSize],
    available: Pixels,
    gap: Pixels,
    stretch: bool,
) -> Vec<Pixels> {
    let target = (available - gap * tracks.len().saturating_sub(1) as f32).max(Pixels::ZERO);
    let mut widths: Vec<_> = tracks.iter().map(|track| track.minimum).collect();
    let limits: Vec<_> = tracks.iter().map(|track| track.preferred).collect();
    grow_to_fit(&mut widths, &limits, target);

    let remaining = (target - sum_pixels(widths.iter().copied())).max(Pixels::ZERO);
    if remaining > Pixels::ZERO {
        let unit = fraction_unit(tracks, target);
        for (width, track) in widths.iter_mut().zip(tracks) {
            *width = (*width).max(unit * track.fraction);
        }
        if stretch {
            let stretchable = tracks.iter().filter(|track| track.stretch).count();
            let extra = (target - sum_pixels(widths.iter().copied())).max(Pixels::ZERO)
                / stretchable.max(1) as f32;
            for (width, track) in widths.iter_mut().zip(tracks) {
                if track.stretch {
                    *width += extra;
                }
            }
        }
    }
    widths
}

pub(super) fn normalize_relative_tracks(tracks: &mut [TrackSize], gap: Pixels) {
    if tracks.iter().any(|track| track.stretch) {
        return;
    }
    if gap == Pixels::ZERO {
        let proportional: Option<Vec<_>> = tracks
            .iter()
            .map(|&track| match track.percentage {
                Some(TrackPercentage::Fixed(percent)) => Some(TrackSize::fixed(px(percent))),
                Some(TrackPercentage::Minimum(percent)) => Some(TrackSize {
                    fraction: track.fraction,
                    ..TrackSize::fixed(px(percent))
                }),
                None if track.minimum == Pixels::ZERO && track.preferred == Pixels::ZERO => {
                    Some(track)
                }
                None => None,
            })
            .collect();
        if let Some(proportional) = proportional {
            for (track, width) in
                tracks
                    .iter_mut()
                    .zip(definite_sizes(&proportional, px(1.0), gap, true))
            {
                *track = TrackSize::relative(f32::from(width));
            }
            return;
        }
    }
    loop {
        let fixed: f32 = tracks
            .iter()
            .filter_map(|track| match track.percentage {
                Some(TrackPercentage::Fixed(percent)) => Some(percent),
                _ => None,
            })
            .sum();
        let fractions: f32 = tracks.iter().map(|track| track.fraction).sum();
        // Fixed pixels and other track minimums can only reduce this upper bound on an fr.
        let unit = (1.0 - fixed).max(0.0) / fractions.max(1.0);
        let mut changed = false;
        for track in tracks.iter_mut() {
            if let Some(TrackPercentage::Minimum(percent)) = track.percentage
                && percent >= unit * track.fraction
            {
                *track = TrackSize::relative(percent);
                changed = true;
            }
        }
        if !changed {
            break;
        }
    }
}

pub(super) fn intrinsic_sizes(
    tracks: &[TrackSize],
    contributions: &[Contribution],
    gap: Pixels,
) -> Vec<Pixels> {
    let minimum_unit = tracks
        .iter()
        .filter(|track| track.fraction > 0.0)
        .map(|track| track.minimum / track.fraction.max(1.0))
        .fold(Pixels::ZERO, Pixels::max);
    let unit = contributions.iter().fold(minimum_unit, |unit, item| {
        let covered = &tracks[item.span.clone()];
        let gaps = gap * covered.len().saturating_sub(1) as f32;
        unit.max(fraction_unit(covered, item.preferred - gaps))
    });
    tracks
        .iter()
        .map(|track| track.preferred.max(unit * track.fraction))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn percentage_minimum_clamping_with_column_gaps_is_width_independent_only_above_the_limit() {
        let minimum = |percent| {
            GridTrack::MinMax(
                GridTrackBreadth::Percent(percent),
                GridTrackMax::Fraction(1.0),
            )
        };
        let gap = px(10.0);
        let columns = [
            minimum(30.0),
            GridTrack::Fraction(1.0),
            GridTrack::Fraction(2.0),
        ];
        let mut tracks = track_sizes(&columns, None, gap, &[]);
        normalize_relative_tracks(&mut tracks, gap);
        assert_eq!(tracks[0].percentage, Some(TrackPercentage::Fixed(0.3)));
        assert_eq!(tracks[0].fraction, 0.0);
        assert_eq!(tracks[1].fraction, 1.0);

        let columns = [
            minimum(20.0),
            GridTrack::Fraction(1.0),
            GridTrack::Fraction(2.0),
        ];
        let mut tracks = track_sizes(&columns, None, gap, &[]);
        normalize_relative_tracks(&mut tracks, gap);
        assert_eq!(tracks[0].percentage, Some(TrackPercentage::Minimum(0.2)));

        let mut tracks = track_sizes(&columns, None, Pixels::ZERO, &[]);
        normalize_relative_tracks(&mut tracks, Pixels::ZERO);
        assert_eq!(
            tracks
                .iter()
                .map(|track| track.percentage)
                .collect::<Vec<_>>(),
            [0.25, 0.25, 0.5].map(|share| Some(TrackPercentage::Fixed(share))),
        );
    }

    #[test]
    fn definite_auto_tracks_stretch_only_when_content_alignment_allows_it() {
        let contributions = [
            Contribution {
                span: 0..1,
                minimum: px(24.0),
                preferred: px(24.0),
            },
            Contribution {
                span: 1..2,
                minimum: px(40.0),
                preferred: px(40.0),
            },
        ];
        let available = px(148.0);
        let gap = px(8.0);
        let rows = track_sizes(
            &[GridTrack::Auto, GridTrack::Auto],
            Some(available),
            gap,
            &contributions,
        );
        assert_eq!(
            definite_sizes(&rows, available, gap, true),
            [px(62.0), px(78.0)]
        );
        assert_eq!(
            definite_sizes(&rows, available, gap, false),
            [px(24.0), px(40.0)]
        );
    }

    #[test]
    fn bounded_intrinsic_tracks_grow_before_fractional_tracks() {
        let items = [
            Contribution {
                span: 0..1,
                minimum: px(40.),
                preferred: px(90.),
            },
            Contribution {
                span: 1..2,
                minimum: px(20.),
                preferred: px(100.),
            },
        ];
        let tracks = track_sizes(
            &[
                GridTrack::Auto,
                GridTrack::FitContent(px(50.)),
                GridTrack::Fraction(2.),
            ],
            None,
            px(5.),
            &items,
        );
        assert_eq!(
            definite_sizes(&tracks, px(80.), px(5.), true),
            [px(45.), px(25.), px(0.)]
        );
        assert_eq!(
            definite_sizes(&tracks, px(200.), px(5.), true),
            [px(90.), px(50.), px(50.)]
        );
    }

    #[test]
    fn percentage_and_flexible_minimum_use_the_same_content_box() {
        let available = px(600.);
        let tracks = track_sizes(
            &[
                GridTrack::Percent(25.),
                GridTrack::minmax(
                    GridTrackBreadth::Fixed(px(180.)),
                    GridTrackMax::Fraction(1.),
                ),
                GridTrack::Fraction(2.),
            ],
            Some(available),
            px(10.),
            &[],
        );
        assert_eq!(
            definite_sizes(&tracks, available, px(10.), true),
            [px(150.), px(180.), px(250.)],
        );
    }

    #[test]
    fn a_bounded_track_keeps_its_minimum_when_the_maximum_is_smaller() {
        let item = Contribution {
            span: 0..1,
            minimum: px(32.),
            preferred: px(100.),
        };
        let tracks = track_sizes(
            &[GridTrack::minmax(
                GridTrackBreadth::MaxContent,
                GridTrackBreadth::Fixed(px(72.)),
            )],
            Some(px(80.)),
            Pixels::ZERO,
            &[item],
        );
        assert_eq!(
            definite_sizes(&tracks, px(80.), Pixels::ZERO, true),
            [px(100.)]
        );
    }

    #[test]
    fn indefinite_fractional_rows_include_spanning_content() {
        let item = Contribution {
            span: 1..3,
            minimum: px(111.),
            preferred: px(111.),
        };
        let tracks = track_sizes(
            &[
                GridTrack::Fixed(px(30.)),
                GridTrack::Fraction(1.),
                GridTrack::Fraction(2.),
            ],
            None,
            px(3.),
            &[],
        );
        assert_eq!(
            intrinsic_sizes(&tracks, &[item], px(3.)),
            [px(30.), px(36.), px(72.)]
        );
    }
}
