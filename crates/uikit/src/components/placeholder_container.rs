//! Gravity [`PlaceholderContainer`] — an image + title + description + actions empty state.
//!
//! Ported from `@gravity-ui/uikit`'s `PlaceholderContainer` (`PlaceholderContainer.tsx` +
//! `PlaceholderContainer.scss`, v8.3.0): the four sizes (`s`/`m`/`l`/`promo`), row and column
//! directions, left/center alignment, the image slot, the title/description or custom content,
//! the array of action buttons or a custom actions node and the `maxWidth` override. CSS class
//! block: `.g-placeholder-container`.
//!
//! Deviations from the web component:
//! * Use [`PlaceholderContainer::from_image`] for a GPUI image source or
//!   [`PlaceholderContainer::new`] for a custom image element.
//! * The optional container `id` does not exist in Gravity; it is only used to build stable
//!   element ids for focus tracking of the action buttons when an action has no id.
//! * Actions are constructed with [`PlaceholderAction`] so they render as Gravity [`Button`]s;
//!   a custom actions node can be provided with [`PlaceholderContainer::custom_actions`] instead.
//!
//! ```no_run
//! # use gpui::prelude::*;
//! # use gravity_uikit::{ButtonView, PlaceholderAction, PlaceholderContainer};
//! # fn build(image: impl gpui::IntoElement) -> impl gpui::IntoElement {
//! PlaceholderContainer::new(image)
//!     .title("Nothing here yet")
//!     .description("Create a resource to get started.")
//!     .actions(vec![PlaceholderAction::new("Create").view(ButtonView::Action)])
//! # }
//! ```

use std::rc::Rc;

use gpui::prelude::FluentBuilder as _;
use gpui::{
    AnyElement, App, ClickEvent, IntoElement, ParentElement, Pixels, RenderOnce, SharedString,
    StyleRefinement, Styled, TextAlign, Window, div, img, px,
};

use crate::components::button::{
    Button, ButtonIcon, ButtonPin, ButtonSize, ButtonView, ButtonWidth,
};
use crate::styling::StyledExt as _;
use crate::theme::{ActiveTheme, direction, spacing};
use crate::typography::{TextStyled, TextVariant};

/// The size of a placeholder, mirroring Gravity's `size` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlaceholderSize {
    /// 100px image, 320px body.
    S,
    /// 150px image, 430px body.
    M,
    /// 230px image, 600px body. The default.
    #[default]
    L,
    /// Like `l` but with header-1 title and no minimum content height.
    Promo,
}

impl PlaceholderSize {
    /// The Gravity CSS name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Promo => "promo",
        }
    }

    /// The image box width in row direction (`$image*Size`).
    pub fn image_size(self) -> Pixels {
        match self {
            Self::S => px(100.0),
            Self::M => px(150.0),
            Self::L | Self::Promo => px(230.0),
        }
    }

    /// The minimum height of the content column in row direction
    /// (`$contentHeight*Size`); `promo` has none.
    pub fn content_min_height(self) -> Option<Pixels> {
        match self {
            Self::S => Some(px(130.0)),
            Self::M => Some(px(180.0)),
            Self::L => Some(px(320.0)),
            Self::Promo => None,
        }
    }

    /// The max width of the body (`$container*RowSize` / `$container*ColSize`).
    pub fn body_max_width(self, direction: PlaceholderDirection) -> Pixels {
        match (direction, self) {
            (PlaceholderDirection::Row, Self::S) => px(320.0),
            (PlaceholderDirection::Row, Self::M) => px(430.0),
            (PlaceholderDirection::Row, Self::L | Self::Promo) => px(600.0),
            (PlaceholderDirection::Column, Self::S | Self::M) => px(320.0),
            (PlaceholderDirection::Column, Self::L | Self::Promo) => px(430.0),
        }
    }

    /// The root padding (`--g-spacing-5` / `--g-spacing-7`).
    pub fn padding(self, direction: PlaceholderDirection) -> Pixels {
        match (direction, self) {
            (_, Self::S) => spacing::X5,
            (PlaceholderDirection::Column, Self::Promo) => spacing::X5,
            (_, Self::M | Self::L | Self::Promo) => spacing::X7,
        }
    }

    /// The gap between the image and the content in row direction
    /// (`--g-spacing-5` / `7` / `10`).
    pub fn content_offset(self) -> Pixels {
        match self {
            Self::S => spacing::X5,
            Self::M => spacing::X7,
            Self::L | Self::Promo => spacing::X10,
        }
    }

    /// The margin above the description (`--g-spacing-1` / `2` / `3`).
    pub fn description_gap(self) -> Pixels {
        match self {
            Self::S => spacing::X1,
            Self::M => spacing::X2,
            Self::L | Self::Promo => spacing::X3,
        }
    }

    /// The title typography (`subheader-1` / `2` / `3`, `header-1` for `promo`).
    pub fn title_variant(self) -> TextVariant {
        match self {
            Self::S => TextVariant::Subheader1,
            Self::M => TextVariant::Subheader2,
            Self::L => TextVariant::Subheader3,
            Self::Promo => TextVariant::Header1,
        }
    }
}

/// The layout direction of a placeholder, mirroring Gravity's `direction` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlaceholderDirection {
    /// Image on the start, content on the end (default).
    #[default]
    Row,
    /// Image above the content, everything centred.
    Column,
}

impl PlaceholderDirection {
    /// The Gravity CSS name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Row => "row",
            Self::Column => "column",
        }
    }
}

/// Where the placeholder sits inside its flex parent, mirroring Gravity's `align` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PlaceholderAlign {
    /// Start of the row.
    Left,
    /// Centre of the row (default).
    #[default]
    Center,
}

impl PlaceholderAlign {
    /// The Gravity CSS name.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
        }
    }
}

type ClickHandler = Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// One action button of a [`PlaceholderContainer`] (`PlaceholderContainerActionProps`).
pub struct PlaceholderAction {
    id: Option<SharedString>,
    text: SharedString,
    view: ButtonView,
    size: ButtonSize,
    width: ButtonWidth,
    start_icon: Option<ButtonIcon>,
    end_icon: Option<ButtonIcon>,
    pin: ButtonPin,
    disabled: bool,
    loading: bool,
    on_click: Option<ClickHandler>,
}

impl PlaceholderAction {
    /// An action with the given button text, rendered as a default [`Button`].
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            id: None,
            text: text.into(),
            view: ButtonView::Normal,
            size: ButtonSize::M,
            width: ButtonWidth::Auto,
            start_icon: None,
            end_icon: None,
            pin: ButtonPin::RoundRound,
            disabled: false,
            loading: false,
            on_click: None,
        }
    }

    /// An optional element id for the rendered button (used for focus tracking).
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The button view (`ButtonProps['view']`).
    pub fn view(mut self, view: ButtonView) -> Self {
        self.view = view;
        self
    }

    /// The button size (`ButtonProps['size']`).
    pub fn size(mut self, size: ButtonSize) -> Self {
        self.size = size;
        self
    }

    /// The action button width.
    pub fn width(mut self, width: ButtonWidth) -> Self {
        self.width = width;
        self
    }

    /// An icon before the action text.
    pub fn start_icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.start_icon = Some(icon.into());
        self
    }

    /// An icon after the action text.
    pub fn end_icon(mut self, icon: impl Into<ButtonIcon>) -> Self {
        self.end_icon = Some(icon.into());
        self
    }

    /// The button pin (`ButtonProps['pin']`).
    pub fn pin(mut self, pin: ButtonPin) -> Self {
        self.pin = pin;
        self
    }

    /// Disables the action button.
    pub fn disabled(mut self, disabled: bool) -> Self {
        self.disabled = disabled;
        self
    }

    /// Shows the button loading stripes.
    pub fn loading(mut self, loading: bool) -> Self {
        self.loading = loading;
        self
    }

    /// The click handler of the action button (`ButtonProps['onClick']`).
    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }

    /// Renders the Gravity button, generating a deterministic fallback id if none was provided.
    fn render(self, prefix: &str, index: usize) -> Button {
        let id = self
            .id
            .unwrap_or_else(|| format!("{prefix}-action-{index}").into());
        let mut button = Button::new(id)
            .label(self.text)
            .view(self.view)
            .size(self.size)
            .width(self.width)
            .pin(self.pin)
            .disabled(self.disabled)
            .loading(self.loading)
            .when_some(self.start_icon, Button::start_icon)
            .when_some(self.end_icon, Button::end_icon);
        if let Some(handler) = self.on_click {
            button = button.on_click(move |event, window, cx| handler(event, window, cx));
        }
        button
    }
}

enum PlaceholderImage {
    Element(AnyElement),
    Source(gpui::ImageSource),
}

/// A Gravity placeholder container (empty state).
#[derive(IntoElement)]
pub struct PlaceholderContainer {
    id: Option<SharedString>,
    image: PlaceholderImage,
    title: Option<AnyElement>,
    description: Option<AnyElement>,
    content: Option<AnyElement>,
    actions: Vec<PlaceholderAction>,
    custom_actions: Option<AnyElement>,
    size: PlaceholderSize,
    direction: PlaceholderDirection,
    align: PlaceholderAlign,
    max_width: Option<Pixels>,
    body_style: Option<Box<StyleRefinement>>,
}

impl PlaceholderContainer {
    /// A placeholder showing `image` (Gravity's required `image` prop).
    pub fn new(image: impl IntoElement) -> Self {
        Self::with_image(PlaceholderImage::Element(image.into_any_element()))
    }

    /// A placeholder displaying a GPUI image source in Gravity's image slot.
    pub fn from_image(source: impl Into<gpui::ImageSource>) -> Self {
        Self::with_image(PlaceholderImage::Source(source.into()))
    }

    fn with_image(image: PlaceholderImage) -> Self {
        Self {
            id: None,
            image,
            title: None,
            description: None,
            content: None,
            actions: Vec::new(),
            custom_actions: None,
            size: PlaceholderSize::L,
            direction: PlaceholderDirection::Row,
            align: PlaceholderAlign::Center,
            max_width: None,
            body_style: None,
        }
    }

    /// An optional id used to build deterministic element ids for the action buttons. Gravity has
    /// no such prop; focus tracking in GPUI needs stable ids.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = Some(id.into());
        self
    }

    /// The title above the description (`title`).
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        let title = title.into();
        self.title = (!title.is_empty()).then(|| title.into_any_element());
        self
    }

    /// A custom title node with the placeholder size's inherited heading style.
    pub fn title_element(mut self, title: impl IntoElement) -> Self {
        self.title = Some(title.into_any_element());
        self
    }

    /// The description text (`description`).
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        let description = description.into();
        self.description = (!description.is_empty()).then(|| description.into_any_element());
        self
    }

    /// A custom description node.
    pub fn description_element(mut self, description: impl IntoElement) -> Self {
        self.description = Some(description.into_any_element());
        self
    }

    /// A custom content node; overrides the title and description (`content`).
    pub fn content(mut self, content: impl IntoElement) -> Self {
        self.content = Some(content.into_any_element());
        self
    }

    /// The list of action buttons (`actions` as an array of action props).
    pub fn actions(mut self, actions: impl IntoIterator<Item = PlaceholderAction>) -> Self {
        self.actions.extend(actions);
        self
    }

    /// A custom actions node; overrides [`PlaceholderContainer::actions`] (`actions` as a node).
    pub fn custom_actions(mut self, actions: impl IntoElement) -> Self {
        self.custom_actions = Some(actions.into_any_element());
        self
    }

    /// The size of the placeholder.
    pub fn size(mut self, size: PlaceholderSize) -> Self {
        self.size = size;
        self
    }

    /// Row (image + content) or column (image above content).
    pub fn direction(mut self, direction: PlaceholderDirection) -> Self {
        self.direction = direction;
        self
    }

    /// Where the placeholder sits inside its parent.
    pub fn align(mut self, align: PlaceholderAlign) -> Self {
        self.align = align;
        self
    }

    /// Overrides the body max width (`maxWidth`).
    pub fn max_width(mut self, max_width: impl Into<Pixels>) -> Self {
        self.max_width = Some(max_width.into());
        self
    }

    /// Applies styles to the body that holds the image and content.
    pub fn body_style(mut self, style: StyleRefinement) -> Self {
        self.body_style = Some(Box::new(style));
        self
    }
}

impl RenderOnce for PlaceholderContainer {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let theme = &theme;
        let row = self.direction == PlaceholderDirection::Row;
        let rtl = direction(cx).is_rtl();
        let padding = self.size.padding(self.direction);
        let prefix: SharedString = self.id.clone().unwrap_or_else(|| "placeholder".into());

        let root = div()
            .flex()
            .when(rtl, Styled::flex_row_reverse)
            .w_full()
            .items_center()
            .p(padding)
            .text_variant(TextVariant::Body1, theme)
            .text_color(theme.color.text_primary)
            .when(self.align == PlaceholderAlign::Center, |root| {
                root.justify_center()
            });

        let body_max_width = self
            .max_width
            .unwrap_or_else(|| self.size.body_max_width(self.direction));
        let mut body = div().flex().items_center().min_w_0().max_w(body_max_width);
        if row {
            body = body.when(rtl, Styled::flex_row_reverse);
        } else {
            body = body.flex_col();
        }
        if !row && self.size == PlaceholderSize::Promo {
            body = body.w_full();
        }

        // The image box: Gravity sizes the slot and lets the image scale down inside it.
        let mut image = div().flex_shrink_0();
        if row {
            image = image.w(self.size.image_size());
        } else {
            image = image.max_h(self.size.image_size());
        }
        let image_element = match self.image {
            PlaceholderImage::Element(element) => element,
            PlaceholderImage::Source(source) => img(source)
                .when(row, |image| image.max_w(self.size.image_size()))
                .when(!row, |image| image.max_h(self.size.image_size()))
                .into_any_element(),
        };
        body = body
            .when_some(self.body_style, |body, style| body.refine_style(&style))
            .child(image.child(image_element));

        // The content column.
        let mut content = div()
            .flex()
            .flex_col()
            .justify_center()
            .flex_grow_1()
            .flex_basis(Pixels::ZERO)
            .min_w_0();
        if row {
            content = content
                .when_else(
                    rtl,
                    |content| {
                        content
                            .items_end()
                            .text_right()
                            .mr(self.size.content_offset())
                    },
                    |content| content.items_start().ml(self.size.content_offset()),
                )
                .when_some(self.size.content_min_height(), |content, height| {
                    content.min_h(height)
                });
        } else {
            content = content
                .items_center()
                .max_w_full()
                .flex_shrink_0()
                .text_align(TextAlign::Center)
                .mt(spacing::X5);
        }

        if let Some(custom_content) = self.content {
            content = content.child(custom_content);
        } else {
            content = content
                .when_some(self.title, |content, title| {
                    content.child(
                        div()
                            .w_full()
                            .text_variant(self.size.title_variant(), theme)
                            .child(title),
                    )
                })
                .when_some(self.description, |content, description| {
                    content.child(
                        div()
                            .w_full()
                            .mt(self.size.description_gap())
                            .child(description),
                    )
                });
        }

        // The actions row.
        if let Some(custom_actions) = self.custom_actions {
            content = content.child(custom_actions);
        } else if !self.actions.is_empty() {
            let mut actions = div()
                .flex()
                .when(rtl, Styled::flex_row_reverse)
                .mt(spacing::X5)
                .gap(spacing::X5);
            for (index, action) in self.actions.into_iter().enumerate() {
                actions = actions.child(action.render(prefix.as_ref(), index));
            }
            content = content.child(actions);
        }

        root.child(body.child(content))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn enum_names_match_gravity_classes() {
        assert_eq!(PlaceholderSize::Promo.name(), "promo");
        assert_eq!(PlaceholderDirection::Column.name(), "column");
        assert_eq!(PlaceholderAlign::Center.name(), "center");
    }

    #[test]
    fn sizes_match_the_scss_metrics() {
        assert_eq!(PlaceholderSize::S.image_size(), px(100.0));
        assert_eq!(PlaceholderSize::M.image_size(), px(150.0));
        assert_eq!(PlaceholderSize::L.image_size(), px(230.0));
        assert_eq!(
            PlaceholderSize::S.body_max_width(PlaceholderDirection::Row),
            px(320.0)
        );
        assert_eq!(
            PlaceholderSize::L.body_max_width(PlaceholderDirection::Column),
            px(430.0)
        );
        assert_eq!(
            PlaceholderSize::S.padding(PlaceholderDirection::Row),
            spacing::X5
        );
        assert_eq!(
            PlaceholderSize::M.padding(PlaceholderDirection::Row),
            spacing::X7
        );
        assert_eq!(PlaceholderSize::L.content_min_height(), Some(px(320.0)));
        assert_eq!(PlaceholderSize::Promo.content_min_height(), None);
    }
}
