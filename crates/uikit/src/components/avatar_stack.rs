//! Gravity [`AvatarStack`] — a horizontal stack of overlapping [`Avatar`]s with a “+N” badge
//! for the remaining items.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/AvatarStack/`: `AvatarStack.tsx`,
//! `AvatarStack.scss` (CSS block `.g-avatar-stack`), `AvatarStackItem.tsx`, `AvatarStackMore.tsx`
//! and `AvatarStackMoreButton.tsx`. Covered: `overlapSize`, `max`, `total`, `size`, the
//! `counter`/`dots` more variants, the default 1px more-button border and the
//! `AVATAR_STACK_DEFAULT_MAX` / `COMPONENT_SIZE_TO_MORE_ICON_SIZE` constants.
//!
//! Deviations from the web component:
//!
//! * Children are `Avatar` values. [`AvatarStack::render_more`] can wrap the more badge in a
//!   tooltip or another custom element.
//! * The web component relies on `z-index` to paint the first avatar above the following ones.
//!   GPUI has no `z-index`, so the items are placed with explicit absolute offsets (the stack
//!   width is the sum of the item sizes minus the overlaps) and mounted in reverse order: the
//!   visual result — each earlier avatar overlapping and painting over the next — matches.
//! * `onClick` of `AvatarStack.MoreButton` is exposed as [`AvatarStack::on_more_click`]; keyboard
//!   activation (Enter/Space) comes for free through GPUI's focus handling.

use std::fmt;
use std::rc::Rc;

use gpui::{
    AnyElement, App, AvailableSpace, Bounds, ClickEvent, ContentMask, Element, ElementId,
    GlobalElementId, Hsla, InspectorElementId, IntoElement, LayoutId, ParentElement, Pixels,
    RenderOnce, SharedString, Size, StatefulInteractiveElement, Style, Styled, Window, div,
    prelude::*, px,
};

use crate::components::avatar::{Avatar, AvatarSize};
use crate::icons::{Icon, IconName};
use crate::styling::{keyboard_focus_ring, keyed_focus_handle};
use crate::theme::{ActiveTheme, TextMetrics, Theme, direction, spacing};
use crate::typography::TextStyled;

/// The default amount of avatars shown before the more badge (`AVATAR_STACK_DEFAULT_MAX`).
pub const AVATAR_STACK_DEFAULT_MAX: usize = 3;

/// How much each avatar overlaps the next one, mirroring Gravity's `overlapSize` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarStackOverlap {
    /// 4px (`--g-spacing-1`). The default; recommended for `xs`–`m` avatars.
    #[default]
    S,
    /// 8px (`--g-spacing-2`). Recommended for `l`.
    M,
    /// 12px (`--g-spacing-3`). Recommended for `xl`.
    L,
}

impl AvatarStackOverlap {
    /// The Gravity CSS name, e.g. `"s"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
        }
    }

    /// The overlap in pixels (`--_--overlap`).
    pub fn overlap(self) -> Pixels {
        match self {
            Self::S => spacing::X1,
            Self::M => spacing::X2,
            Self::L => spacing::X3,
        }
    }
}

/// How the “remaining avatars” badge is drawn, mirroring Gravity's `moreVariant` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum AvatarStackMoreVariant {
    /// A `+N` counter. The default.
    #[default]
    Counter,
    /// An ellipsis icon.
    Dots,
}

impl AvatarStackMoreVariant {
    /// The Gravity CSS name, `"counter"` or `"dots"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Counter => "counter",
            Self::Dots => "dots",
        }
    }
}

/// The font of the `+N` label in the more badge (`&__more_size_*` in `AvatarStack.scss`).
fn more_text_metrics(size: AvatarSize, theme: &Theme) -> TextMetrics {
    let typography = &theme.typography;
    match size {
        AvatarSize::X3s | AvatarSize::X2s | AvatarSize::Xs => typography.caption_1,
        AvatarSize::S => typography.caption_2,
        AvatarSize::M | AvatarSize::L => typography.body_1,
        AvatarSize::Xl => typography.body_2,
    }
}

/// The “remaining avatars” badge: a circle with `+N` or an ellipsis (Gravity's
/// `AvatarStack.More`).
#[derive(Clone, Debug, IntoElement)]
pub struct AvatarStackMore {
    count: usize,
    size: AvatarSize,
    variant: AvatarStackMoreVariant,
    border_color: Option<Hsla>,
    show_border: bool,
}

impl AvatarStackMore {
    /// A counter badge for `count` hidden avatars, with the default `m` size.
    pub fn new(count: usize) -> Self {
        Self {
            count,
            size: AvatarSize::M,
            variant: AvatarStackMoreVariant::Counter,
            border_color: None,
            show_border: true,
        }
    }

    /// The size of the badge. Matches the size of the stacked avatars.
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Counter (`+N`, default) or dots (ellipsis icon).
    pub fn variant(mut self, variant: AvatarStackMoreVariant) -> Self {
        self.variant = variant;
        self
    }

    /// The 1px border colour; defaults to `--g-color-line-generic-solid`.
    pub fn border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.border_color = Some(color.into());
        self.show_border = true;
        self
    }

    /// Removes the 1px border.
    pub fn border_none(mut self) -> Self {
        self.show_border = false;
        self
    }
}

impl RenderOnce for AvatarStackMore {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme();
        let side = self.size.size();
        let mut badge = div()
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .w(side)
            .h(side)
            .rounded(px(100.0))
            .bg(theme.color.base_generic)
            .text_metrics(more_text_metrics(self.size, theme), theme)
            .text_color(theme.color.text_primary);
        if self.show_border {
            let color = self
                .border_color
                .unwrap_or_else(|| theme.color.line_generic_solid.into());
            badge = badge.border_1().border_color(color);
        }

        match self.variant {
            AvatarStackMoreVariant::Counter => {
                let prefix = if direction(cx).is_rtl() {
                    "\u{200f}+"
                } else {
                    "+"
                };
                badge.child(SharedString::from(format!("{prefix}{}", self.count)))
            }
            AvatarStackMoreVariant::Dots => {
                badge.child(Icon::new(IconName::Ellipsis).size(self.size.icon_size()))
            }
        }
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
type MoreRenderer = Box<dyn FnOnce(usize) -> AnyElement>;

/// A clickable “remaining avatars” badge (Gravity's `AvatarStack.MoreButton`).
#[derive(IntoElement)]
pub struct AvatarStackMoreButton {
    id: SharedString,
    more: AvatarStackMore,
    accessibility_label: Option<SharedString>,
    on_click: Option<ClickHandler>,
}

impl AvatarStackMoreButton {
    /// A counter button for `count` hidden avatars with an element id and the default `m` size.
    pub fn new(id: impl Into<SharedString>, count: usize) -> Self {
        Self {
            id: id.into(),
            more: AvatarStackMore::new(count),
            accessibility_label: None,
            on_click: None,
        }
    }

    pub fn accessibility_label(mut self, label: impl Into<SharedString>) -> Self {
        let label = label.into();
        self.accessibility_label = (!label.is_empty()).then_some(label);
        self
    }

    /// The size of the badge.
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.more = self.more.size(size);
        self
    }

    /// Counter (`+N`, default) or dots (ellipsis icon).
    pub fn variant(mut self, variant: AvatarStackMoreVariant) -> Self {
        self.more = self.more.variant(variant);
        self
    }

    /// The 1px border colour.
    pub fn border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.more = self.more.border_color(color);
        self
    }

    /// Removes the 1px border.
    pub fn border_none(mut self) -> Self {
        self.more = self.more.border_none();
        self
    }

    /// The click handler. Keyboard activation (Enter/Space) works whenever the button is focused.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl fmt::Debug for AvatarStackMoreButton {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AvatarStackMoreButton")
            .field("id", &self.id)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for AvatarStackMoreButton {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let element_id = ElementId::Name(self.id.clone());
        let focus = keyed_focus_handle(element_id.clone(), window, cx)
            .0
            .tab_stop(true);
        let button = div()
            .id(element_id)
            .role(gpui::Role::Button)
            .aria_label(
                self.accessibility_label
                    .unwrap_or_else(|| format!("and {} more", self.more.count).into()),
            )
            .flex()
            .flex_shrink_0()
            .rounded(px(100.0))
            .cursor_pointer()
            .track_focus(&focus)
            .child(self.more);
        let mut button = keyboard_focus_ring(
            button,
            &focus,
            cx.theme().color.line_focus,
            px(0.0),
            window,
            cx,
        );
        if let Some(handler) = self.on_click {
            button = button.on_click(move |event, window, cx| handler(event, window, cx));
        }
        button
    }
}

struct OverflowBadge {
    badge: AnyElement,
    measured_size: Option<Size<Pixels>>,
    overlap: Pixels,
    rtl: bool,
}

impl Element for OverflowBadge {
    type RequestLayoutState = ();
    type PrepaintState = ();

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        let layout_id = if let Some(size) = self.measured_size {
            let mut style = Style::default();
            style.size = size.map(Into::into);
            window.request_layout(style, [], cx)
        } else {
            self.badge.request_layout(window, cx)
        };
        (layout_id, ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        mut bounds: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        let origin = bounds.origin;
        let mut prepaint = |window: &mut Window| {
            if self.measured_size.is_some() {
                self.badge.prepaint_at(origin, window, cx);
            } else {
                self.badge.prepaint(window, cx);
            }
        };
        let overlap = self.overlap.min(bounds.size.width);
        if overlap == px(0.0) {
            return prepaint(window);
        }
        bounds.size.width -= overlap;
        if !self.rtl {
            bounds.origin.x += overlap;
        }
        // Keep the badge visible through the rounded avatar corners while clipping its hitbox.
        window.with_content_mask(Some(ContentMask { bounds }), prepaint);
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) {
        self.badge.paint(window, cx);
    }
}

/// A stack of overlapping avatars with a badge for the hidden rest.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Avatar, AvatarStack};
/// # fn build() -> impl gpui::IntoElement {
/// AvatarStack::new("team")
///     .avatars([Avatar::text("Charles Darwin"), Avatar::text("Isaac Newton")])
///     .max(1)
/// # }
/// ```
#[derive(IntoElement)]
pub struct AvatarStack {
    id: SharedString,
    initial: Option<Box<dyn ExactSizeIterator<Item = Avatar>>>,
    avatars: Vec<Avatar>,
    max: usize,
    total: Option<usize>,
    overlap: AvatarStackOverlap,
    size: AvatarSize,
    more_variant: AvatarStackMoreVariant,
    more_border_color: Option<Hsla>,
    on_more_click: Option<ClickHandler>,
    render_more: Option<MoreRenderer>,
}

impl AvatarStack {
    /// An empty stack with the default `max` of 3, `s` overlap and `m` avatar size.
    ///
    /// `id` is used for the more button's element id and focus tracking.
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            initial: None,
            avatars: Vec::new(),
            max: AVATAR_STACK_DEFAULT_MAX,
            total: None,
            overlap: AvatarStackOverlap::S,
            size: AvatarSize::M,
            more_variant: AvatarStackMoreVariant::Counter,
            more_border_color: None,
            on_more_click: None,
            render_more: None,
        }
    }

    pub fn from_avatars(
        id: impl Into<SharedString>,
        avatars: impl ExactSizeIterator<Item = Avatar> + 'static,
    ) -> Self {
        Self {
            initial: Some(Box::new(avatars)),
            ..Self::new(id)
        }
    }

    /// Adds one avatar to the end of the stack.
    pub fn avatar(mut self, avatar: Avatar) -> Self {
        self.avatars.push(avatar);
        self
    }

    /// Adds several avatars (Gravity's `children`).
    pub fn avatars(mut self, avatars: impl IntoIterator<Item = Avatar>) -> Self {
        self.avatars.extend(avatars);
        self
    }

    /// The amount of avatars shown before the more badge (default 3, Gravity `max`).
    pub fn max(mut self, max: usize) -> Self {
        self.max = max;
        self
    }

    /// The total amount of avatars, used to compute the hidden count when not all of them are
    /// passed as children (Gravity `total`).
    pub fn total(mut self, total: usize) -> Self {
        self.total = Some(total);
        self
    }

    /// How much each avatar overlaps the next one.
    pub fn overlap_size(mut self, overlap: AvatarStackOverlap) -> Self {
        self.overlap = overlap;
        self
    }

    /// The size of the more badge (Gravity `size`); it does not resize the avatars themselves,
    /// exactly like the web component.
    pub fn size(mut self, size: AvatarSize) -> Self {
        self.size = size;
        self
    }

    /// Counter (`+N`, default) or dots (ellipsis icon).
    pub fn more_variant(mut self, variant: AvatarStackMoreVariant) -> Self {
        self.more_variant = variant;
        self
    }

    /// The 1px border colour of the more badge.
    pub fn more_border_color(mut self, color: impl Into<Hsla>) -> Self {
        self.more_border_color = Some(color.into());
        self
    }

    /// Replaces the default more badge with a custom element that supplies its own size.
    pub fn render_more<E: IntoElement>(
        mut self,
        render: impl FnOnce(usize) -> E + 'static,
    ) -> Self {
        self.render_more = Some(Box::new(move |count| render(count).into_any_element()));
        self
    }

    /// Makes the more badge a button (Gravity's `AvatarStack.MoreButton` + `onClick`).
    pub fn on_more_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_more_click = Some(Rc::new(handler));
        self
    }
}

/// The number of avatars to show and the number of hidden avatars, following the
/// normalisation rules of `AvatarStack.tsx`.
fn split(children: usize, max: usize, total: Option<usize>) -> (usize, usize) {
    let normalized_total = match total.filter(|total| *total > 0) {
        Some(total) => total.max(max),
        None => children,
    };
    let max = max.max(1);
    // “Skip rendering badge with +1, just show avatar instead.”
    let normalized_max = if normalized_total.saturating_sub(max) > 1 {
        max
    } else {
        normalized_total
    };
    let more = normalized_total.saturating_sub(normalized_max);
    (children.min(normalized_max), more)
}

impl fmt::Debug for AvatarStack {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AvatarStack")
            .field("id", &self.id)
            .field(
                "initial_count",
                &self.initial.as_ref().map(|items| items.len()),
            )
            .field("avatars", &self.avatars)
            .field("max", &self.max)
            .field("total", &self.total)
            .field("overlap", &self.overlap)
            .field("size", &self.size)
            .field("more_variant", &self.more_variant)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for AvatarStack {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = direction(cx).is_rtl();
        let Self {
            id,
            initial,
            avatars,
            max,
            total,
            overlap,
            size,
            more_variant,
            more_border_color,
            on_more_click,
            render_more,
        } = self;
        let overlap = overlap.overlap();

        let children = initial
            .as_ref()
            .map_or(0, |items| items.len())
            .saturating_add(avatars.len());
        let (visible, more) = split(children, max, total);
        let avatars = initial.into_iter().flatten().chain(avatars).take(visible);

        // The web component lays the items out in DOM order and paints the first avatar above
        // the rest via `z-index`. GPUI has no `z-index`, and reverse flex containers do not
        // report an intrinsic width, so the stack is positioned explicitly: every item is an
        // absolutely positioned child at the running x offset and is mounted in reverse order,
        // which makes the first avatar the last painted one (on top), like the web component.
        let mut items: Vec<(AnyElement, Size<Pixels>)> = avatars
            .map(|avatar| {
                let side = avatar.avatar_size().size();
                (
                    avatar.into_any_element(),
                    Size {
                        width: side,
                        height: side,
                    },
                )
            })
            .collect();
        let passive_badge = more > 0 && render_more.is_none() && on_more_click.is_none();
        if more > 0 {
            let is_custom = render_more.is_some();
            let mut badge = match (render_more, on_more_click) {
                (Some(render_more), _) => div().flex().child(render_more(more)).into_any_element(),
                (None, Some(handler)) => {
                    let mut button = AvatarStackMoreButton::new(format!("{id}-more"), more)
                        .size(size)
                        .variant(more_variant)
                        .on_click(move |event, window, cx| handler(event, window, cx));
                    if let Some(color) = more_border_color {
                        button = button.border_color(color);
                    }
                    button.into_any_element()
                }
                (None, None) => {
                    let mut badge = AvatarStackMore::new(more).size(size).variant(more_variant);
                    if let Some(color) = more_border_color {
                        badge = badge.border_color(color);
                    }
                    badge.into_any_element()
                }
            };
            let measured_size = is_custom.then(|| {
                window.with_element_namespace(ElementId::Name(id.clone()), |window| {
                    window.with_element_namespace(
                        ElementId::NamedInteger(id.clone(), items.len() as u64),
                        |window| {
                            badge.layout_as_root(
                                gpui::size(AvailableSpace::MaxContent, AvailableSpace::MaxContent),
                                window,
                                cx,
                            )
                        },
                    )
                })
            });
            let side = size.size();
            let badge_size = measured_size.unwrap_or_else(|| gpui::size(side, side));
            let overlap = if items
                .last()
                .is_some_and(|(_, preceding)| preceding.height >= badge_size.height)
            {
                overlap
            } else {
                px(0.0)
            };
            items.push((
                OverflowBadge {
                    badge,
                    measured_size,
                    overlap,
                    rtl,
                }
                .into_any_element(),
                badge_size,
            ));
        }
        if items.is_empty() {
            return div()
                .flex_shrink_0()
                .id(ElementId::Name(id))
                .role(gpui::Role::List);
        }

        // Running x offsets: every item but the first is pulled under the previous one by
        // `overlap` (`&__item:not(:last-child) { margin-inline-end: -$overlap }`).
        let mut positions: Vec<Pixels> = Vec::with_capacity(items.len());
        let mut x = px(0.0);
        let mut height = px(0.0);
        for (index, (_, size)) in items.iter().enumerate() {
            if index > 0 {
                x -= overlap;
            }
            positions.push(x);
            x += size.width;
            height = height.max(size.height);
        }

        let count = items.len();
        let mut stack = div()
            .id(ElementId::Name(id.clone()))
            .role(gpui::Role::List)
            .a11y_synthetic_children(|tree| {
                // Restore reading order after back-to-front painting.
                let parent = tree.parent_node();
                let children: Vec<_> = parent.children().iter().rev().copied().collect();
                parent.set_children(children);
            })
            .flex_shrink_0()
            .relative()
            .w(x)
            .h(height);
        for (index, (element, _)) in items.into_iter().enumerate().rev() {
            stack = stack.child(
                div()
                    .id(ElementId::NamedInteger(id.clone(), index as u64))
                    .role(gpui::Role::ListItem)
                    .aria_position_in_set(index + 1)
                    .aria_size_of_set(count)
                    .when(passive_badge && index + 1 == count, |item| {
                        item.aria_label(format!("and {more} more"))
                    })
                    .absolute()
                    .when(rtl, |item| item.right(positions[index]))
                    .when(!rtl, |item| item.left(positions[index]))
                    .top_0()
                    .flex()
                    .child(element),
            );
        }
        stack
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn stack_exposes_visible_people_and_badges(cx: &mut gpui::TestAppContext) {
        struct Page(bool);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                div()
                    .child(
                        AvatarStack::new("users")
                            .total(12)
                            .avatars(
                                ["Alice", "Bob", "Charlie", "Hidden"]
                                    .map(|name| Avatar::text(name).accessible_image(name, name)),
                            )
                            .more_variant(AvatarStackMoreVariant::Dots),
                    )
                    .child(
                        AvatarStack::new("actions")
                            .total(7)
                            .avatar(Avatar::text("A"))
                            .on_more_click(cx.listener(|page, _, _, _| page.0 = true)),
                    )
            }
        }
        cx.update(crate::init);
        let (page, cx) = cx.add_window_view(|_, _| Page(false));
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        let tree = cx
            .update(|window, _| window.debug_a11y_tree_json())
            .unwrap();
        assert_eq!(tree.matches(r#""role": "ListItem""#).count(), 6, "{tree}");
        assert!(
            tree.contains("and 9 more") && tree.contains("and 4 more"),
            "{tree}"
        );
        assert!(!tree.contains("Hidden"));
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        cx.simulate_keystrokes("enter");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("enter").unwrap(),
        });
        cx.run_until_parked();
        cx.update(|_, cx| assert!(page.read(cx).0));
    }

    #[test]
    fn overlap_sizes_follow_the_spacing_scale() {
        assert_eq!(AvatarStackOverlap::S.overlap(), spacing::X1);
        assert_eq!(AvatarStackOverlap::M.overlap(), spacing::X2);
        assert_eq!(AvatarStackOverlap::L.overlap(), spacing::X3);
        assert_eq!(AvatarStackOverlap::S.name(), "s");
    }

    #[gpui::test]
    fn lazy_stack_only_builds_visible_avatars(cx: &mut gpui::TestAppContext) {
        struct Page(usize, usize, Rc<std::cell::Cell<usize>>);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let calls = self.2.clone();
                calls.set(0);
                AvatarStack::from_avatars(
                    "users",
                    (0..self.0).map(move |index| {
                        calls.set(calls.get() + 1);
                        Avatar::text(format!("User {index}"))
                    }),
                )
                .max(self.1)
            }
        }
        cx.update(crate::init);
        for (count, max, expected) in [(100_000, 3, 3), (4, 3, 4), (50, 0, 1), (0, 3, 0)] {
            let calls = Rc::new(std::cell::Cell::new(0));
            let (_, cx) = cx.add_window_view(|_, _| Page(count, max, calls.clone()));
            cx.run_until_parked();
            assert_eq!(calls.get(), expected);
        }
    }

    #[gpui::test]
    #[ignore]
    fn benchmark_avatar_stack(cx: &mut gpui::TestAppContext) {
        struct Page(bool);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                let people = (0..10_000usize).map(|index| Avatar::text(format!("User {index}")));
                if self.0 {
                    AvatarStack::from_avatars("users", people)
                } else {
                    AvatarStack::new("users").avatars(people)
                }
            }
        }
        cx.update(crate::init);
        for lazy in [false, true] {
            let (_, cx) = cx.add_window_view(|_, _| Page(lazy));
            cx.run_until_parked();
            let mut times = Vec::new();
            for _ in 0..15 {
                let now = std::time::Instant::now();
                cx.update(|window, _| window.refresh());
                cx.run_until_parked();
                times.push(now.elapsed());
            }
            times.sort();
            eprintln!("10000 avatars lazy={lazy} median {:?}", times[7]);
        }
    }

    #[test]
    fn split_follows_the_more_button_rules() {
        // 6 avatars, max 3 => 3 visible + 3 hidden.
        let (visible, more) = split(6, 3, None);
        assert_eq!(visible, 3);
        assert_eq!(more, 3);

        // Only one avatar would be hidden: show it instead of the +1 badge.
        let (visible, more) = split(4, 3, None);
        assert_eq!(visible, 4);
        assert_eq!(more, 0);

        // A single avatar always stays.
        let (visible, more) = split(1, 3, None);
        assert_eq!(visible, 1);
        assert_eq!(more, 0);

        // `total` counts avatars that were not passed as children.
        let (visible, more) = split(6, 3, Some(12));
        assert_eq!(visible, 3);
        assert_eq!(more, 9);
        assert_eq!(split(6, 3, Some(0)).1, 3);
    }
}
