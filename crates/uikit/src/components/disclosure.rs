//! Gravity [`Disclosure`] — a summary that expands to reveal details.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 (`Disclosure/Disclosure.tsx`,
//! `Disclosure/DisclosureSummary/DisclosureSummary.tsx`,
//! `Disclosure/DisclosureDetails/DisclosureDetails.tsx` and `Disclosure/Disclosure.scss`).
//! The trigger is the same `button-reset` row with a [`crate::ArrowToggle`] (a chevron rotated to point
//! up when expanded) and an 8px gap; sizes `m`/`l`/`xl` map to `body-1`, `body-2` and
//! `subheader-3` typography exactly like the SCSS.
//!
//! # Deviations from the web component
//!
//! * Use [`Disclosure::summary_element`] for custom content inside the default trigger, or
//!   [`Disclosure::summary_button`] for the custom Button trigger in the Gravity gallery.
//! * [`Disclosure::keep_mounted`] enables Gravity's mounted details behavior. The native default
//!   continues to unmount fully collapsed details.
//! * Use [`Disclosure::disable_transition`] to opt out of the content fade.

use std::{
    cell::Cell,
    rc::Rc,
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, App, ClickEvent, ElementId, IntoElement, KeyDownEvent, KeyboardButton,
    ParentElement, Pixels, RenderOnce, SharedString, Styled, TextAlign, Window, div, prelude::*,
    px,
};

use crate::components::{ArrowToggle, ArrowToggleDirection, Button, overlay::OverlayEasing};
use crate::styling::{FocusReveal, h_flex, keyboard_focus_ring, keyed_focus_handle, v_flex};
use crate::theme::{ActiveTheme, TextMetrics, Theme, direction, spacing};
use crate::typography::TextStyled as _;

/// Size of a [`Disclosure`], mirroring Gravity's `size` prop.
///
/// `m` uses `body-1`, `l` uses `body-2` and `xl` uses `subheader-3` typography; the arrow is
/// 14px, 16px and 20px respectively (`ComponentSizeToIconSizeMap` in `DisclosureSummary.tsx`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DisclosureSize {
    /// `g-disclosure_size_m` — 13px/18px text, 14px arrow. The default.
    #[default]
    M,
    /// `g-disclosure_size_l` — 15px/20px text, 16px arrow.
    L,
    /// `g-disclosure_size_xl` — 17px/24px semibold text, 20px arrow.
    Xl,
}

impl DisclosureSize {
    /// All sizes, in Gravity's order.
    pub const ALL: [DisclosureSize; 3] = [Self::M, Self::L, Self::Xl];

    /// The Gravity CSS name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// The text metrics of the summary (`text-body-1`, `text-body-2`, `text-subheader-3`).
    pub fn metrics(self, theme: &Theme) -> TextMetrics {
        match self {
            Self::M => theme.typography.body_1,
            Self::L => theme.typography.body_2,
            Self::Xl => theme.typography.subheader_3,
        }
    }

    /// Size of the [`crate::ArrowToggle`] glyph inside the trigger (14/16/20px).
    pub fn arrow_size(self) -> Pixels {
        match self {
            Self::M => px(14.0),
            Self::L => px(16.0),
            Self::Xl => px(20.0),
        }
    }
}

/// Position of the arrow toggle, mirroring Gravity's `arrowPosition` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum DisclosureArrowPosition {
    /// Arrow before the summary (`g-disclosure__trigger_arrow_start`). The default.
    #[default]
    Start,
    /// Arrow after the summary (`g-disclosure__trigger_arrow_end`).
    End,
}

impl DisclosureArrowPosition {
    /// The Gravity CSS suffix, e.g. `"start"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Start => "start",
            Self::End => "end",
        }
    }
}

type UpdateHandler = Rc<dyn Fn(&bool, &mut Window, &mut App) + 'static>;
type SummaryKeyHandler = Rc<dyn Fn(&KeyDownEvent, &mut Window, &mut App) + 'static>;

/// A Gravity disclosure: a focusable summary row with an arrow toggle that reveals its details.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::prelude::*;
/// # use gravity_uikit::{Disclosure, DisclosureSize};
/// # fn build(expanded: bool) -> impl gpui::IntoElement {
/// Disclosure::new("advanced")
///     .summary("Advanced settings")
///     .size(DisclosureSize::L)
///     .expanded(expanded)
///     .child("Hidden details")
/// # }
/// ```
#[derive(IntoElement)]
pub struct Disclosure {
    id: SharedString,
    size: DisclosureSize,
    disabled: bool,
    expanded: Option<bool>,
    default_expanded: bool,
    keep_mounted: bool,
    disable_transition: bool,
    arrow_position: DisclosureArrowPosition,
    summary: Option<SharedString>,
    summary_element: Option<AnyElement>,
    summary_button: Option<Button>,
    summary_accessory: Option<AnyElement>,
    details: Vec<AnyElement>,
    on_update: Option<UpdateHandler>,
    on_summary_key_down: Option<SummaryKeyHandler>,
}

impl Disclosure {
    /// A collapsed disclosure with `id` (used for the focus handle and element ids).
    pub fn new(id: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            size: DisclosureSize::M,
            disabled: false,
            expanded: None,
            default_expanded: false,
            keep_mounted: false,
            disable_transition: false,
            arrow_position: DisclosureArrowPosition::Start,
            summary: None,
            summary_element: None,
            summary_button: None,
            summary_accessory: None,
            details: Vec::new(),
            on_update: None,
            on_summary_key_down: None,
        }
    }

    /// The summary text shown next to the arrow toggle (Gravity's `summary` prop).
    pub fn summary(mut self, summary: impl Into<SharedString>) -> Self {
        self.summary = Some(summary.into());
        self
    }

    /// A custom summary element rendered inside the trigger instead of the plain text summary.
    ///
    /// The element is not focusable on its own — the disclosure trigger owns the focus handle and
    /// the click handler; build it out of presentational elements (text, icons, labels).
    pub fn summary_element(mut self, element: impl IntoElement) -> Self {
        self.summary_element = Some(element.into_any_element());
        self
    }

    /// Use a styled button in place of the default summary and chevron.
    /// Disclosure supplies its own click handler, disabled state, and keyboard focus.
    pub fn summary_button(mut self, button: Button) -> Self {
        self.summary_button = Some(button);
        self
    }

    /// Content beside the summary trigger, outside its click target.
    pub fn summary_accessory(mut self, element: impl IntoElement) -> Self {
        self.summary_accessory = Some(element.into_any_element());
        self
    }

    /// One details child, rendered below the trigger while expanded.
    pub fn child(mut self, child: impl IntoElement) -> Self {
        self.details.push(child.into_any_element());
        self
    }

    /// Several details children, rendered below the trigger while expanded.
    pub fn children(mut self, children: impl IntoIterator<Item = impl IntoElement>) -> Self {
        self.details
            .extend(children.into_iter().map(IntoElement::into_any_element));
        self
    }

    /// The size of the summary typography and the arrow (default [`DisclosureSize::M`]).
    pub fn size(mut self, size: DisclosureSize) -> Self {
        self.size = size;
        self
    }

    /// Whether the disclosure is expanded (controlled; Gravity's `expanded` prop).
    pub fn expanded(mut self, expanded: bool) -> Self {
        self.expanded = Some(expanded);
        self
    }

    /// Set the initial uncontrolled value (Gravity's `defaultExpanded`).
    pub fn default_expanded(mut self, expanded: bool) -> Self {
        self.default_expanded = expanded;
        self
    }

    /// Keep details mounted while hidden (Gravity's `keepMounted`).
    pub fn keep_mounted(mut self, keep_mounted: bool) -> Self {
        self.keep_mounted = keep_mounted;
        self
    }

    /// Skip the content fade when showing or hiding the details.
    pub fn disable_transition(mut self, disabled: bool) -> Self {
        self.disable_transition = disabled;
        self
    }

    /// Disabled state: the trigger is not focusable/clickable and is painted with secondary text
    /// (`g-disclosure__trigger_disabled`).
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Where the arrow toggle sits relative to the summary (default
    /// [`DisclosureArrowPosition::Start`]).
    pub fn arrow_position(mut self, arrow_position: DisclosureArrowPosition) -> Self {
        self.arrow_position = arrow_position;
        self
    }

    /// Called with the next expanded state when the trigger is activated (mouse or Enter/Space).
    pub fn on_update(mut self, handler: impl Fn(&bool, &mut Window, &mut App) + 'static) -> Self {
        self.on_update = Some(Rc::new(handler));
        self
    }

    /// Observe key presses while the trigger is focused (Gravity's `onSummaryKeyDown`).
    pub fn on_summary_key_down(
        mut self,
        handler: impl Fn(&KeyDownEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_summary_key_down = Some(Rc::new(handler));
        self
    }
}

impl std::fmt::Debug for Disclosure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Disclosure")
            .field("id", &self.id)
            .field("size", &self.size)
            .field("disabled", &self.disabled)
            .field("expanded", &self.expanded)
            .field("arrow_position", &self.arrow_position)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for Disclosure {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            size,
            disabled,
            expanded,
            default_expanded,
            keep_mounted,
            disable_transition,
            arrow_position,
            summary,
            summary_element,
            summary_button,
            summary_accessory,
            details,
            on_update,
            on_summary_key_down,
        } = self;

        let rtl = direction(cx).is_rtl();
        let state = expanded.is_none().then(|| {
            window.use_keyed_state(
                ElementId::Name(format!("{id}-expanded").into()),
                cx,
                |_, _| default_expanded,
            )
        });
        let expanded = expanded
            .or_else(|| state.as_ref().map(|state| *state.read(cx)))
            .unwrap_or(false);
        let visibility = window.use_keyed_state(
            ElementId::Name(format!("{id}-visibility").into()),
            cx,
            |_, _| DetailsFade {
                expanded: false,
                started: None,
            },
        );
        let (opacity, fading) = visibility.update(cx, |fade, cx| {
            let animate = !disable_transition
                && (fade.expanded != expanded || fade.started.is_some())
                && !cx.reduce_motion()
                && !crate::prefers_reduced_motion(cx);
            fade.update(expanded, animate, cx.background_executor().now())
        });
        if fading {
            window.request_animation_frame();
        }

        let element_id = ElementId::Name(id.clone());
        let focus_state = window.use_keyed_state(element_id.clone(), cx, |_, cx| {
            (cx.focus_handle(), FocusReveal::default())
        });
        let focus_handle = focus_state.read(cx).0.clone().tab_stop(!disabled);
        let details_id = ElementId::NamedInteger(id.clone(), 1);
        let details_focus = keyed_focus_handle(details_id.clone(), window, cx).0;
        if !expanded && details_focus.contains_focused(window, cx) {
            if disabled {
                window.blur(cx);
            } else {
                focus_handle.focus(window, cx);
            }
        }
        let blocked_space = on_summary_key_down.as_ref().map(|_| {
            window
                .use_keyed_state(ElementId::NamedInteger(id.clone(), 0), cx, |_, _| {
                    Rc::new(Cell::new(false))
                })
                .read(cx)
                .clone()
        });
        let toggle = move |window: &mut Window, cx: &mut App| {
            let next = state.as_ref().map_or(!expanded, |state| {
                let next = state.update(cx, |value, cx| {
                    *value = !*value;
                    cx.notify();
                    *value
                });
                window.refresh();
                next
            });
            if let Some(handler) = on_update.as_ref() {
                handler(&next, window, cx);
            }
        };
        let mouse_toggle = toggle.clone();
        let click_blocked_space = blocked_space.clone();
        let click = move |event: &ClickEvent, window: &mut Window, cx: &mut App| {
            if let ClickEvent::Keyboard(event) = event {
                match event.button {
                    KeyboardButton::Enter => return,
                    KeyboardButton::Space
                        if click_blocked_space
                            .as_ref()
                            .is_some_and(|blocked| blocked.replace(false)) =>
                    {
                        return;
                    }
                    _ => {}
                }
            }
            mouse_toggle(window, cx);
        };

        let accessible_name = summary.clone();
        let trigger = if let Some(button) = summary_button {
            button
                .expanded(expanded)
                .disabled(disabled)
                .focusable(!disabled)
                .with_focus_handle(focus_handle.clone())
                .on_click(click)
                .into_any_element()
        } else {
            let theme = cx.theme();
            let arrow = div().flex_shrink_0().child(
                ArrowToggle::new()
                    .id(format!("{id}-arrow"))
                    .direction(if expanded {
                        ArrowToggleDirection::Top
                    } else {
                        ArrowToggleDirection::Bottom
                    })
                    .size(size.arrow_size()),
            );
            let content = div().min_w_0().child(
                summary_element.unwrap_or_else(|| summary.unwrap_or_default().into_any_element()),
            );
            let trigger = gpui_base::AccordionTrigger::new(element_id)
                .open(expanded)
                .disabled(disabled)
                .when_some(accessible_name.clone(), |trigger, name| {
                    trigger.aria_label(name)
                })
                .flex()
                .when(rtl, |trigger| {
                    trigger.flex_row_reverse().text_align(TextAlign::Center)
                })
                .min_w_0()
                .max_w_full()
                .items_center()
                .gap(spacing::X2)
                .text_metrics(size.metrics(theme), theme)
                .text_color(if disabled {
                    theme.color.text_secondary
                } else {
                    theme.color.text_primary
                })
                .rounded(px(2.0));
            let trigger = match arrow_position {
                DisclosureArrowPosition::Start => trigger.child(arrow).child(content),
                DisclosureArrowPosition::End => trigger.child(content).child(arrow),
            };
            if disabled {
                trigger.cursor_default().into_any_element()
            } else {
                let trigger =
                    focus_state
                        .read(cx)
                        .1
                        .reveal(trigger, Some(&focus_handle), window, cx);
                keyboard_focus_ring(
                    trigger
                        .cursor_pointer()
                        .track_focus(&focus_handle)
                        .on_change(move |_, event, window, cx| click(event, window, cx)),
                    &focus_handle,
                    theme.color.line_focus,
                    px(0.0),
                    window,
                    cx,
                )
                .into_any_element()
            }
        };

        let summary = h_flex()
            .when(rtl, |summary| summary.flex_row_reverse())
            .child(trigger)
            .when_some(summary_accessory, |summary, accessory| {
                summary.gap(spacing::X4).child(accessory)
            })
            .when(!disabled, |summary| {
                summary.on_key_down(move |event, window, cx| {
                    if !focus_handle.is_focused(window) {
                        return;
                    }
                    if let Some(handler) = on_summary_key_down.as_ref() {
                        handler(event, window, cx);
                    }
                    if event.keystroke.modifiers.modified() {
                        return;
                    }
                    match event.keystroke.key.as_str() {
                        "enter" if !window.default_prevented() => {
                            window.prevent_default();
                            toggle(window, cx);
                        }
                        "space" => {
                            if let Some(blocked) = blocked_space.as_ref() {
                                blocked.set(window.default_prevented());
                            }
                        }
                        _ => {}
                    }
                })
            });

        let mut root = v_flex().child(summary);
        if keep_mounted || opacity.is_some() {
            let details = v_flex()
                .id(details_id)
                .when(expanded, |details| {
                    details
                        .role(gpui::Role::Region)
                        .when_some(accessible_name, |details, name| details.aria_label(name))
                })
                .track_focus(&details_focus)
                .when(rtl, |details| {
                    details.flex_wrap_reverse().text_align(TextAlign::Right)
                })
                .children(details);
            root = root.child(match opacity {
                Some(opacity) => details.opacity(opacity),
                None => details.hidden(),
            });
        }
        root
    }
}

struct DetailsFade {
    expanded: bool,
    started: Option<Instant>,
}

impl DetailsFade {
    fn update(&mut self, expanded: bool, animate: bool, now: Instant) -> (Option<f32>, bool) {
        if !animate {
            self.expanded = expanded;
            self.started = None;
        } else if expanded != self.expanded {
            self.expanded = expanded;
            self.started = Some(now);
        }

        if let Some(started) = self.started {
            let duration = Duration::from_millis(if expanded { 200 } else { 100 });
            let elapsed = now.saturating_duration_since(started);
            if elapsed < duration {
                let progress =
                    OverlayEasing::Ease.at(elapsed.as_secs_f32() / duration.as_secs_f32());
                let opacity = if expanded {
                    0.4 + 0.6 * progress
                } else {
                    1.0 - progress
                };
                return (Some(opacity), true);
            }
            self.started = None;
        }

        (expanded.then_some(1.0), false)
    }
}

/// The Gravity default summary content (text only), exposed for callers that build the summary
/// with [`Disclosure::summary_element`].
///
/// Mirrors the `summary` text node of `DefaultDisclosureSummary`; the arrow toggle is rendered by
/// [`Disclosure`] itself.
#[derive(IntoElement)]
pub struct DisclosureSummary {
    title: SharedString,
    size: DisclosureSize,
}

impl DisclosureSummary {
    /// A summary text at the default (`m`) size.
    pub fn new(title: impl Into<SharedString>) -> Self {
        Self {
            title: title.into(),
            size: DisclosureSize::M,
        }
    }

    /// The summary size (affects typography only).
    pub fn size(mut self, size: DisclosureSize) -> Self {
        self.size = size;
        self
    }
}

impl std::fmt::Debug for DisclosureSummary {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DisclosureSummary")
            .field("title", &self.title)
            .field("size", &self.size)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for DisclosureSummary {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        div()
            .text_metrics(self.size.metrics(&theme), &theme)
            .child(self.title)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn reduced_motion_finishes_a_closing_disclosure(cx: &mut gpui::TestAppContext) {
        struct Page(bool);
        impl gpui::Render for Page {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Disclosure::new("motion")
                    .summary("Details")
                    .expanded(self.0)
                    .child(
                        div()
                            .debug_selector(|| "details-body".into())
                            .child("Content"),
                    )
            }
        }
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Full));
        let (page, cx) = cx.add_window_view(|_, _| Page(true));
        let refresh = |cx: &mut gpui::VisualTestContext, ms| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
            cx.debug_bounds("details-body").is_some()
        };
        assert!(refresh(cx, 200));
        page.update(cx, |page, cx| {
            page.0 = false;
            cx.notify();
        });
        assert!(refresh(cx, 0));
        assert!(refresh(cx, 50));
        cx.update(|_, cx| crate::set_motion_preference(cx, crate::MotionPreference::Reduced));
        assert!(!refresh(cx, 0));
        cx.update(|_, cx| crate::set_motion_preference(cx, crate::MotionPreference::Full));
        assert!(!refresh(cx, 1));
    }

    #[gpui::test]
    fn disclosure_keeps_the_editor_below_its_summary(cx: &mut gpui::TestAppContext) {
        struct Form(gpui::Entity<crate::TextInputState>);
        impl gpui::Render for Form {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(260.)).child(
                    Disclosure::new("textarea-disclosure")
                        .summary("TextArea inside")
                        .disable_transition(true)
                        .child(
                            div()
                                .debug_selector(|| "editor".into())
                                .child(crate::TextArea::new("textarea-inside", self.0.clone())),
                        ),
                )
            }
        }
        cx.update(crate::init);
        let (_, cx) = cx.add_window_view(|_, cx| {
            Form(cx.new(|cx| crate::TextInputState::new(cx, "first line\nsecond line\nthird line")))
        });
        cx.simulate_accessibility_activation();
        cx.update(|window, cx| window.focus_next(cx));
        cx.run_until_parked();
        let tree = |cx: &mut gpui::VisualTestContext| {
            cx.update(|window, _| window.debug_a11y_tree_json())
                .unwrap()
        };
        let closed = tree(cx);
        assert!(closed.contains(r#""expanded": false"#), "{closed}");
        assert!(cx.debug_bounds("editor").is_none());
        cx.simulate_keystrokes("enter");
        cx.run_until_parked();
        let opened = tree(cx);
        for property in [
            r#""expanded": true"#,
            r#""label": "TextArea inside""#,
            r#""role": "Region""#,
        ] {
            assert!(opened.contains(property), "{opened}");
        }
        #[cfg(debug_assertions)]
        {
            let editor = cx.debug_bounds("editor").unwrap();
            assert!(
                editor.origin.y >= px(16.) && editor.origin.y <= px(24.),
                "{editor:?}"
            );
            assert_eq!(editor.size.width, px(260.));
        }
        cx.simulate_keystrokes("space");
        cx.simulate_event(gpui::KeyUpEvent {
            keystroke: gpui::Keystroke::parse("space").unwrap(),
        });
        cx.run_until_parked();
        assert!(cx.debug_bounds("editor").is_none());
    }

    #[test]
    fn details_fade_keeps_closing_content_through_the_exit_duration() {
        let now = Instant::now();
        let mut fade = DetailsFade {
            expanded: false,
            started: None,
        };
        assert_eq!(fade.update(true, true, now), (Some(0.4), true));
        assert_eq!(
            fade.update(true, true, now + Duration::from_millis(200)),
            (Some(1.0), false),
        );

        let closed = now + Duration::from_millis(250);
        assert_eq!(fade.update(false, true, closed), (Some(1.0), true));
        let (opacity, fading) = fade.update(false, true, closed + Duration::from_millis(50));
        assert!(fading && (0.0..1.0).contains(&opacity.unwrap()));
        assert_eq!(
            fade.update(false, true, closed + Duration::from_millis(100)),
            (None, false),
        );
    }

    #[test]
    fn interrupted_fades_restart_from_the_css_keyframes() {
        let start = Instant::now();
        let mut fade = DetailsFade {
            expanded: false,
            started: None,
        };
        assert_eq!(fade.update(true, true, start), (Some(0.4), true));
        assert_eq!(
            fade.update(false, true, start + Duration::from_millis(30)),
            (Some(1.0), true),
        );
        assert_eq!(
            fade.update(true, true, start + Duration::from_millis(65)),
            (Some(0.4), true),
        );
    }

    #[test]
    fn sizes_and_positions_have_css_names() {
        assert_eq!(
            DisclosureSize::ALL.map(DisclosureSize::name),
            ["m", "l", "xl"]
        );
        assert_eq!(DisclosureArrowPosition::Start.name(), "start");
        assert_eq!(DisclosureArrowPosition::End.name(), "end");
        let theme = Theme::light();
        assert_eq!(DisclosureSize::M.arrow_size(), px(14.0));
        assert_eq!(DisclosureSize::Xl.arrow_size(), px(20.0));
        assert_eq!(DisclosureSize::M.metrics(&theme).font_size, px(13.0));
        assert_eq!(DisclosureSize::L.metrics(&theme).font_size, px(15.0));
        assert_eq!(DisclosureSize::Xl.metrics(&theme).font_size, px(17.0));
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn focus_reveals_wrapped_summary_and_keeps_accessory_visible(cx: &mut gpui::TestAppContext) {
        struct Panel(gpui::ScrollHandle);
        impl gpui::Render for Panel {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                div().w(px(170.)).child(
                    crate::ScrollContainer::new("panel")
                        .height(px(120.))
                        .with_scroll_handle(self.0.clone())
                        .child(div().flex_shrink_0().h(px(180.)))
                        .child(
                            div()
                                .flex_shrink_0()
                                .debug_selector(|| "summary-row".into())
                                .child(
                                    Disclosure::new("advanced")
                                        .summary("Advanced configuration options")
                                        .summary_accessory(
                                            div()
                                                .debug_selector(|| "accessory".into())
                                                .size(px(14.))
                                                .flex_shrink_0(),
                                        ),
                                ),
                        ),
                )
            }
        }
        cx.update(crate::init);
        let scroll = gpui::ScrollHandle::new();
        let (_, cx) = cx.add_window_view(|_, _| Panel(scroll.clone()));
        cx.run_until_parked();
        for _ in 0..2 {
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
            if scroll.offset().y < px(0.) {
                break;
            }
        }
        let bounds = cx.debug_bounds("summary-row").unwrap();
        assert!(
            bounds.size.height > px(18.) && bounds.bottom() <= px(120.),
            "{bounds:?}"
        );
        let accessory = cx.debug_bounds("accessory").unwrap();
        assert!(accessory.right() <= px(170.), "{accessory:?}");
    }
}
