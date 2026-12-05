//! Gravity [`Toaster`] — the global toast manager and its host view.
//!
//! Ports `@gravity-ui/uikit` v8.3.0 `Toaster/` (`Toaster.ts`, `ToasterComponent`,
//! `Toast/Toast.tsx` + `Toast.scss`, `ToastList/`): themed toasts stacked in the bottom-right
//! corner of the window, with a title, optional description, action buttons, a close button and
//! auto-hiding after a timeout (5s by default).
//!
//! # Public API
//!
//! ```no_run
//! # use std::time::Duration;
//! # use gpui::{App, prelude::*};
//! # use gravity_uikit::{Toast, ToastAction, Toaster};
//! # fn demo(cx: &mut App) {
//! // Once, while setting up the app: create the host and render it at the app root.
//! // let host = Toaster::init(cx);
//! Toaster::push(cx, Toast::danger("Could not save the file"));
//! Toaster::push(
//!     cx,
//!     Toast::success("Saved")
//!         .description("The document was written to disk")
//!         .action(ToastAction::new("Undo", |_window, _cx| {}))
//!         .auto_hide(Duration::from_secs(8)),
//! );
//! # }
//! ```
//!
//! `Toaster::init` installs a GPUI global with the host entity and returns it; render that
//! entity once at the app root (`root.child(host)`). [`Toaster::push`] also initialises the host
//! lazily, so forgetting `init` at worst moves the host creation to the first toast.
//!
//! Toasts are painted by a deferred window-level draw (like all overlays), so they escape scroll
//! containers and stay on top of the app.
//!
//! # Deviations from the web component
//!
//! * `Toaster.Provider`/`useToaster`/`withToaster`/`ToasterComponent` are replaced by the GPUI
//!   global [`Toaster::push`]/[`Toaster::remove`] API plus a single [`ToasterHost`] view.
//! * The enter/exit height animations are omitted; toasts appear and disappear instantly.
//! * Arbitrary React `content` is not supported — a toast has a title, a description, actions
//!   and an optional icon. Use [`Toast::icon`] for a custom icon.
//! * [`Toast::progress`] is an extension (Gravity has no progress bar): a thin bar under the
//!   toast drains over the auto-hide timeout.
//! * `data-qa`/`className`/`renderIcon` have no equivalent.

use std::{
    fmt,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
    time::Duration,
};

use gpui::{
    Animation, AnimationExt as _, AnyElement, App, Context, ElementId, Global, Hsla, IntoElement,
    ParentElement, Pixels, Render, SharedString, Window, div, prelude::*, px,
};

use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::components::overlay::{layer, window_layer};
use crate::icons::{Icon, IconName};
use crate::styling::h_flex;
use crate::theme::ActiveTheme;
use crate::typography::{TextStyled, TextVariant};

/// Gravity's default toast timeout (`DEFAULT_TIMEOUT = 5000`).
pub const TOAST_DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);
/// The width of the toast stack (`--g-toaster-width: 312px`).
pub const TOASTER_WIDTH: Pixels = px(312.0);
/// The gap between toasts and the window edge (Gravity `--_->item-gap: 10px`, `inset-end: 10px`).
pub const TOASTER_EDGE_OFFSET: Pixels = px(10.0);

static TOAST_ID_COUNTER: AtomicU64 = AtomicU64::new(1);

/// The theme of a toast, mirroring Gravity's `ToastTheme`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ToastTheme {
    /// Base-float background, no icon.
    #[default]
    Normal,
    /// Info background and icon.
    Info,
    /// Positive background and icon.
    Success,
    /// Warning background and icon.
    Warning,
    /// Danger background and icon.
    Danger,
    /// Utility background and icon.
    Utility,
}

impl ToastTheme {
    /// All themes Gravity supports (`TOAST_THEMES`).
    pub const ALL: [Self; 6] = [
        Self::Normal,
        Self::Info,
        Self::Success,
        Self::Warning,
        Self::Danger,
        Self::Utility,
    ];

    /// The Gravity CSS name, e.g. `"success"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Info => "info",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Danger => "danger",
            Self::Utility => "utility",
        }
    }

    /// The toast background (`--g-color-base-*`).
    fn background(self, cx: &App) -> Hsla {
        let color = &cx.theme().color;
        match self {
            Self::Normal => color.base_float.into(),
            Self::Info => color.base_info_light.into(),
            Self::Success => color.base_positive_light.into(),
            Self::Warning => color.base_warning_light.into(),
            Self::Danger => color.base_danger_light.into(),
            Self::Utility => color.base_utility_light.into(),
        }
    }

    /// The icon colour (`--g-color-text-*-heavy`).
    fn icon_color(self, cx: &App) -> Hsla {
        let color = &cx.theme().color;
        match self {
            Self::Normal => color.text_primary.into(),
            Self::Info => color.text_info_heavy.into(),
            Self::Success => color.text_positive_heavy.into(),
            Self::Warning => color.text_warning_heavy.into(),
            Self::Danger => color.text_danger_heavy.into(),
            Self::Utility => color.text_utility_heavy.into(),
        }
    }

    /// The default icon of the theme (`TITLE_ICONS` in Gravity's `Toast.tsx`).
    fn default_icon(self) -> Option<IconName> {
        match self {
            Self::Normal => None,
            Self::Info => Some(IconName::CircleInfoFill),
            Self::Success => Some(IconName::CircleCheckFill),
            Self::Warning => Some(IconName::TriangleExclamationFill),
            Self::Danger => Some(IconName::TriangleExclamationFill),
            Self::Utility => Some(IconName::ThunderboltFill),
        }
    }
}

/// The identifier of a pushed toast.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct ToastId(SharedString);

impl ToastId {
    /// The identifier as a string.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for ToastId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// An action button shown in the toast (Gravity `ToastAction`).
#[derive(Clone)]
pub struct ToastAction {
    label: SharedString,
    view: ButtonView,
    remove_after_click: bool,
    on_click: Rc<dyn Fn(&mut Window, &mut App)>,
}

impl fmt::Debug for ToastAction {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToastAction")
            .field("label", &self.label)
            .field("view", &self.view)
            .field("remove_after_click", &self.remove_after_click)
            .finish_non_exhaustive()
    }
}

impl ToastAction {
    /// An action with the Gravity default `outlined` view that removes the toast after a click.
    pub fn new(
        label: impl Into<SharedString>,
        on_click: impl Fn(&mut Window, &mut App) + 'static,
    ) -> Self {
        Self {
            label: label.into(),
            view: ButtonView::Outlined,
            remove_after_click: true,
            on_click: Rc::new(on_click),
        }
    }

    /// The button view of the action (Gravity `view`, default `outlined`).
    pub fn view(mut self, view: ButtonView) -> Self {
        self.view = view;
        self
    }

    /// Whether the toast is removed after the action is clicked (Gravity
    /// `removeAfterClick`, default `true`).
    pub fn remove_after_click(mut self, remove_after_click: bool) -> Self {
        self.remove_after_click = remove_after_click;
        self
    }
}

/// A toast to show with [`Toaster::push`].
#[derive(Clone)]
pub struct Toast {
    id: ToastId,
    theme: ToastTheme,
    title: SharedString,
    description: Option<SharedString>,
    actions: Vec<ToastAction>,
    auto_hide: Option<Duration>,
    closable: bool,
    progress: bool,
    icon: Option<IconName>,
    icon_explicit: bool,
}

impl fmt::Debug for Toast {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Toast")
            .field("id", &self.id)
            .field("theme", &self.theme)
            .field("title", &self.title)
            .field("description", &self.description)
            .finish_non_exhaustive()
    }
}

impl Toast {
    fn themed(theme: ToastTheme, title: impl Into<SharedString>) -> Self {
        let id = TOAST_ID_COUNTER.fetch_add(1, Ordering::Relaxed);
        Self {
            id: ToastId(SharedString::from(format!("gravity-toast-{id}"))),
            theme,
            title: title.into(),
            description: None,
            actions: Vec::new(),
            auto_hide: Some(TOAST_DEFAULT_TIMEOUT),
            closable: true,
            progress: false,
            icon: None,
            icon_explicit: false,
        }
    }

    /// A neutral toast (`base-float` background, no icon).
    pub fn normal(title: impl Into<SharedString>) -> Self {
        Self::themed(ToastTheme::Normal, title)
    }

    /// An info toast.
    pub fn info(title: impl Into<SharedString>) -> Self {
        Self::themed(ToastTheme::Info, title)
    }

    /// A success toast.
    pub fn success(title: impl Into<SharedString>) -> Self {
        Self::themed(ToastTheme::Success, title)
    }

    /// A warning toast.
    pub fn warning(title: impl Into<SharedString>) -> Self {
        Self::themed(ToastTheme::Warning, title)
    }

    /// A danger toast.
    pub fn danger(title: impl Into<SharedString>) -> Self {
        Self::themed(ToastTheme::Danger, title)
    }

    /// A utility toast.
    pub fn utility(title: impl Into<SharedString>) -> Self {
        Self::themed(ToastTheme::Utility, title)
    }

    /// Replaces the title.
    pub fn title(mut self, title: impl Into<SharedString>) -> Self {
        self.title = title.into();
        self
    }

    /// The secondary line under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.description = Some(description.into());
        self
    }

    /// Adds an action button.
    pub fn action(mut self, action: ToastAction) -> Self {
        self.actions.push(action);
        self
    }

    /// Adds several action buttons.
    pub fn actions(mut self, actions: impl IntoIterator<Item = ToastAction>) -> Self {
        self.actions.extend(actions);
        self
    }

    /// Overrides the auto-hide timeout (`None` keeps the toast until it is closed).
    pub fn auto_hide(mut self, after: Duration) -> Self {
        self.auto_hide = Some(after);
        self
    }

    /// Keeps the toast until it is removed manually (Gravity `autoHiding: false`).
    pub fn no_auto_hide(mut self) -> Self {
        self.auto_hide = None;
        self
    }

    /// Shows the close button (Gravity `isClosable`, default `true`).
    pub fn closable(mut self, closable: bool) -> Self {
        self.closable = closable;
        self
    }

    /// Shows a progress bar that drains over the auto-hide timeout (extension).
    pub fn progress(mut self, progress: bool) -> Self {
        self.progress = progress;
        self
    }

    /// Overrides the theme icon; `None` hides the icon (Gravity `renderIcon`).
    pub fn icon(mut self, icon: Option<IconName>) -> Self {
        self.icon = icon;
        self.icon_explicit = true;
        self
    }

    /// Sets an explicit id (Gravity toast `name`); pushing a toast with the same id replaces the
    /// existing one.
    pub fn id(mut self, id: impl Into<SharedString>) -> Self {
        self.id = ToastId(id.into());
        self
    }

    /// The identifier of the toast.
    pub fn toast_id(&self) -> &ToastId {
        &self.id
    }
}

struct ActiveToast {
    toast: Toast,
}

/// The view that renders the toast stack. Render it once at the app root.
pub struct ToasterHost {
    toasts: Vec<ActiveToast>,
}

impl fmt::Debug for ToasterHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToasterHost")
            .field("toasts", &self.toasts.len())
            .finish()
    }
}

impl ToasterHost {
    /// Creates an empty host. Prefer [`Toaster::init`], which also installs the GPUI global.
    pub fn new(_cx: &mut App) -> Self {
        Self { toasts: Vec::new() }
    }

    /// The number of visible toasts.
    pub fn len(&self) -> usize {
        self.toasts.len()
    }

    /// Whether there are no toasts.
    pub fn is_empty(&self) -> bool {
        self.toasts.is_empty()
    }

    fn add(&mut self, toast: Toast, cx: &mut Context<Self>) {
        let id = toast.id.clone();
        if let Some(index) = self.toasts.iter().position(|entry| entry.toast.id == id) {
            self.toasts.remove(index);
        }
        let auto_hide = toast.auto_hide;
        self.toasts.push(ActiveToast { toast });

        if let Some(after) = auto_hide {
            let timer = cx.spawn(async move |this, cx| {
                cx.background_executor().timer(after).await;
                this.update(cx, |host, cx| host.remove(&id, cx)).ok();
            });
            timer.detach();
        }
        cx.notify();
    }

    fn remove(&mut self, id: &ToastId, cx: &mut Context<Self>) {
        let before = self.toasts.len();
        self.toasts.retain(|entry| &entry.toast.id != id);
        if self.toasts.len() != before {
            cx.notify();
        }
    }

    fn clear(&mut self, cx: &mut Context<Self>) {
        if !self.toasts.is_empty() {
            self.toasts.clear();
            cx.notify();
        }
    }

    fn has(&self, id: &ToastId) -> bool {
        self.toasts.iter().any(|entry| &entry.toast.id == id)
    }

    fn render_toast(&self, toast: &Toast, host: gpui::Entity<Self>, cx: &mut App) -> AnyElement {
        let theme = cx.theme();
        let background = toast.theme.background(cx);
        let icon = if toast.icon_explicit {
            toast.icon
        } else {
            toast.theme.default_icon()
        };

        let mut root = div()
            .id(ElementId::Name(format!("{}-toast", toast.id).into()))
            .relative()
            .flex()
            .flex_row()
            .w_full()
            .mb(TOASTER_EDGE_OFFSET)
            .p(px(16.0))
            .rounded(px(8.0))
            .bg(background)
            .shadow(theme.shadows.toast.clone())
            .overflow_hidden()
            .text_variant(TextVariant::Body2, theme)
            .text_color(theme.color.text_primary);

        if let Some(icon) = icon {
            root = root.child(
                h_flex()
                    .flex_shrink_0()
                    .pr(px(8.0))
                    .pt(px(2.0))
                    .text_color(toast.theme.icon_color(cx))
                    .child(Icon::new(icon).size(px(20.0))),
            );
        }

        let mut container = div().flex().flex_col().flex_1().min_w(px(0.0));

        let has_title = !toast.title.is_empty();
        if has_title {
            container = container.child(
                div()
                    .text_variant(TextVariant::Subheader3, theme)
                    .text_color(theme.color.text_primary)
                    .when(toast.closable, |this| this.pr(px(32.0)))
                    .child(toast.title.clone()),
            );
        }

        if let Some(description) = toast.description.clone() {
            container = container.child(
                div()
                    .text_variant(TextVariant::Body2, theme)
                    .text_color(theme.color.text_primary)
                    .when(!has_title, |this| this.pr(px(32.0)))
                    .when(has_title, |this| this.mt(px(8.0)))
                    .child(description),
            );
        }

        if !toast.actions.is_empty() {
            let mut actions = h_flex().mt(px(12.0)).flex_wrap().gap(px(8.0));
            let toast_id = toast.id.clone();
            for action in &toast.actions {
                let on_click = action.on_click.clone();
                let remove_after_click = action.remove_after_click;
                let host = host.clone();
                let toast_id = toast_id.clone();
                actions = actions.child(
                    Button::new(format!("{}-action-{}", toast.id, action.label))
                        .label(action.label.clone())
                        .view(action.view)
                        .size(ButtonSize::L)
                        .on_click(move |_, window, cx| {
                            (on_click)(window, cx);
                            if remove_after_click {
                                host.update(cx, |host, cx| host.remove(&toast_id, cx));
                            }
                        }),
                );
            }
            container = container.child(actions);
        }

        root = root.child(container);

        if toast.closable {
            let host = host.clone();
            let toast_id = toast.id.clone();
            root = root.child(
                div().absolute().top(px(16.0)).right(px(16.0)).child(
                    Button::icon(format!("{}-close", toast.id), IconName::Xmark)
                        .view(ButtonView::Flat)
                        .size(ButtonSize::S)
                        .on_click(move |_, _window, cx| {
                            host.update(cx, |host, cx| host.remove(&toast_id, cx));
                        }),
                ),
            );
        }

        if toast.progress {
            if let Some(after) = toast.auto_hide {
                let fill = div()
                    .h(px(2.0))
                    .bg(toast.theme.icon_color(cx))
                    .rounded(px(1.0))
                    .with_animation(
                        ElementId::Name(format!("{}-progress", toast.id).into()),
                        Animation::new(after),
                        |this, delta| {
                            this.w(px(f32::from(TOASTER_WIDTH) * (1.0 - delta)))
                        },
                    );
                root = root.child(
                    div()
                        .absolute()
                        .bottom_0()
                        .left_0()
                        .right_0()
                        .h(px(2.0))
                        .bg(theme.color.base_generic)
                        .child(fill),
                );
            }
        }

        root.into_any_element()
    }
}

impl Render for ToasterHost {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let viewport = window.viewport_size();
        let mut stack = div()
            .absolute()
            .bottom(TOASTER_EDGE_OFFSET)
            .right(TOASTER_EDGE_OFFSET)
            .w(TOASTER_WIDTH)
            .flex()
            .flex_col();
        let _ = viewport;

        let host = cx.entity();
        for entry in &self.toasts {
            let toast = self.render_toast(&entry.toast, host.clone(), cx);
            stack = stack.child(toast);
        }

        window_layer(window, layer::TOASTER, stack)
    }
}

/// The global state installed by [`Toaster::init`].
struct ToasterGlobal {
    host: gpui::Entity<ToasterHost>,
}

impl Global for ToasterGlobal {}

/// The Gravity toaster: a global toast queue rendered by [`ToasterHost`].
///
/// `Toaster` is a namespace type; it holds no state itself.
#[derive(Clone, Copy, Debug, Default)]
pub struct Toaster;

impl Toaster {
    /// Installs the global toast manager and returns the host view to render at the app root.
    ///
    /// Calling this more than once keeps the first host (and its toasts).
    pub fn init(cx: &mut App) -> gpui::Entity<ToasterHost> {
        if let Some(global) = cx.try_global::<ToasterGlobal>() {
            return global.host.clone();
        }
        let host = cx.new(|cx| ToasterHost::new(cx));
        cx.set_global(ToasterGlobal { host: host.clone() });
        host
    }

    /// Returns the host view, initialising the global manager if needed.
    pub fn host(cx: &mut App) -> gpui::Entity<ToasterHost> {
        if let Some(global) = cx.try_global::<ToasterGlobal>() {
            global.host.clone()
        } else {
            Self::init(cx)
        }
    }

    /// Queues a toast and returns its id. Pushing a toast with an existing id replaces it.
    pub fn push(cx: &mut App, toast: Toast) -> ToastId {
        let id = toast.id.clone();
        let host = Self::host(cx);
        host.update(cx, |host, cx| host.add(toast, cx));
        id
    }

    /// Removes a toast by id. Unknown ids are ignored.
    pub fn remove(cx: &mut App, id: &ToastId) {
        let host = Self::host(cx);
        host.update(cx, |host, cx| host.remove(id, cx));
    }

    /// Removes every toast.
    pub fn clear(cx: &mut App) {
        let host = Self::host(cx);
        host.update(cx, |host, cx| host.clear(cx));
    }

    /// Whether a toast with `id` is currently shown.
    pub fn has(cx: &mut App, id: &ToastId) -> bool {
        let host = Self::host(cx);
        host.read(cx).has(id)
    }
}

/// Convenience: [`Toaster::push`] of a plain title toast.
pub fn show_toast(cx: &mut App, toast: Toast) -> ToastId {
    Toaster::push(cx, toast)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn themes_match_gravity() {
        assert_eq!(ToastTheme::ALL.len(), 6);
        assert_eq!(ToastTheme::default(), ToastTheme::Normal);
        assert_eq!(ToastTheme::Success.name(), "success");
        assert!(ToastTheme::Normal.default_icon().is_none());
        assert!(ToastTheme::Danger.default_icon().is_some());
    }

    #[test]
    fn toast_defaults() {
        let toast = Toast::danger("Could not save");
        assert_eq!(toast.theme, ToastTheme::Danger);
        assert_eq!(toast.auto_hide, Some(TOAST_DEFAULT_TIMEOUT));
        assert!(toast.closable);
        assert!(!toast.progress);
    }
}
