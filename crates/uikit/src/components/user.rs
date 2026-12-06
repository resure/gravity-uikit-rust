//! Gravity [`User`] — an avatar with a name and an optional description, used in lists and
//! headers.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 `src/components/User/`: `User.tsx`, `User.scss`
//! (CSS block `.g-user`) and `constants.ts`. Covered: the avatar/name/description layout, the
//! `3xs`–`xl` sizes, the per-size avatar offset (6/8/12px) and the rule that the description is
//! hidden for compact sizes (`3xs`, `2xs`, `xs`).
//!
//! Deviations from the web component:
//!
//! * `avatar` takes a [`UserAvatar`], and `avatar_view` accepts a native view at its own size.
//! * Image URL strings use [`Avatar::img_url`]. Local file paths can use [`Avatar::image_path`].

use gpui::{
    AnyView, App, IntoElement, Pixels, RenderOnce, SharedString, Styled, Window, div, prelude::*,
    px,
};

use crate::components::avatar::{Avatar, AvatarSize};
use crate::theme::{ActiveTheme, direction, spacing};
use crate::typography::{Text, TextColor, TextStyled, TextVariant};

/// The size of a [`User`], mirroring Gravity's `UserSize` (the same scale as [`AvatarSize`]).
pub type UserSize = AvatarSize;

/// The default user size (`DEFAULT_USER_SIZE`).
pub const DEFAULT_USER_SIZE: UserSize = UserSize::M;

/// Sizes that hide the description (`COMPACT_SIZES` of `User/constants.ts`).
pub const USER_COMPACT_SIZES: [UserSize; 3] = [UserSize::X3s, UserSize::X2s, UserSize::Xs];

/// The avatar slot of a [`User`].
#[derive(Clone, Debug)]
pub enum UserAvatar {
    /// A fully configured avatar. Its size is driven by the [`User`] (`<Avatar {...avatar}
    /// size={size} />` on the web).
    Avatar(Avatar),
    /// An image URL (Gravity's `avatar: string`), rendered by [`Avatar::img_url`].
    ImgUrl(SharedString),
}

impl From<Avatar> for UserAvatar {
    fn from(avatar: Avatar) -> Self {
        Self::Avatar(avatar)
    }
}

impl From<&str> for UserAvatar {
    fn from(url: &str) -> Self {
        Self::ImgUrl(url.to_string().into())
    }
}

impl From<String> for UserAvatar {
    fn from(url: String) -> Self {
        Self::ImgUrl(url.into())
    }
}

impl From<SharedString> for UserAvatar {
    fn from(url: SharedString) -> Self {
        Self::ImgUrl(url)
    }
}

#[derive(Clone, Debug)]
enum AvatarSlot {
    BuiltIn(UserAvatar),
    View(AnyView),
}

#[derive(Clone, Debug)]
enum TextSlot {
    Plain(SharedString),
    View(AnyView),
}

impl TextSlot {
    fn visible(&self) -> bool {
        match self {
            Self::Plain(text) => !text.is_empty(),
            Self::View(_) => true,
        }
    }

    fn render(self, variant: TextVariant, color: TextColor, cx: &App) -> impl IntoElement {
        let theme = cx.theme();
        match self {
            Self::Plain(text) => Text::new(text)
                .variant(variant)
                .color(color)
                .ellipsis()
                .into_any_element(),
            Self::View(view) => div()
                .min_w_0()
                .overflow_hidden()
                .text_variant(variant, theme)
                .text_color(color.color(theme))
                .when(direction(cx).is_rtl(), |slot| slot.text_right())
                .child(view)
                .into_any_element(),
        }
    }
}

/// The gap between the avatar and the info block (`--_--avatar-offset` of `User.scss`).
fn avatar_offset(size: UserSize) -> Pixels {
    match size {
        UserSize::X3s | UserSize::X2s | UserSize::Xs | UserSize::S => px(6.0),
        UserSize::M => spacing::X2,
        UserSize::L | UserSize::Xl => spacing::X3,
    }
}

/// A user avatar with a name and an optional description.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::{Avatar, User};
/// # fn build() -> impl gpui::IntoElement {
/// User::new()
///     .avatar(Avatar::text("Charles Darwin"))
///     .name("Charles Darwin")
///     .description("charles.darwin@gmail.com")
/// # }
/// ```
#[derive(Clone, Debug, Default, IntoElement)]
pub struct User {
    avatar: Option<AvatarSlot>,
    name: Option<TextSlot>,
    description: Option<TextSlot>,
    size: UserSize,
}

impl User {
    /// An empty user with the default `m` size.
    pub fn new() -> Self {
        Self::default()
    }

    /// The avatar (an [`Avatar`] or an image URL string).
    pub fn avatar(mut self, avatar: impl Into<UserAvatar>) -> Self {
        self.avatar = Some(AvatarSlot::BuiltIn(avatar.into()));
        self
    }

    pub fn avatar_view(mut self, avatar: impl Into<AnyView>) -> Self {
        self.avatar = Some(AvatarSlot::View(avatar.into()));
        self
    }

    /// The name shown next to the avatar.
    pub fn name(mut self, name: impl Into<SharedString>) -> Self {
        self.name = Some(TextSlot::Plain(name.into()));
        self
    }

    pub fn name_view(mut self, name: impl Into<AnyView>) -> Self {
        self.name = Some(TextSlot::View(name.into()));
        self
    }

    /// The optional secondary line, hidden for the compact sizes `3xs`/`2xs`/`xs`.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(TextSlot::Plain(description.into()));
        self
    }

    pub fn description_view(mut self, description: impl Into<AnyView>) -> Self {
        self.description = Some(TextSlot::View(description.into()));
        self
    }

    /// The size of the user, which also drives the avatar size.
    pub fn size(mut self, size: UserSize) -> Self {
        self.size = size;
        self
    }

    /// The size of this user (and of its avatar).
    pub fn user_size(&self) -> UserSize {
        self.size
    }
}

impl RenderOnce for User {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let size = self.size;
        let name = self.name.filter(TextSlot::visible);
        let description = self
            .description
            .filter(|text| text.visible() && !USER_COMPACT_SIZES.contains(&size));

        let mut root = div()
            .flex()
            .when(direction(cx).is_rtl(), |row| row.flex_row_reverse())
            .items_center()
            .min_w_0()
            .max_w_full()
            .gap(avatar_offset(size));

        if let Some(avatar) = self.avatar {
            let avatar = match avatar {
                AvatarSlot::BuiltIn(UserAvatar::Avatar(avatar)) => {
                    avatar.with_size(size).into_any_element()
                }
                AvatarSlot::BuiltIn(UserAvatar::ImgUrl(url)) => {
                    Avatar::img_url(url).size(size).into_any_element()
                }
                AvatarSlot::View(view) => view.into_any_element(),
            };
            root = root.child(div().flex().items_center().flex_shrink_0().child(avatar));
        }

        if name.is_some() || description.is_some() {
            let mut info = div().flex().flex_col().flex_auto().min_w_0();
            if let Some(name) = name {
                // `User.scss`: `body-short` for every size except `xl`, which uses `body-2`.
                let variant = if size == UserSize::Xl {
                    TextVariant::Body2
                } else {
                    TextVariant::BodyShort
                };
                info = info.child(name.render(variant, TextColor::Primary, cx));
            }
            if let Some(description) = description {
                info = info.child(description.render(
                    TextVariant::BodyShort,
                    TextColor::Secondary,
                    cx,
                ));
            }
            root = root.child(info);
        }

        root
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn avatar_offsets_follow_the_scss() {
        for size in [UserSize::X3s, UserSize::X2s, UserSize::Xs, UserSize::S] {
            assert_eq!(avatar_offset(size), px(6.0), "size {}", size.name());
        }
        assert_eq!(avatar_offset(UserSize::M), px(8.0));
        assert_eq!(avatar_offset(UserSize::L), px(12.0));
        assert_eq!(avatar_offset(UserSize::Xl), px(12.0));
    }

    #[test]
    fn compact_sizes_hide_the_description() {
        assert!(USER_COMPACT_SIZES.contains(&UserSize::X3s));
        assert!(USER_COMPACT_SIZES.contains(&UserSize::X2s));
        assert!(USER_COMPACT_SIZES.contains(&UserSize::Xs));
        assert!(!USER_COMPACT_SIZES.contains(&UserSize::S));
    }
}
