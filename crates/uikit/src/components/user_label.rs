//! Gravity [`UserLabel`] — a compact, optionally clickable/closable user chip for lists.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/UserLabel/`: `UserLabel.tsx`,
//! `UserLabel.scss` (CSS block `.g-user-label`) and `constants.ts`. Covered: the `person`,
//! `email` and `empty` types, the `outlined`/`clear` views, sizes `3xs`–`xl`, the 25px pill
//! radius, per-size paddings/gaps/typography, the description that only appears for `l`/`xl`,
//! the 1px outlined border, clickable hover/focus and the closable “x” button.
//!
//! Deviations from the web component:
//!
//! * `avatar` takes an [`Avatar`] (or an image URL through [`UserLabel::avatar_url`]) instead of
//!   `AvatarProps | string | ReactElement`. A custom avatar is not overridden by the `email`
//!   type, unlike the web component where spreading `AvatarProps` after `icon={Envelope}` keeps
//!   the envelope unless the custom avatar supplies an `imgUrl`/`icon`/`text`.
//! * Image URLs use [`Avatar::img_url`]. Text slots accept plain text.

use std::fmt;
use std::rc::Rc;
use std::time::Duration;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, TextAlign, Window, div, prelude::*, px,
};

use crate::components::avatar::{Avatar, AvatarSize};
use crate::components::overlay::{OverlayEasing, prefers_reduced_motion};
use crate::icons::{Icon, IconName};
use crate::styling::{
    ColorMotion, keyboard_focus_ring, keyed_focus_handle, pointer_focus, transparent,
};
use crate::theme::{ActiveTheme, direction, spacing};
use crate::typography::{Text, TextColor, TextVariant};

/// The size of a [`UserLabel`], mirroring Gravity's `UserLabelSize` (the [`AvatarSize`] scale).
pub type UserLabelSize = AvatarSize;

/// The default user-label size (`DEFAULT_USER_LABEL_SIZE`).
pub const DEFAULT_USER_LABEL_SIZE: UserLabelSize = UserLabelSize::S;

/// Sizes that hide the description (`COMPACT_SIZES` of `UserLabel/constants.ts`).
pub const USER_LABEL_COMPACT_SIZES: [UserLabelSize; 5] = [
    UserLabelSize::X3s,
    UserLabelSize::X2s,
    UserLabelSize::Xs,
    UserLabelSize::S,
    UserLabelSize::M,
];

/// The semantic type of a user label, mirroring Gravity's `type` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum UserLabelType {
    /// A person: initials avatar derived from the text. The default.
    #[default]
    Person,
    /// An email address: envelope-icon avatar.
    Email,
    /// No avatar at all.
    Empty,
}

impl UserLabelType {
    /// The Gravity CSS name, e.g. `"empty"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Person => "person",
            Self::Email => "email",
            Self::Empty => "empty",
        }
    }
}

/// The border treatment of a user label, mirroring Gravity's `view` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum UserLabelView {
    /// A 1px `--g-color-line-generic-solid` outline. The default.
    #[default]
    Outlined,
    /// No outline.
    Clear,
}

impl UserLabelView {
    /// The Gravity CSS name, `"outlined"` or `"clear"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Outlined => "outlined",
            Self::Clear => "clear",
        }
    }
}

/// The pill radius shared by the whole label (`--_--border-radius: 25px`).
const PILL_RADIUS: Pixels = px(25.0);

/// Horizontal padding of the label (`--_--padding`).
fn padding(size: UserLabelSize) -> Pixels {
    match size {
        UserLabelSize::X3s | UserLabelSize::X2s => px(6.0),
        UserLabelSize::Xs => px(10.0),
        UserLabelSize::S | UserLabelSize::M => spacing::X3,
        UserLabelSize::L => spacing::X4,
        UserLabelSize::Xl => spacing::X5,
    }
}

/// Gap between the avatar/text and next to the close button (`--_--gap`).
fn gap(size: UserLabelSize) -> Pixels {
    match size {
        UserLabelSize::X3s | UserLabelSize::X2s => spacing::X1,
        UserLabelSize::Xs | UserLabelSize::S => px(6.0),
        UserLabelSize::M => spacing::X2,
        UserLabelSize::L => spacing::X3,
        UserLabelSize::Xl => spacing::X4,
    }
}

/// Typography of the label text (`&_size_*` of `UserLabel.scss`).
fn text_variant(size: UserLabelSize) -> TextVariant {
    match size {
        UserLabelSize::X3s | UserLabelSize::X2s | UserLabelSize::Xs => TextVariant::Caption2,
        UserLabelSize::S | UserLabelSize::M | UserLabelSize::L => TextVariant::BodyShort,
        UserLabelSize::Xl => TextVariant::Body2,
    }
}

/// Icon size of the close button (`ICON_SIZES` of `UserLabel/constants.ts`).
fn close_icon_size(size: UserLabelSize) -> Pixels {
    match size {
        UserLabelSize::X3s | UserLabelSize::X2s | UserLabelSize::Xs => px(12.0),
        UserLabelSize::S | UserLabelSize::M | UserLabelSize::L | UserLabelSize::Xl => px(16.0),
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

#[derive(Default)]
struct LabelMotion {
    hovered: bool,
    close_hovered: bool,
    background: ColorMotion,
    border: ColorMotion,
    close: ColorMotion,
}

/// A compact user chip: avatar + text, optionally with a close button.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::UserLabel;
/// # fn build() -> impl gpui::IntoElement {
/// UserLabel::new("member", "Charles Darwin")
///     .description("charles.darwin@gmail.com")
///     .size(gravity_uikit::AvatarSize::L)
/// # }
/// ```
#[derive(IntoElement)]
pub struct UserLabel {
    id: SharedString,
    label_type: UserLabelType,
    view: UserLabelView,
    size: UserLabelSize,
    avatar: Option<Avatar>,
    text: SharedString,
    description: Option<SharedString>,
    on_click: Option<ClickHandler>,
    on_close_click: Option<ClickHandler>,
}

impl UserLabel {
    /// A user label with an element id and its text.
    ///
    /// The id is used for the element ids and focus handles of the clickable main area and the
    /// close button.
    pub fn new(id: impl Into<SharedString>, text: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label_type: UserLabelType::Person,
            view: UserLabelView::Outlined,
            size: DEFAULT_USER_LABEL_SIZE,
            avatar: None,
            text: text.into(),
            description: None,
            on_click: None,
            on_close_click: None,
        }
    }

    /// The semantic type (`person`, `email`, `empty`).
    pub fn label_type(mut self, label_type: UserLabelType) -> Self {
        self.label_type = label_type;
        self
    }

    /// The border treatment (`outlined` or `clear`).
    pub fn view(mut self, view: UserLabelView) -> Self {
        self.view = view;
        self
    }

    /// The size of the label; it also drives the avatar and the pill height.
    pub fn size(mut self, size: UserLabelSize) -> Self {
        self.size = size;
        self
    }

    /// A custom avatar. Its content colour, background and ring follow the label.
    pub fn avatar(mut self, avatar: Avatar) -> Self {
        self.avatar = Some(avatar);
        self
    }

    /// A custom avatar built from an image URL (renders the neutral picture placeholder).
    pub fn avatar_url(self, url: impl Into<SharedString>) -> Self {
        self.avatar(Avatar::img_url(url))
    }

    /// The secondary line; hidden for compact sizes (`3xs`, `2xs`, `xs`, `s`, `m`), exactly like
    /// Gravity.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Makes the main area clickable (Gravity's `onClick`) and focusable.
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Adds the close button (Gravity's `onCloseClick`).
    pub fn on_close_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_close_click = Some(Rc::new(handler));
        self
    }
}

impl fmt::Debug for UserLabel {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("UserLabel")
            .field("id", &self.id)
            .field("label_type", &self.label_type)
            .field("view", &self.view)
            .field("size", &self.size)
            .field("avatar", &self.avatar)
            .field("text", &self.text)
            .field("description", &self.description)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for UserLabel {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let Self {
            id,
            label_type,
            view,
            size,
            avatar,
            text,
            description,
            on_click,
            on_close_click,
        } = self;

        let clickable = on_click.is_some();
        let closeable = on_close_click.is_some();
        let rtl = direction(cx).is_rtl();
        let main_id = ElementId::Name(format!("{id}-main").into());
        let close_id = ElementId::Name(format!("{id}-close").into());
        let theme = cx.theme().clone();
        let height = size.size();
        let padding = padding(size);
        let gap = gap(size);
        let description = description
            .filter(|text| !text.is_empty() && !USER_LABEL_COMPACT_SIZES.contains(&size));
        let motion = window.use_keyed_state(
            ElementId::Name(format!("{id}-motion").into()),
            cx,
            |_, _| LabelMotion::default(),
        );
        let animate = !cx.reduce_motion() && !prefers_reduced_motion(cx);
        let (background, border, close_color, moving) = motion.update(cx, |motion, cx| {
            let now = cx.background_executor().now();
            let duration = Duration::from_millis(100);
            let ease = |progress| OverlayEasing::EaseInOut.at(progress);
            let hovered = clickable && motion.hovered;
            let background = if hovered {
                theme.color.base_simple_hover.into()
            } else {
                transparent()
            };
            let border = if hovered {
                transparent()
            } else {
                theme.color.line_generic_solid.into()
            };
            let close = if motion.close_hovered {
                theme.color.text_primary
            } else {
                theme.color.text_secondary
            };
            let (background, background_moving) = motion
                .background
                .color_eased(background, now, duration, animate, ease);
            let (border, border_moving) = motion
                .border
                .color_eased(border, now, duration, animate, ease);
            let (close, close_moving) =
                motion
                    .close
                    .color_eased(close.into(), now, duration, animate, ease);
            (
                background,
                border,
                close,
                background_moving || border_moving || close_moving,
            )
        });

        // The avatar: the custom one, the envelope for `email`, initials derived from the text
        // for `person`, nothing for `empty`. The label overrides the avatar's size and colours
        // (`&__avatar` in `UserLabel.scss`).
        let avatar = match label_type {
            UserLabelType::Empty => None,
            UserLabelType::Email => Some(avatar.unwrap_or_else(|| {
                Avatar::icon(IconName::Envelope).border_color(theme.color.line_generic_solid)
            })),
            UserLabelType::Person => Some(avatar.unwrap_or_else(|| {
                Avatar::text(text.clone()).border_color(theme.color.line_generic_solid)
            })),
        }
        .map(|avatar| {
            avatar
                .with_size(size)
                .background_color(theme.color.base_neutral_light)
                .text_color(theme.color.text_primary)
                .border_width(px(1.0))
                .inner_border_width(px(0.0))
        });
        let has_avatar = avatar.is_some();

        let mut root = div()
            .id(ElementId::Name(id))
            .when(moving, crate::styling::animate_visible)
            .relative()
            .flex()
            .when(rtl, |root| root.flex_row_reverse())
            .items_center()
            .min_w_0()
            .max_w_full()
            .h(height)
            .rounded(PILL_RADIUS)
            .bg(background);
        if clickable {
            let hovered = motion.clone();
            root = root.on_hover(move |value, window, cx| {
                hovered.update(cx, |state, _| state.hovered = *value);
                window.refresh();
            });
        }
        if view == UserLabelView::Outlined {
            root = root.child(
                div()
                    .absolute()
                    .inset_0()
                    .rounded(PILL_RADIUS)
                    .border_1()
                    .border_color(border),
            );
        }

        // `&__main` — the clickable content area.
        let start_padding = if has_avatar { px(0.0) } else { padding };
        let end_padding = if closeable { gap } else { padding };
        let (left, right) = if rtl {
            (end_padding, start_padding)
        } else {
            (start_padding, end_padding)
        };
        let mut main = div()
            .id(main_id.clone())
            .flex()
            .when(rtl, |main| main.flex_row_reverse())
            .h_full()
            .items_center()
            .min_w_0()
            .rounded(PILL_RADIUS)
            .pl(left)
            .pr(right);
        if let Some(handler) = on_click {
            let focus = keyed_focus_handle(main_id, window, cx).0.tab_stop(true);
            main = keyboard_focus_ring(
                main.relative()
                    .role(gpui::Role::Button)
                    .aria_label(match &description {
                        Some(description) => SharedString::from(format!("{text}, {description}")),
                        None => text.clone(),
                    })
                    .track_focus(&focus)
                    .cursor_pointer(),
                &focus,
                theme.color.line_focus,
                -px(1.0),
                window,
                cx,
            )
            .on_click(move |event, window, cx| handler(event, window, cx));
        }
        if let Some(avatar) = avatar {
            let avatar_wrapper = div().flex().flex_shrink_0().child(avatar);
            main = main.child(if rtl {
                avatar_wrapper.ml(gap)
            } else {
                avatar_wrapper.mr(gap)
            });
        }
        let mut info = div().flex().flex_col().min_w_0().when(rtl, |info| {
            info.text_align(if clickable {
                TextAlign::Center
            } else {
                TextAlign::Right
            })
        });
        info = info.child(
            Text::new(text)
                .variant(text_variant(size))
                .color(TextColor::Primary)
                .selectable(!clickable)
                .ellipsis(),
        );
        if let Some(description) = description {
            info = info.child(
                Text::new(description)
                    .variant(TextVariant::BodyShort)
                    .color(TextColor::Secondary)
                    .selectable(!clickable)
                    .ellipsis(),
            );
        }
        main = main.child(info);
        root = root.child(main);

        // `&__close` — the optional “x” button.
        if let Some(handler) = on_close_click {
            let focus = keyed_focus_handle(close_id.clone(), window, cx)
                .0
                .tab_stop(true);
            let icon_size = close_icon_size(size);
            let icon = keyboard_focus_ring(
                div()
                    .relative()
                    .size(icon_size)
                    .rounded(px(2.0))
                    .child(Icon::new(IconName::Xmark).size(icon_size)),
                &focus,
                theme.color.line_focus,
                px(0.0),
                window,
                cx,
            );
            let close = div()
                .id(close_id)
                .role(gpui::Role::Button)
                .aria_label("Remove")
                .flex()
                .h_full()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .rounded(PILL_RADIUS)
                .when_else(rtl, |close| close.pl(padding), |close| close.pr(padding))
                .cursor_pointer()
                .text_color(close_color)
                .track_focus(&focus)
                .capture_any_mouse_down(|_, window, cx| pointer_focus(window, cx))
                .on_hover(move |value, window, cx| {
                    motion.update(cx, |state, _| state.close_hovered = *value);
                    window.refresh();
                })
                .on_click(move |event, window, cx| handler(event, window, cx))
                .child(icon);
            root = root.child(close);
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn label_paddings_follow_the_scss() {
        assert_eq!(padding(UserLabelSize::X3s), px(6.0));
        assert_eq!(padding(UserLabelSize::X2s), px(6.0));
        assert_eq!(padding(UserLabelSize::Xs), px(10.0));
        assert_eq!(padding(UserLabelSize::S), px(12.0));
        assert_eq!(padding(UserLabelSize::M), px(12.0));
        assert_eq!(padding(UserLabelSize::L), px(16.0));
        assert_eq!(padding(UserLabelSize::Xl), px(20.0));
    }

    #[test]
    fn label_gaps_follow_the_scss() {
        assert_eq!(gap(UserLabelSize::X3s), px(4.0));
        assert_eq!(gap(UserLabelSize::X2s), px(4.0));
        assert_eq!(gap(UserLabelSize::Xs), px(6.0));
        assert_eq!(gap(UserLabelSize::S), px(6.0));
        assert_eq!(gap(UserLabelSize::M), px(8.0));
        assert_eq!(gap(UserLabelSize::L), px(12.0));
        assert_eq!(gap(UserLabelSize::Xl), px(16.0));
    }

    #[test]
    fn descriptions_are_hidden_for_compact_sizes() {
        for size in [
            UserLabelSize::X3s,
            UserLabelSize::X2s,
            UserLabelSize::Xs,
            UserLabelSize::S,
            UserLabelSize::M,
        ] {
            assert!(USER_LABEL_COMPACT_SIZES.contains(&size));
        }
        assert!(!USER_LABEL_COMPACT_SIZES.contains(&UserLabelSize::L));
        assert!(!USER_LABEL_COMPACT_SIZES.contains(&UserLabelSize::Xl));
        assert_eq!(DEFAULT_USER_LABEL_SIZE, UserLabelSize::S);
    }

    #[test]
    fn close_icon_sizes_follow_the_constants() {
        assert_eq!(close_icon_size(UserLabelSize::X3s), px(12.0));
        assert_eq!(close_icon_size(UserLabelSize::Xs), px(12.0));
        assert_eq!(close_icon_size(UserLabelSize::S), px(16.0));
        assert_eq!(close_icon_size(UserLabelSize::Xl), px(16.0));
    }

    #[test]
    fn default_view_is_outlined() {
        assert_eq!(UserLabelView::default(), UserLabelView::Outlined);
        assert_eq!(UserLabelType::default(), UserLabelType::Person);
        assert_eq!(UserLabelView::Clear.name(), "clear");
    }
}
