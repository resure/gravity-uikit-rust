use std::collections::{HashMap, HashSet};
use std::sync::OnceLock;
use std::time::{Duration, Instant};

use gpui::{
    App, ClipboardItem, Context, CursorStyle, Entity, IntoElement, Rgba, StyledText, Window, div,
    prelude::*, px, rgb,
};

use gravity_uikit::prelude::*;
use gravity_uikit::theme::{Colors, Theme, ThemeMode, direction, spacing};
use gravity_uikit::typography::selectable_styled_text;
use gravity_uikit::{
    ActionTooltip, Button, ButtonSize, ButtonView, Label, LabelSize, LabelTheme, LabelType,
    SegmentedRadioGroup, SegmentedRadioGroupOption, SegmentedRadioGroupSize, TextWhiteSpace,
};

use super::ExampleInfo;
use crate::viewport::horizontal_preview;

type ColorEntry = (&'static str, &'static str, &'static str);
type TokenColors = HashMap<&'static str, Rgba>;

macro_rules! entries {
    ($($name:literal => $title:literal, $description:literal;)*) => {
        &[$((concat!("--g-color-", $name), $title, $description)),*]
    };
}

#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Background {
    #[default]
    Normal,
    Brand,
    Dark,
}

impl Background {
    fn next(self) -> Self {
        match self {
            Self::Normal => Self::Brand,
            Self::Brand => Self::Dark,
            Self::Dark => Self::Normal,
        }
    }

    fn surface(self, theme: &Theme) -> Rgba {
        match self {
            Self::Normal => theme.color.base_background,
            Self::Brand => theme.color.base_brand,
            // Upstream ColorPanel.scss keeps this preview surface fixed across themes.
            Self::Dark => rgb(0x444444),
        }
    }
}

struct BackgroundTransition {
    source: Rgba,
    target: Background,
    started: Option<Instant>,
}

impl BackgroundTransition {
    const DURATION: Duration = Duration::from_millis(150);

    fn sample(&self, theme: &Theme, now: Instant) -> (Rgba, bool) {
        let target = self.target.surface(theme);
        let Some(started) = self.started else {
            return (target, false);
        };
        let elapsed = now.saturating_duration_since(started);
        if elapsed >= Self::DURATION || self.source == target {
            return (target, false);
        }
        let progress = elapsed.as_secs_f32() / Self::DURATION.as_secs_f32();
        let interpolate = |from, to| from + (to - from) * progress;
        (
            Rgba {
                r: interpolate(self.source.r, target.r),
                g: interpolate(self.source.g, target.g),
                b: interpolate(self.source.b, target.b),
                a: interpolate(self.source.a, target.a),
            },
            true,
        )
    }
}

struct Panel {
    title: &'static str,
    description: &'static str,
    entries: &'static [ColorEntry],
    bordered: bool,
    background: Background,
}

impl Panel {
    const fn new(
        title: &'static str,
        description: &'static str,
        entries: &'static [ColorEntry],
    ) -> Self {
        Self {
            title,
            description,
            entries,
            bordered: false,
            background: Background::Normal,
        }
    }

    const fn bordered(mut self) -> Self {
        self.bordered = true;
        self
    }

    const fn dark(mut self) -> Self {
        self.background = Background::Dark;
        self
    }
}

const TEXT_PANELS: &[Panel] = &[
    Panel::new("Main", "Majority of all texts.", entries! {
        "text-primary" => "Primary", "Primary text on the page. It is default for headers, paragraphs, buttons.";
        "text-complementary" => "Complementary", "Complementary text on the page. Controls, notes, etc.";
        "text-secondary" => "Secondary", "Secondary text on the page. Captions, definitions, nonessential information.";
        "text-hint" => "Hint", "Control hint.";
    }),
    Panel::new("Semantic", "Texts with semantic meaning.", entries! {
        "text-info" => "Info", "Info text.";
        "text-info-heavy" => "Info Heavy", "Info text with underlay.";
        "text-positive" => "Positive", "Positive text.";
        "text-positive-heavy" => "Positive Heavy", "Positive text with underlay.";
        "text-warning" => "Warning", "Warning text.";
        "text-warning-heavy" => "Warning Heavy", "Warning text with underlay.";
        "text-danger" => "Danger", "Danger text.";
        "text-danger-heavy" => "Danger Heavy", "Danger text with underlay.";
        "text-utility" => "Utility", "For emphasizing, without semantic.";
        "text-utility-heavy" => "Utility Heavy", "Utility text with underlay.";
        "text-misc" => "Misc", "For emphasizing, without semantic.";
        "text-misc-heavy" => "Misc Heavy", "Misc text with underlay.";
    }),
    Panel::new("Brand", "Links and usernames.", entries! {
        "text-brand" => "Brand", "Brand text.";
        "text-link" => "Link", "Links.";
        "text-link-hover" => "Link Hover", "Hover for Link.";
        "text-link-visited" => "Link Visited", "Visited Link.";
        "text-link-visited-hover" => "Link Visited Hover", "Hover for Visited Link.";
    }),
    Panel::new("Always dark", "Dark text in both themes.", entries! {
        "text-dark-primary" => "Dark Primary", "Primary text over light background.";
        "text-dark-complementary" => "Dark Complementary", "Complementary text over light background.";
        "text-dark-secondary" => "Dark Secondary", "Secondary text over light background.";
        "text-dark-hint" => "Dark Hint", "Minimal contrast.";
    }).bordered(),
    Panel::new("Always light", "Texts over special backgrounds (blue, red, etc.).", entries! {
        "text-light-primary" => "Light Primary", "Primary text over dark background.";
        "text-light-complementary" => "Light Complementary", "Complementary text over dark background.";
        "text-light-secondary" => "Light Secondary", "Secondary text over dark background.";
        "text-light-hint" => "Light Hint", "Minimal contrast.";
    }).bordered().dark(),
    Panel::new("Main inversion", "Use with backgrounds that flip contrast (from low to high and vice versa).", entries! {
        "text-inverted-primary" => "Inverted Primary", "Primary text.";
        "text-inverted-complementary" => "Inverted Complementary", "Complementary text.";
        "text-inverted-secondary" => "Inverted Secondary", "Secondary text.";
        "text-inverted-hint" => "Inverted Hint", "Minimal contrast.";
    }).bordered().dark(),
];

const BACKGROUND_PANELS: &[Panel] = &[
    Panel::new("Basic", "Basic elements on the page. Simple blocks, hovers.", entries! {
        "base-background" => "Background", "Page's background.";
        "base-generic" => "Generic", "Generic gray base, buttons and other objects.";
        "base-generic-hover" => "Generic Hover", "Hover for Generic.";
        "base-generic-medium" => "Generic Medium", "Neutral blocks with medium contrast.";
        "base-generic-medium-hover" => "Generic Medium Hover", "Hover for Generic Medium.";
        "base-generic-accent" => "Generic Accent", "Background for controls (checkbox, radio, etc.).";
        "base-generic-accent-disabled" => "Generic Accent Disabled", "Disabled background for controls.";
        "base-generic-ultralight" => "Generic Ultralight", "Background with minimal contrast. Not recommended to use.";
        "base-simple-hover" => "Simple Hover", "Hover for transparent objects (works over light backgrounds).";
        "base-simple-hover-solid" => "Simple Hover Solid", "Hover for transparent objects (works over light backgrounds).";
    }).bordered(),
    Panel::new("Brand", "Brand buttons, controls and backgrounds.", entries! {
        "base-brand" => "Brand", "Background for accented object.";
        "base-brand-hover" => "Brand Hover", "Hover for Brand.";
        "base-selection" => "Selection", "Highlight selected objects in menus, calendars, etc.";
        "base-selection-hover" => "Selection Hover", "Hover for Selection.";
    }).bordered(),
    Panel::new("Light Semantic", "Colored blocks, states, etc.", entries! {
        "base-info-light" => "Info Light", "Info semantic background.";
        "base-info-light-hover" => "Info Light Hover", "Hover for Info.";
        "base-positive-light" => "Positive Light", "Positive semantic background.";
        "base-positive-light-hover" => "Positive Light Hover", "Hover for Positive.";
        "base-warning-light" => "Warning Light", "Warning semantic background.";
        "base-warning-light-hover" => "Warning Light Hover", "Hover for Warning.";
        "base-danger-light" => "Danger Light", "Negative semantic background.";
        "base-danger-light-hover" => "Danger Light Hover", "Hover for Danger.";
        "base-utility-light" => "Utility Light", "Utility semantic background.";
        "base-utility-light-hover" => "Utility Light Hover", "Hover for Utility.";
        "base-misc-light" => "Misc Light", "Uncategorized semantic background.";
        "base-misc-light-hover" => "Misc Light Hover", "Hover for Misc.";
        "base-neutral-light" => "Neutral Light", "Neutral semantic background.";
        "base-neutral-light-hover" => "Neutral Light Hover", "Hover for Neutral.";
    }),
    Panel::new("Medium semantic", "More explicit than Semantic palette.", entries! {
        "base-info-medium" => "Info Medium", "Info semantic background, medium accent.";
        "base-info-medium-hover" => "Info Medium Hover", "Hover for Info Medium.";
        "base-positive-medium" => "Positive Medium", "Positive semantic background, medium accent.";
        "base-positive-medium-hover" => "Positive Medium Hover", "Hover for Positive Medium.";
        "base-warning-medium" => "Warning Medium", "Warning semantic background, medium accent.";
        "base-warning-medium-hover" => "Warning Medium Hover", "Hover for Warning Medium.";
        "base-danger-medium" => "Danger Medium", "Danger semantic background, medium accent.";
        "base-danger-medium-hover" => "Danger Medium Hover", "Hover for Danger Medium.";
        "base-utility-medium" => "Utility Medium", "Utility semantic background, medium accent.";
        "base-utility-medium-hover" => "Utility Medium Hover", "Hover for Utility Medium.";
        "base-misc-medium" => "Misc Medium", "Uncategorized semantic background, medium accent.";
        "base-misc-medium-hover" => "Misc Medium Hover", "Hover for Misc Medium.";
        "base-neutral-medium" => "Neutral Medium", "Neutral semantic background, medium accent.";
        "base-neutral-medium-hover" => "Neutral Medium Hover", "Hover for Neutral Medium.";
    }),
    Panel::new("Heavy semantic", "Even more explicit than Semantic palette.", entries! {
        "base-info-heavy" => "Info Heavy", "Info semantic background, strong accent.";
        "base-info-heavy-hover" => "Info Heavy Hover", "Hover for Info Heavy.";
        "base-positive-heavy" => "Positive Heavy", "Positive semantic background, strong accent.";
        "base-positive-heavy-hover" => "Positive Heavy Hover", "Hover for Positive Heavy.";
        "base-warning-heavy" => "Warning Heavy", "Warning semantic background, strong accent.";
        "base-warning-heavy-hover" => "Warning Heavy Hover", "Hover for Warning Heavy.";
        "base-danger-heavy" => "Danger Heavy", "Negative semantic background, strong accent.";
        "base-danger-heavy-hover" => "Danger Heavy Hover", "Hover for Danger Heavy";
        "base-utility-heavy" => "Utility Heavy", "Utility semantic background, strong accent.";
        "base-utility-heavy-hover" => "Utility Heavy Hover", "Hover for Utility Heavy.";
        "base-misc-heavy" => "Misc Heavy", "Uncategorized semantic background, strong accent.";
        "base-misc-heavy-hover" => "Misc Heavy Hover", "Hover for Misc Heavy.";
        "base-neutral-heavy" => "Neutral Heavy", "Neutral semantic background, strong accent.";
        "base-neutral-heavy-hover" => "Neutral Heavy Hover", "Hover for Neutral Heavy.";
    }),
    Panel::new("Contrast", "Dark backgrounds in light themes, light backgrounds in dark themes.", entries! {
        "base-contrast" => "Contrast", "Controls and backgrounds.";
        "base-contrast-hover" => "Contrast Hover", "Hover for controls and backgrounds.";
        "base-contrast-simple-hover" => "Contrast Simple Hover", "Hover for transparent controls.";
        "base-contrast-accent-disabled" => "Contrast Accent Disabled", "Disabled active controls.";
    }).bordered(),
    Panel::new("Contrast Inverted", "Light backgrounds in light themes, dark backgrounds in dark themes.", entries! {
        "base-contrast-inverted" => "Contrast Inverted", "Controls and backgrounds.";
        "base-contrast-inverted-hover" => "Contrast Inverted Hover", "Hover for controls and backgrounds.";
        "base-contrast-inverted-simple-hover" => "Contrast Inverted Simple Hover", "Hover for transparent controls.";
        "base-contrast-inverted-accent-disabled" => "Contrast Inverted Accent Disabled", "Disabled active controls.";
    }).bordered(),
    Panel::new("Contrast Light", "Light backgrounds in both themes.", entries! {
        "base-contrast-light" => "Contrast Light", "Controls and backgrounds.";
        "base-contrast-light-hover" => "Contrast Light Hover", "Hover for controls and backgrounds.";
        "base-contrast-light-simple-hover" => "Contrast Light Simple Hover", "Hover for transparent controls.";
        "base-contrast-light-accent-disabled" => "Contrast Light Accent Disabled", "Disabled active controls.";
    }).bordered(),
    Panel::new("Contrast Dark", "Dark backgrounds in both themes.", entries! {
        "base-contrast-dark" => "Contrast Dark", "Controls and backgrounds.";
        "base-contrast-dark-hover" => "Contrast Dark Hover", "Hover for controls and backgrounds.";
        "base-contrast-dark-simple-hover" => "Contrast Dark Simple Hover", "Hover for transparent controls.";
        "base-contrast-dark-accent-disabled" => "Contrast Dark Accent Disabled", "Disabled active controls.";
    }).bordered(),
    Panel::new("Floats", "Backgrounds for popups and floating elements.", entries! {
        "base-float" => "Float", "Raised layers background.";
        "base-float-hover" => "Float Hover", "Hover for Float.";
        "base-float-medium" => "Float Medium", "Float for medium contrast.";
        "base-float-heavy" => "Float Heavy", "Float for strong contrast.";
        "base-float-accent" => "Float Accent", "Raised controls.";
        "base-float-accent-hover" => "Float Accent Hover", "Hover for Float Accent.";
        "base-modal" => "Modal", "Floating components with a veil.";
    }).bordered(),
];

const LINE_PANELS: &[Panel] = &[
    Panel::new("General", "General blocks. Active and selected elements.", entries! {
        "line-generic" => "Generic", "Button borders, dividers, basic block borders. Almost all lines.";
        "line-generic-hover" => "Generic Hover", "Hover for Generic.";
        "line-generic-active" => "Generic Active", "Active state for Generic.";
        "line-generic-accent" => "Generic Accent", "Control borders.";
        "line-generic-accent-hover" => "Generic Accent Hover", "Hover for Generic Accent.";
        "line-generic-solid" => "Solid", "Generic without transparency (to avoid collision artefacts).";
    }),
    Panel::new("Semantic", "Blocks with semantic meaning.", entries! {
        "line-info" => "Info", "Info blocks.";
        "line-positive" => "Positive", "Positive blocks.";
        "line-warning" => "Warning", "Warning blocks.";
        "line-danger" => "Danger", "Danger blocks. Blocks with negative context.";
        "line-utility" => "Utility", "Utility blocks.";
        "line-misc" => "Misc", "Uncategorized blocks.";
    }),
    Panel::new("Contrast", "Dividers, strokes and borders.", entries! {
        "line-contrast" => "Contrast", "Dark lines in light themes, light lines in dark themes.";
    }).bordered(),
    Panel::new("Contrast Inverted", "Dividers, strokes and borders.", entries! {
        "line-contrast-inverted" => "Contrast Inverted", "Light lines in light themes, dark lines in dark themes.";
    }).bordered(),
    Panel::new("Contrast Light", "Dividers, strokes and borders.", entries! {
        "line-contrast-light" => "Contrast Light", "Light lines in both themes.";
    }).bordered(),
    Panel::new("Contrast Dark", "Dividers, strokes and borders.", entries! {
        "line-contrast-dark" => "Contrast Dark", "Dark lines in both themes.";
    }).bordered(),
    Panel::new("Additional lines", "", entries! {
        "line-brand" => "Brand", "Brand control borders.";
    }),
];

const EFFECT_PANELS: &[Panel] = &[Panel::new(
    "Other",
    "",
    entries! {
        "sfx-veil" => "Veil", "Popup backdrop.";
        "sfx-shadow" => "Shadow", "Shadow for everything that might have it.";
        "sfx-shadow-light" => "Shadow Light", "Lighter version of shadow.";
        "sfx-shadow-heavy" => "Shadow Heavy", "Heavy shadows. DEPRECATED.";
        "sfx-fade" => "Fade", "Enlighten while loading.";
    },
)
.bordered()];

const MISC_PANELS: &[Panel] = &[
    Panel::new(
        "Scroll",
        "Scroll colors.",
        entries! {
            "scroll-track" => "Scroll Track", "Scroll background.";
            "scroll-handle" => "Scroll Handle", "The handle to move the scroll.";
            "scroll-handle-hover" => "Scroll Handle Hover", "Hover state for scroll handle.";
            "scroll-corner" => "Scroll Corner", "A corner where horizontal and vertical scrolls meet.";
        },
    ),
    Panel::new(
        "Axes",
        "Axes and guides for graphs and diagrams.",
        entries! {
            "infographics-axis" => "Axis", "Graph axis";
        },
    ),
    Panel::new(
        "Tooltips",
        "Tooltip with tiny transparency.",
        entries! {
            "infographics-tooltip-bg" => "Chart Tooltip BG", "Main background for tooltips.";
        },
    )
    .bordered(),
];

struct ColorStory {
    label: &'static str,
    title: &'static str,
    description: &'static str,
    panels: &'static [Panel],
}

const STORIES: &[ColorStory] = &[
    ColorStory {
        label: "Texts",
        title: "Texts",
        description: "Everything you need for writing texts.",
        panels: TEXT_PANELS,
    },
    ColorStory {
        label: "Backgrounds",
        title: "Backgrounds and underlays",
        description: "Blocks, zones, elements",
        panels: BACKGROUND_PANELS,
    },
    ColorStory {
        label: "Lines",
        title: "Lines",
        description: "Strokes, dividers, borders",
        panels: LINE_PANELS,
    },
    ColorStory {
        label: "Effects",
        title: "Effects",
        description: "Shadows, blackouts, etc.",
        panels: EFFECT_PANELS,
    },
    ColorStory {
        label: "Misc",
        title: "Misc",
        description: "Technical colors: scrolls, axes, tooltips.",
        panels: MISC_PANELS,
    },
    ColorStory {
        label: "Private",
        title: "Basic colors",
        description: "Private palette: colors are not for usage in services and components.",
        panels: &[],
    },
];

pub const EXAMPLES: &[ExampleInfo] = &[
    ExampleInfo {
        id: "texts",
        title: STORIES[0].label,
    },
    ExampleInfo {
        id: "backgrounds",
        title: STORIES[1].label,
    },
    ExampleInfo {
        id: "lines",
        title: STORIES[2].label,
    },
    ExampleInfo {
        id: "effects",
        title: STORIES[3].label,
    },
    ExampleInfo {
        id: "misc",
        title: STORIES[4].label,
    },
    ExampleInfo {
        id: "private",
        title: STORIES[5].label,
    },
];

#[derive(Default)]
struct TokenCache {
    source: Option<Colors>,
    values: TokenColors,
}

impl TokenCache {
    fn for_colors(&mut self, colors: &Colors) -> &TokenColors {
        if self.source.as_ref() != Some(colors) {
            self.values.clear();
            self.values.extend(colors.all());
            self.source = Some(*colors);
        }
        &self.values
    }
}

#[derive(Default)]
struct ColorsDemo {
    story_index: usize,
    show_selector: bool,
    tokens: TokenCache,
    backgrounds: HashMap<(usize, &'static str), BackgroundTransition>,
}

impl Render for ColorsDemo {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let story = &STORIES[self.story_index];
        let now = cx.background_executor().now();
        let demo = cx.entity();
        let theme = cx.theme();
        let rtl = direction(cx).is_rtl();
        let colors = self.tokens.for_colors(&theme.color);
        let contents = if story.panels.is_empty() {
            private_palette(theme, colors, rtl).into_any_element()
        } else {
            v_flex()
                .when(rtl, Styled::items_end)
                .gap(spacing::X6 * 2.0)
                .children(story.panels.iter().map(|panel| {
                    let key = (self.story_index, panel.title);
                    let (background, (surface, moving)) = self.backgrounds.get(&key).map_or_else(
                        || (panel.background, (panel.background.surface(theme), false)),
                        |transition| (transition.target, transition.sample(theme, now)),
                    );
                    color_panel(
                        panel,
                        key,
                        background,
                        surface,
                        colors,
                        theme,
                        rtl,
                        demo.clone(),
                    )
                    .when(moving, gravity_uikit::styling::animate_visible)
                }))
                .into_any_element()
        };

        v_flex()
            .gap(spacing::X5)
            .when(self.show_selector, |root| {
                root.child(horizontal_preview(
                    "colors-stories",
                    SegmentedRadioGroup::new("colors-story")
                        .width(gravity_uikit::SegmentedRadioGroupWidth::Intrinsic)
                        .size(SegmentedRadioGroupSize::M)
                        .value(story.label)
                        .options(
                            STORIES
                                .iter()
                                .map(|story| {
                                    SegmentedRadioGroupOption::new(story.label, story.label)
                                })
                                .collect(),
                        )
                        .on_change(move |value, _, cx| {
                            if let Some(index) = STORIES
                                .iter()
                                .position(|story| story.label == value.as_ref())
                            {
                                demo.update(cx, |this, cx| {
                                    this.story_index = index;
                                    cx.notify();
                                });
                            }
                        }),
                ))
            })
            .child(
                v_flex()
                    .gap(spacing::X2)
                    .when(rtl, Styled::text_right)
                    .child(Text::new(story.title).variant(TextVariant::Display2))
                    .child(
                        Text::new(story.description)
                            .variant(TextVariant::Body2)
                            .white_space(TextWhiteSpace::Normal)
                            .color(TextColor::Secondary),
                    ),
            )
            .child(contents)
    }
}

fn color_panel(
    panel: &Panel,
    key: (usize, &'static str),
    background: Background,
    surface: Rgba,
    colors: &TokenColors,
    theme: &Theme,
    rtl: bool,
    demo: Entity<ColorsDemo>,
) -> gpui::Stateful<gpui::Div> {
    let contrast = background != Background::Normal;
    let text_color = if contrast {
        TextColor::LightPrimary
    } else {
        TextColor::Primary
    };

    let panel_element = v_flex()
        .id((key.1, key.0))
        .w_full()
        .max_w(px(1040.0))
        .gap(spacing::X3)
        .p(spacing::X5)
        .border_1()
        .border_color(if contrast {
            theme.color.line_light
        } else {
            theme.color.line_generic
        })
        .rounded(theme.radius.l)
        .bg(surface)
        .child(
            h_flex()
                .when(rtl, Styled::flex_row_reverse)
                .items_start()
                .justify_between()
                .gap(spacing::X3)
                .pb(spacing::X3)
                .border_b_1()
                .border_color(theme.color.line_generic)
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(spacing::X3)
                        .when(rtl, Styled::text_right)
                        .child(
                            Text::new(panel.title)
                                .variant(TextVariant::Header1)
                                .color(text_color),
                        )
                        .when(!panel.description.is_empty(), |title| {
                            title.child(
                                Text::new(panel.description)
                                    .white_space(TextWhiteSpace::Normal)
                                    .color(text_color),
                            )
                        }),
                )
                .child(
                    div()
                        .debug_selector(|| format!("color-switch-{}", panel.title))
                        .flex_shrink_0()
                        .child(
                            ActionTooltip::new("Switch background").trigger(
                                "switch-background-help",
                                Button::icon("switch-background", IconName::Bulb).accessibility_label("Switch background")
                                    .size(ButtonSize::S)
                                    .view(if contrast {
                                        ButtonView::ContrastLight
                                    } else {
                                        ButtonView::Outlined
                                    })
                                    .on_click(move |_, _, cx| {
                                        demo.update(cx, |this, cx| {
                                            let now=cx.background_executor().now();
                                            let source=this.backgrounds.get(&key).map_or(surface,|transition|transition.sample(cx.theme(),now).0);
                                            this.backgrounds.insert(
                                                key,
                                                BackgroundTransition {
                                                    source,
                                                    target: background.next(),
                                                    started: (!gravity_uikit::overlay::prefers_reduced_motion(cx)).then_some(now),
                                                },
                                            );
                                            cx.notify();
                                        });
                                    }),
                            ),
                        ),
                ),
        );
    let rows = v_flex().gap(spacing::X3).children(panel.entries.iter().map(
        |&(name, title, description)| {
            let color = colors[name];
            let title_color =
                if name.starts_with("--g-color-text-") && name != "--g-color-text-primary" {
                    color.into()
                } else {
                    text_color.color(theme)
                };
            let token = gpui::SharedString::from(format!("var({name})"));

            h_flex()
                .w_full()
                .when(rtl, Styled::flex_row_reverse)
                .items_center()
                .gap(spacing::X3)
                .child(
                    div()
                        .flex_shrink_0()
                        .size(px(48.0))
                        .rounded(theme.radius.l)
                        .bg(color)
                        .when(panel.bordered, |swatch| {
                            swatch.border_1().border_color(theme.color.line_generic)
                        }),
                )
                .child(
                    v_flex()
                        .flex_1()
                        .min_w_0()
                        .gap(spacing::X1)
                        .when(rtl, Styled::text_right)
                        .child(
                            h_flex()
                                .when(rtl, Styled::flex_row_reverse)
                                .items_center()
                                .min_w_0()
                                .debug_selector(|| format!("color-heading-{name}"))
                                .flex_wrap()
                                .gap_x(spacing::X2)
                                .gap_y(spacing::X1)
                                .child(
                                    div()
                                        .debug_selector(|| format!("color-title-{name}"))
                                        .max_w_full()
                                        .whitespace_normal()
                                        .text_variant(TextVariant::Subheader3, theme)
                                        .text_color(title_color)
                                        .child(selectable_styled_text(
                                            name,
                                            StyledText::new(title),
                                        )),
                                )
                                .child(
                                    Label::new(name)
                                        .size(LabelSize::S)
                                        .theme(LabelTheme::Unknown)
                                        .label_type(LabelType::Copy)
                                        .copy_text(token.clone())
                                        .content(
                                            Text::new(token)
                                                .variant(TextVariant::BodyShort)
                                                .color(TextColor::Complementary)
                                                .ellipsis(),
                                        ),
                                ),
                        )
                        .child(
                            Text::new(description)
                                .variant(TextVariant::Body2)
                                .white_space(TextWhiteSpace::Normal)
                                .color(text_color),
                        ),
                )
        },
    ));

    if contrast {
        let mut label_theme = theme.clone();
        label_theme.color.base_neutral_light = theme.color.base_contrast_light_simple_hover;
        label_theme.color.text_complementary = theme.color.text_light_primary;
        panel_element.child(
            ThemeProvider::new(label_theme)
                .bg(gpui::transparent_black())
                .child(rows),
        )
    } else {
        panel_element.child(rows)
    }
}

const PALETTE_TONES: &[&str] = &[
    "white",
    "black",
    "blue",
    "green",
    "yellow",
    "orange",
    "red",
    "purple",
    "cool-grey",
];
const PALETTE_STEPS: std::ops::RangeInclusive<usize> = 1..=20;

fn private_palette(theme: &Theme, colors: &TokenColors, rtl: bool) -> impl IntoElement {
    let rows = palette_rows(theme.mode);
    let names_width = px(140.0);
    let palette_row = || h_flex().when(rtl, Styled::flex_row_reverse);

    horizontal_preview(
        "colors-private-scroll",
        v_flex()
            .id("private-palette")
            .role(gpui::Role::Table)
            .aria_label("Private colors")
            .w(px(940.0))
            .flex_shrink_0()
            .child(
                palette_row()
                    .id("shade-headers")
                    .role(gpui::Role::Row)
                    .pb(px(10.0))
                    .child(
                        div()
                            .id("tone")
                            .role(gpui::Role::ColumnHeader)
                            .aria_label("Color")
                            .w(names_width),
                    )
                    .children(PALETTE_STEPS.map(|step| {
                        div()
                            .id(("shade", step))
                            .role(gpui::Role::ColumnHeader)
                            .aria_label((step * 50).to_string())
                            .w(spacing::X10)
                            .text_center()
                            .child(
                                Text::new((step * 50).to_string())
                                    .variant(TextVariant::Body2)
                                    .color(TextColor::Secondary),
                            )
                    })),
            )
            .children(rows.iter().enumerate().map(|(index, row)| {
                let (surface, text, hint) = match (row.tone, theme.mode.is_dark()) {
                    ("white", false) => (
                        Some(rgb(0x5c5c5c)),
                        TextColor::LightSecondary,
                        theme.color.text_light_hint,
                    ),
                    ("black", true) => (
                        Some(theme.color.base_contrast_light),
                        TextColor::DarkSecondary,
                        theme.color.text_dark_hint,
                    ),
                    _ => (None, TextColor::Secondary, theme.color.text_hint),
                };

                palette_row()
                    .id(("color-row", index))
                    .role(gpui::Role::Row)
                    .items_center()
                    .when_some(surface, |row, surface| row.bg(surface))
                    .child(
                        div()
                            .id("color")
                            .role(gpui::Role::RowHeader)
                            .aria_label(row.label.clone())
                            .w(names_width)
                            .when_else(
                                rtl,
                                |name| name.pl(spacing::X5).text_left(),
                                |name| name.pr(spacing::X5).text_right(),
                            )
                            .child(
                                Text::new(row.label.as_str())
                                    .variant(TextVariant::Body2)
                                    .color(text),
                            ),
                    )
                    .children(PALETTE_STEPS.zip(&row.cells).map(|(step, &token)| {
                        let cell = h_flex().items_center().justify_center().size(spacing::X10);
                        if let Some(name) = token {
                            let color = colors[name];
                            cell.id(name)
                                .role(gpui::Role::Cell)
                                .aria_label(format!("Copy var({name})"))
                                .debug_selector(move || name.into())
                                .bg(color)
                                .cursor(CursorStyle::DragCopy)
                                .on_click(move |_, _, cx| {
                                    cx.write_to_clipboard(ClipboardItem::new_string(format!(
                                        "var({name})"
                                    )));
                                })
                                .into_any_element()
                        } else {
                            cell.id(("missing", step))
                                .role(gpui::Role::Cell)
                                .aria_label(format!("{} {} unavailable", row.label, step * 50))
                                .child(Icon::new(IconName::Ban).size(spacing::X5).color(hint))
                                .into_any_element()
                        }
                    }))
            })),
    )
}

struct PaletteRow {
    tone: &'static str,
    label: String,
    cells: Vec<Option<&'static str>>,
}

fn palette_rows(mode: ThemeMode) -> &'static [PaletteRow] {
    static LIGHT: OnceLock<Vec<PaletteRow>> = OnceLock::new();
    static DARK: OnceLock<Vec<PaletteRow>> = OnceLock::new();
    static LIGHT_HC: OnceLock<Vec<PaletteRow>> = OnceLock::new();
    static DARK_HC: OnceLock<Vec<PaletteRow>> = OnceLock::new();
    let rows = match mode {
        ThemeMode::Light => &LIGHT,
        ThemeMode::Dark => &DARK,
        ThemeMode::LightHighContrast => &LIGHT_HC,
        ThemeMode::DarkHighContrast => &DARK_HC,
    };
    rows.get_or_init(|| {
        let available = palette_tokens(mode);
        let mut rows = Vec::with_capacity(PALETTE_TONES.len() * 2);
        for &tone in PALETTE_TONES {
            for suffix in ["", "-solid"] {
                let cells = PALETTE_STEPS
                    .map(|step| {
                        let name = format!("--g-color-private-{tone}-{}{suffix}", step * 50);
                        available.get(name.as_str()).copied()
                    })
                    .collect();
                rows.push(PaletteRow {
                    tone,
                    label: format!("{tone}{suffix}"),
                    cells,
                });
            }
        }
        rows
    })
}

fn palette_tokens(mode: ThemeMode) -> HashSet<&'static str> {
    const DEFAULT: &str = include_str!("../../../../assets/gravity/theme-default.generated.css");
    const HIGH_CONTRAST: &str = include_str!("../../../../assets/gravity/theme-hc.generated.css");
    let (css, selector) = match mode {
        ThemeMode::Light => (DEFAULT, ".g-root_theme_light {"),
        ThemeMode::Dark => (DEFAULT, ".g-root_theme_dark {"),
        ThemeMode::LightHighContrast => (HIGH_CONTRAST, ".g-root_theme_light-hc {"),
        ThemeMode::DarkHighContrast => (HIGH_CONTRAST, ".g-root_theme_dark-hc {"),
    };
    let declarations = css
        .split_once(selector)
        .unwrap()
        .1
        .split_once('}')
        .unwrap()
        .0;
    declarations
        .lines()
        .filter_map(|line| {
            let (name, _) = line.trim().split_once(':')?;
            name.starts_with("--g-color-private-").then_some(name)
        })
        .collect()
}

pub fn section(window: &mut Window, cx: &mut App) -> impl IntoElement {
    window.use_keyed_state("section-colors", cx, |_, _| ColorsDemo {
        show_selector: true,
        ..ColorsDemo::default()
    })
}

pub fn example(id: &'static str, window: &mut Window, cx: &mut App) -> impl IntoElement {
    let story_index = EXAMPLES
        .iter()
        .position(|example| example.id == id)
        .unwrap();
    window.use_keyed_state(("colors-example", story_index), cx, |_, _| ColorsDemo {
        story_index,
        ..ColorsDemo::default()
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn panel_switch_reverses_from_current_color_and_respects_reduced_motion(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(gravity_uikit::init);
        cx.update(|cx| {
            gravity_uikit::set_motion_preference(cx, gravity_uikit::MotionPreference::Full)
        });
        let (demo, cx) = cx.add_window_view(|_, _| ColorsDemo {
            story_index: 1,
            ..Default::default()
        });
        cx.run_until_parked();
        let switch = cx.debug_bounds("color-switch-Basic").unwrap().center();
        let sample = |cx: &mut gpui::VisualTestContext| {
            cx.read(|cx| {
                demo.read(cx).backgrounds[&(1, "Basic")]
                    .sample(cx.theme(), cx.background_executor().now())
            })
        };
        cx.simulate_click(switch, Default::default());
        let (start, moving) = sample(cx);
        assert!(moving);
        cx.executor().advance_clock(Duration::from_millis(75));
        let (middle, moving) = sample(cx);
        assert!(moving);
        assert_ne!(middle, start);
        cx.simulate_click(switch, Default::default());
        assert_eq!(sample(cx), (middle, true));
        cx.executor().advance_clock(BackgroundTransition::DURATION);
        assert_eq!(sample(cx), (rgb(0x444444), false));
        cx.update(|_, cx| {
            gravity_uikit::set_motion_preference(cx, gravity_uikit::MotionPreference::Reduced)
        });
        cx.simulate_click(switch, Default::default());
        assert_eq!(sample(cx), (start, false));
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn background_panel_reflows_without_losing_its_controls(cx: &mut gpui::TestAppContext) {
        cx.update(gravity_uikit::init);
        cx.update(gravity_uikit::text_input::init);
        let options = crate::Options {
            section: Some("colors".into()),
            example: Some("backgrounds".into()),
            bare: true,
            ..Default::default()
        };
        let (_, cx) = cx.add_window_view(|window, cx| crate::Gallery::new(options, window, cx));
        for width in [980., 320., 980.] {
            cx.simulate_resize(gpui::size(px(width), px(1400.)));
            cx.run_until_parked();
            let switch = cx.debug_bounds("color-switch-Basic").unwrap();
            let heading = cx
                .debug_bounds("color-heading---g-color-base-generic-medium-hover")
                .unwrap();
            let title = cx
                .debug_bounds("color-title---g-color-base-generic-medium-hover")
                .unwrap();
            assert!(switch.right() <= px(width) && switch.bottom() <= heading.top());
            assert!(title.left() >= heading.left() && title.right() <= heading.right());
            if width < 400. {
                assert!(heading.bottom() - title.bottom() >= px(24.));
            } else {
                assert_eq!(heading.size.height, px(24.));
            }
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn palette_scroll_and_copy_follow_direction(cx: &mut gpui::TestAppContext) {
        use gravity_uikit::theme::Direction;
        struct Preview(Direction, ThemeMode);
        impl Render for Preview {
            fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
                ThemeProvider::mode(self.1)
                    .direction(self.0)
                    .child(div().w_full().child(example("private", window, cx)))
            }
        }
        cx.update(gravity_uikit::init);
        for mode in [ThemeMode::Light, ThemeMode::Dark] {
            for direction in [Direction::Ltr, Direction::Rtl] {
                let (_, cx) = cx.add_window_view(|_, _| Preview(direction, mode));
                cx.simulate_resize(gpui::size(px(1100.), px(620.)));
                cx.run_until_parked();
                cx.simulate_resize(gpui::size(px(320.), px(620.)));
                cx.run_until_parked();
                cx.simulate_accessibility_activation();
                cx.run_until_parked();
                let tree = cx
                    .update(|window, _| window.debug_a11y_tree_json())
                    .unwrap();
                for label in [
                    "Private colors",
                    "ColumnHeader",
                    "RowHeader",
                    "Copy var(--g-color-private-blue-100)",
                    "unavailable",
                ] {
                    assert!(tree.contains(label), "Missing {label}");
                }
                let first = "--g-color-private-blue-50";
                let start = cx.debug_bounds(first).unwrap();
                assert!(
                    start.left() >= px(0.) && start.right() <= px(320.),
                    "{start:?}"
                );
                cx.update(|window, cx| window.focus_next(cx));
                cx.run_until_parked();
                cx.simulate_keystrokes(if direction.is_rtl() { "left" } else { "right" });
                cx.run_until_parked();
                let next = cx.debug_bounds("--g-color-private-blue-100").unwrap();
                assert_eq!(next, start, "{direction:?}");
                cx.simulate_click(next.center(), Default::default());
                assert_eq!(
                    cx.read(|cx| cx.read_from_clipboard().and_then(|item| item.text()))
                        .as_deref(),
                    Some("var(--g-color-private-blue-100)")
                );
            }
        }
    }

    #[test]
    fn token_cache_tracks_custom_colors_in_the_same_theme() {
        let mut cache = TokenCache::default();
        let mut colors = Colors::light();
        let key = "--g-color-base-brand";
        assert_eq!(cache.for_colors(&colors)[key], colors.base_brand);
        colors.base_brand = rgb(0x123456);
        assert_eq!(cache.for_colors(&colors)[key], rgb(0x123456));
        assert_eq!(cache.for_colors(&colors)[key], rgb(0x123456));
        let dark = Colors::dark();
        assert_eq!(
            cache.for_colors(&dark)["--g-color-base-background"],
            dark.base_background
        );
    }

    #[test]
    fn palette_cells_follow_each_themes_declarations() {
        for mode in [
            ThemeMode::Light,
            ThemeMode::Dark,
            ThemeMode::LightHighContrast,
            ThemeMode::DarkHighContrast,
        ] {
            let rows = palette_rows(mode);
            let tokens = palette_tokens(mode);
            let colors: TokenColors = Theme::mode(mode).color.all().into_iter().collect();
            assert_eq!(rows.len(), 18);
            assert_eq!(rows[0].label, "white");
            assert_eq!(rows[17].label, "cool-grey-solid");
            for row in rows {
                assert_eq!(row.cells.len(), 20);
                for (step, &cell) in PALETTE_STEPS.zip(&row.cells) {
                    let suffix = if row.label.ends_with("-solid") {
                        "-solid"
                    } else {
                        ""
                    };
                    let expected = format!("--g-color-private-{}-{}{suffix}", row.tone, step * 50);
                    assert_eq!(cell, tokens.get(expected.as_str()).copied());
                    if let Some(token) = cell {
                        assert!(colors.contains_key(token));
                    }
                }
            }
        }
    }
}
