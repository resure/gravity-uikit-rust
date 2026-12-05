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
//! * Image URLs are not decoded (the crate has no image-loading dependency); they render the
//!   neutral picture placeholder of [`Avatar::img_url`].
//! * Hover/focus visuals: GPUI has no CSS transitions, so the background/border colour switches
//!   instantly. The web `:focus-visible` outline is drawn with the theme's focus ring shadow.
//! * No `aria-label` on the close button (no DOM); text slots accept plain text only.
//! * Overflowing text is clipped instead of ellipsized. `.g-user-label__text` relies on CSS
//!   `text-overflow: ellipsis` inside a fit-content inline-flex chain; GPUI only draws the “…”
//!   when a definite width reaches the text run, and the fit-content `max-width: 100%` chain of
//!   the pill does not provide one. Put long labels into a container with an explicit width and
//!   clip/truncate the surrounding layout instead.

use std::fmt;
use std::rc::Rc;

use gpui::{
    App, ClickEvent, ElementId, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    StatefulInteractiveElement, Styled, Window, div, prelude::*, px,
};

use crate::components::avatar::{Avatar, AvatarSize};
use crate::icons::{Icon, IconName};
use crate::styling::keyed_focus_handle;
use crate::theme::{ActiveTheme, spacing};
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
        let main_id = ElementId::Name(format!("{id}-main").into());
        let close_id = ElementId::Name(format!("{id}-close").into());
        let main_focus = if clickable {
            Some(keyed_focus_handle(main_id.clone(), window, cx).0)
        } else {
            None
        };
        let close_focus = if closeable {
            Some(keyed_focus_handle(close_id.clone(), window, cx).0)
        } else {
            None
        };

        let theme = cx.theme();
        let height = size.size();
        let padding = padding(size);
        let gap = gap(size);
        let show_description = description.is_some() && !USER_LABEL_COMPACT_SIZES.contains(&size);
        let group: SharedString = format!("user-label-{id}").into();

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
            .relative()
            .flex()
            .items_center()
            .flex_shrink_0()
            .max_w_full()
            .h(height)
            .rounded(PILL_RADIUS)
            .group(group.clone());
        if clickable {
            root = root.hover(|style| style.bg(theme.color.base_simple_hover));
        }
        if view == UserLabelView::Outlined {
            // `::after` of `&_view_outlined` — a 1px outline that does not affect layout.
            let mut outline = div()
                .absolute()
                .inset_0()
                .rounded(PILL_RADIUS)
                .border_1()
                .border_color(theme.color.line_generic_solid);
            if clickable {
                outline = outline.group_hover(group.clone(), |style| {
                    style.border_color(crate::styling::transparent())
                });
            }
            root = root.child(outline);
        }

        // `&__main` — the clickable content area.
        let mut main = div()
            .id(main_id)
            .flex()
            .items_center()
            .min_w_0()
            .rounded(PILL_RADIUS)
            .pr(if closeable { gap } else { padding });
        if !has_avatar {
            main = main.pl(padding);
        }
        if clickable {
            let focus_ring = theme.shadows.focus_ring.clone();
            main = main
                .cursor_pointer()
                .track_focus(
                    main_focus
                        .as_ref()
                        .expect("clickable label has a focus handle"),
                )
                .focus(move |style| style.shadow(focus_ring.clone()));
            if let Some(handler) = on_click {
                main = main.on_click(move |event, window, cx| handler(event, window, cx));
            }
        }
        if let Some(avatar) = avatar {
            main = main.child(div().flex().mr(gap).child(avatar));
        }
        let mut info = div().flex().flex_col().min_w_0();
        info = info.child(
            Text::new(text)
                .variant(text_variant(size))
                .color(TextColor::Primary)
                .ellipsis(),
        );
        if show_description {
            if let Some(description) = description {
                // The description keeps `body-short` at every size (`--_--description-*`).
                info = info.child(
                    Text::new(description)
                        .variant(TextVariant::BodyShort)
                        .color(TextColor::Secondary)
                        .ellipsis(),
                );
            }
        }
        main = main.child(info);
        root = root.child(main);

        // `&__close` — the optional “x” button.
        if let Some(handler) = on_close_click {
            let focus_ring = theme.shadows.focus_ring.clone();
            let close = div()
                .id(close_id)
                .flex()
                .items_center()
                .justify_center()
                .flex_shrink_0()
                .rounded(PILL_RADIUS)
                .pr(padding)
                .cursor_pointer()
                .text_color(theme.color.text_secondary)
                .hover(|style| style.text_color(theme.color.text_primary))
                .track_focus(
                    close_focus
                        .as_ref()
                        .expect("closeable label has a focus handle"),
                )
                .focus(move |style| style.shadow(focus_ring.clone()))
                .on_click(move |event, window, cx| handler(event, window, cx))
                .child(Icon::new(IconName::Xmark).size(close_icon_size(size)));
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
