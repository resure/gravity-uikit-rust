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
//! * Use an independent [`ToasterHost`] for a local queue, or [`Toaster::push`] and
//!   [`Toaster::remove`] for the global host.
//! * [`Toast::progress`] is an extension (Gravity has no progress bar): a thin bar under the
//!   toast drains over the auto-hide timeout.
//! * `data-qa`/`className` are web-specific.

use std::{
    cell::Cell,
    fmt,
    rc::Rc,
    sync::atomic::{AtomicU64, Ordering},
    time::{Duration, Instant},
};

use gpui::{
    AnyElement, AnyView, App, AvailableSpace, Bounds, Context, DispatchPhase, Element, ElementId,
    Entity, Global, GlobalElementId, Hsla, InspectorElementId, IntoElement, LayoutId,
    MouseExitEvent, MouseMoveEvent, ParentElement, Pixels, Point, Render, SharedString, Style,
    Task, TextAlign, WeakEntity, Window, canvas, div, point, prelude::*, px, size,
};

use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::components::overlay::{InlineLayer, LayerArea, OverlayEasing, layer, window_layer};
use crate::icons::{Icon, IconName};
use crate::styling::h_flex;
use crate::theme::ActiveTheme;
use crate::typography::{Text, TextStyled, TextVariant, TextWordBreak, selectable_wrapped_text};

/// Gravity's default toast timeout (`DEFAULT_TIMEOUT = 5000`).
pub const TOAST_DEFAULT_TIMEOUT: Duration = Duration::from_secs(5);
/// The width of the toast stack (`--g-toaster-width: 312px`).
pub const TOASTER_WIDTH: Pixels = px(312.0);
/// The toast stack edge inset (`inset-inline-end: 10px`).
pub const TOASTER_EDGE_OFFSET: Pixels = px(10.0);
const TOAST_TRANSITION: Duration = Duration::from_millis(600);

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
        let tint = match self {
            Self::Normal => return color.base_float.into(),
            Self::Info => color.base_info_light,
            Self::Success => color.base_positive_light,
            Self::Warning => color.base_warning_light,
            Self::Danger => color.base_danger_light,
            Self::Utility => color.base_utility_light,
        };
        color.base_background.blend(tint).into()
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
    content: Option<ToastContent>,
    actions: ToastActions,
    auto_hide: Option<Duration>,
    closable: bool,
    progress: bool,
    icon: ToastIcon,
    style: ToastStyleOverrides,
    on_close: Option<Rc<dyn Fn(&mut App)>>,
}

/// Per-toast dimensions and border styling.
#[derive(Clone, Copy, Debug, Default)]
pub struct ToastStyleOverrides {
    pub width: Option<Pixels>,
    pub border: Option<(Pixels, Hsla)>,
    pub corner_radius: Option<Pixels>,
}

#[derive(Clone, Debug)]
enum ToastContent {
    Text(SharedString),
    View(AnyView),
}

#[derive(Clone)]
enum ToastActions {
    Buttons(Vec<ToastAction>),
    View(AnyView),
}

#[derive(Clone)]
enum ToastIcon {
    Theme,
    BuiltIn(Option<IconName>),
    View(AnyView),
}

impl fmt::Debug for Toast {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Toast")
            .field("id", &self.id)
            .field("theme", &self.theme)
            .field("title", &self.title)
            .field("content", &self.content)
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
            content: None,
            actions: ToastActions::Buttons(Vec::new()),
            auto_hide: Some(TOAST_DEFAULT_TIMEOUT),
            closable: true,
            progress: false,
            icon: ToastIcon::Theme,
            style: ToastStyleOverrides::default(),
            on_close: None,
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

    /// Set the width and border of this toast without changing its stack neighbors.
    pub fn style_overrides(mut self, style: ToastStyleOverrides) -> Self {
        self.style = style;
        self
    }

    /// The secondary line under the title.
    pub fn description(mut self, description: impl Into<SharedString>) -> Self {
        self.content = Some(ToastContent::Text(description.into()));
        self
    }

    pub fn content_view(mut self, content: impl Into<AnyView>) -> Self {
        self.content = Some(ToastContent::View(content.into()));
        self
    }

    /// Adds an action button.
    pub fn action(self, action: ToastAction) -> Self {
        self.actions(std::iter::once(action))
    }

    /// Adds several action buttons.
    pub fn actions(mut self, actions: impl IntoIterator<Item = ToastAction>) -> Self {
        match &mut self.actions {
            ToastActions::Buttons(buttons) => buttons.extend(actions),
            ToastActions::View(_) => {
                self.actions = ToastActions::Buttons(actions.into_iter().collect());
            }
        }
        self
    }

    pub fn actions_view(mut self, actions: impl Into<AnyView>) -> Self {
        self.actions = ToastActions::View(actions.into());
        self
    }

    /// Overrides the auto-hide timeout. Leaving a hovered toast restarts the full delay.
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

    /// Runs after the close button, a dismissing action, or the auto-hide timeout closes the toast.
    pub fn on_close(mut self, callback: impl Fn(&mut App) + 'static) -> Self {
        self.on_close = Some(Rc::new(callback));
        self
    }

    /// Shows a progress bar that drains over the auto-hide timeout (extension).
    pub fn progress(mut self, progress: bool) -> Self {
        self.progress = progress;
        self
    }

    /// Overrides the theme icon; `None` hides the icon (Gravity `renderIcon`).
    pub fn icon(mut self, icon: Option<IconName>) -> Self {
        self.icon = ToastIcon::BuiltIn(icon);
        self
    }

    pub fn icon_view(mut self, icon: impl Into<AnyView>) -> Self {
        self.icon = ToastIcon::View(icon.into());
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
    instance: u64,
    motion: ToastMotion,
    hovered: bool,
    expires_at: Option<Instant>,
    timer: Option<Task<()>>,
}

impl ActiveToast {
    fn is_open(&self) -> bool {
        !matches!(self.motion, ToastMotion::Leaving(_))
    }

    fn mount(&mut self, now: Instant, cx: &mut Context<ToasterHost>) {
        if matches!(self.motion, ToastMotion::Queued) {
            self.motion = ToastMotion::Entering(now);
            self.start_timer(cx);
        }
    }

    fn start_timer(&mut self, cx: &mut Context<ToasterHost>) {
        self.expires_at = None;
        self.timer = None;
        if let Some(after) = self
            .toast
            .auto_hide
            .filter(|_| !self.hovered && !matches!(self.motion, ToastMotion::Queued))
        {
            let instance = self.instance;
            self.expires_at = cx.background_executor().now().checked_add(after);
            let timer = cx.background_executor().timer(after);
            self.timer = Some(cx.spawn(async move |host, cx| {
                timer.await;
                host.update(cx, |host, cx| host.dismiss(instance, cx)).ok();
            }));
        }
    }

    fn leave(&mut self, cx: &mut Context<ToasterHost>) -> bool {
        if matches!(self.motion, ToastMotion::Queued) {
            return false;
        }
        self.motion = ToastMotion::Leaving(cx.background_executor().now());
        let instance = self.instance;
        let timer = cx.background_executor().timer(TOAST_TRANSITION);
        self.timer = Some(cx.spawn(async move |host, cx| {
            timer.await;
            host.update(cx, |host, cx| {
                host.toasts.retain(|entry| entry.instance != instance);
                cx.notify();
            })
            .ok();
        }));
        true
    }

    fn progress(&self, now: Instant) -> f32 {
        let now = match self.motion {
            ToastMotion::Leaving(start) => start,
            _ => now,
        };
        match (self.expires_at, self.toast.auto_hide) {
            (Some(end), Some(timeout)) if !timeout.is_zero() => {
                end.saturating_duration_since(now).as_secs_f32() / timeout.as_secs_f32()
            }
            (Some(_), Some(_)) => 0.0,
            _ => 1.0,
        }
    }
}

/// A view with its own toast queue. Use [`Toaster::init`] for the global host.
pub struct ToasterHost {
    toasts: Vec<ActiveToast>,
    next_instance: u64,
    stack_offset: Rc<Cell<Pixels>>,
    mouse_outside: bool,
    mobile: Option<bool>,
    rtl: Option<bool>,
    reduced_motion: Option<bool>,
}

impl fmt::Debug for ToasterHost {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("ToasterHost")
            .field("toasts", &self.len())
            .finish()
    }
}

impl ToasterHost {
    /// Creates an empty host. Prefer [`Toaster::init`], which also installs the GPUI global.
    pub fn new(_cx: &mut App) -> Self {
        Self {
            toasts: Vec::new(),
            next_instance: 0,
            stack_offset: Rc::default(),
            mouse_outside: false,
            mobile: None,
            rtl: None,
            reduced_motion: None,
        }
    }

    /// The number of active toasts, excluding those animating out.
    pub fn len(&self) -> usize {
        self.toasts.iter().filter(|entry| entry.is_open()).count()
    }

    /// Whether there are no toasts.
    pub fn is_empty(&self) -> bool {
        !self.toasts.iter().any(ActiveToast::is_open)
    }

    /// Overrides the inherited mobile setting for toast placement and motion.
    pub fn set_mobile(&mut self, mobile: bool, cx: &mut Context<Self>) {
        if self.mobile != Some(mobile) {
            self.mobile = Some(mobile);
            cx.notify();
        }
    }

    /// Overrides the inherited inline direction for toast layout and desktop motion.
    pub fn set_rtl(&mut self, rtl: bool, cx: &mut Context<Self>) {
        if self.rtl != Some(rtl) {
            self.rtl = Some(rtl);
            cx.notify();
        }
    }

    /// Overrides the app preference with fade-only or full motion for this toaster.
    pub fn set_reduced_motion(&mut self, reduced_motion: bool, cx: &mut Context<Self>) {
        if self.reduced_motion != Some(reduced_motion) {
            self.reduced_motion = Some(reduced_motion);
            cx.notify();
        }
    }

    /// Uses the app's motion preference for this toaster.
    pub fn follow_motion_preference(&mut self, cx: &mut Context<Self>) {
        if self.reduced_motion.take().is_some() {
            cx.notify();
        }
    }

    /// Queues a toast or replaces an active toast with the same ID.
    pub fn push(&mut self, toast: Toast, cx: &mut Context<Self>) -> ToastId {
        let id = toast.id.clone();
        self.remove(&id, cx);
        self.stack_offset.set(Pixels::ZERO);
        self.toasts.push(ActiveToast {
            toast,
            instance: self.next_instance,
            motion: ToastMotion::Queued,
            hovered: false,
            expires_at: None,
            timer: None,
        });
        self.next_instance += 1;
        cx.notify();
        id
    }

    /// Updates an active toast in place.
    pub fn update(
        &mut self,
        id: &ToastId,
        update: impl FnOnce(Toast) -> Toast,
        cx: &mut Context<Self>,
    ) {
        if let Some(entry) = self.find_open_mut(id) {
            let timeout = entry.toast.auto_hide;
            let callback = entry.toast.on_close.clone();
            let mut toast = update(entry.toast.clone());
            toast.id = id.clone();
            let close_changed = match (&callback, &toast.on_close) {
                (Some(old), Some(new)) => !Rc::ptr_eq(old, new),
                (None, None) => false,
                _ => true,
            };
            entry.toast = toast;
            if timeout != entry.toast.auto_hide || close_changed {
                entry.start_timer(cx);
            }
            cx.notify();
        }
    }

    fn find_open_mut(&mut self, id: &ToastId) -> Option<&mut ActiveToast> {
        self.toasts
            .iter_mut()
            .find(|entry| entry.is_open() && &entry.toast.id == id)
    }

    fn set_hovered(&mut self, instance: Option<u64>, mouse_outside: bool, cx: &mut Context<Self>) {
        self.mouse_outside = mouse_outside;
        let mut changed = false;
        for entry in self.toasts.iter_mut().filter(|entry| entry.is_open()) {
            let hovered = instance == Some(entry.instance);
            if entry.hovered != hovered {
                entry.hovered = hovered;
                entry.start_timer(cx);
                changed = true;
            }
        }
        if changed {
            cx.notify();
        }
    }

    fn dismiss(&mut self, instance: u64, cx: &mut Context<Self>) {
        if let Some(index) = self
            .toasts
            .iter()
            .position(|entry| entry.is_open() && entry.instance == instance)
        {
            let callback = self.toasts[index].toast.on_close.clone();
            self.leave_at(index, cx);
            cx.notify();
            if let Some(callback) = callback {
                cx.defer(move |cx| callback(cx));
            }
        }
    }

    fn remove(&mut self, id: &ToastId, cx: &mut Context<Self>) {
        if let Some(index) = self
            .toasts
            .iter()
            .position(|entry| entry.is_open() && &entry.toast.id == id)
        {
            self.leave_at(index, cx);
            cx.notify();
        }
    }

    fn leave_at(&mut self, index: usize, cx: &mut Context<Self>) {
        if !self.toasts[index].leave(cx) {
            self.toasts.remove(index);
        }
    }

    /// Removes every toast from this host.
    pub fn clear(&mut self, cx: &mut Context<Self>) {
        if !self.is_empty() {
            self.toasts
                .retain_mut(|entry| !entry.is_open() || entry.leave(cx));
            cx.notify();
        }
    }

    /// Whether this host has an active toast with the given ID.
    pub fn has(&self, id: &ToastId) -> bool {
        self.toasts
            .iter()
            .any(|entry| entry.is_open() && &entry.toast.id == id)
    }

    fn render_toast(
        entry: &ActiveToast,
        host: Entity<Self>,
        width: Pixels,
        max_height: Pixels,
        opacity: f32,
        rtl: bool,
        now: Instant,
        progress_frame: Option<Rc<Cell<bool>>>,
        cx: &App,
    ) -> AnyElement {
        let toast = &entry.toast;
        let instance = entry.instance;
        let open = entry.is_open();
        let theme = cx.theme();
        let background = toast.theme.background(cx);
        let built_in_icon = |name: IconName| Icon::new(name).size(px(20.0)).into_any_element();
        let icon = match &toast.icon {
            ToastIcon::Theme => toast.theme.default_icon().map(built_in_icon),
            ToastIcon::BuiltIn(icon) => icon.map(built_in_icon),
            ToastIcon::View(view) => Some(view.clone().into_any_element()),
        };
        let align = if rtl {
            TextAlign::Right
        } else {
            TextAlign::Left
        };

        let mut root = div()
            .id(ElementId::NamedInteger("toast".into(), instance))
            .relative()
            .flex()
            .debug_selector(move || format!("toast-surface-{instance}"))
            .w(width)
            .rounded(toast.style.corner_radius.unwrap_or(px(8.0)))
            .when_some(toast.style.border, |toast, (width, color)| {
                toast.border(width).border_color(color)
            })
            .opacity(opacity)
            .bg(background)
            .shadow(theme.shadows.toast.clone())
            .block_mouse_except_scroll()
            .text_variant(TextVariant::Body2, theme)
            .line_height(TextVariant::Body1.metrics(theme).line_height)
            .text_color(theme.color.text_primary)
            .text_align(align);

        let mut body = div()
            .relative()
            .flex()
            .flex_row()
            .flex_none()
            .w_full()
            .when(rtl, |body| body.flex_row_reverse())
            .p(theme.toaster.item_padding);
        if let Some(icon) = icon {
            body = body.child(
                h_flex()
                    .flex_shrink_0()
                    .items_start()
                    .when(rtl, |icon| icon.pl(px(8.0)))
                    .when(!rtl, |icon| icon.pr(px(8.0)))
                    .pt(px(2.0))
                    .text_color(toast.theme.icon_color(cx))
                    .child(icon),
            );
        }

        let mut container = div()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .min_h(TextVariant::Body2.metrics(theme).line_height);

        let has_title = !toast.title.is_empty();
        if has_title {
            container = container.child(
                div()
                    .when(rtl, |title| title.pl(px(32.0)))
                    .when(!rtl, |title| title.pr(px(32.0)))
                    .child(
                        Text::new(toast.title.clone())
                            .variant(TextVariant::Subheader3)
                            .word_break(TextWordBreak::BreakWord)
                            .align(align),
                    ),
            );
        }

        if toast.closable {
            let host = host.clone();
            body = body.child(
                div()
                    .absolute()
                    .debug_selector(move || format!("toast-close-area-{instance}"))
                    .top(px(16.0))
                    .when(rtl, |button| button.left(px(16.0)))
                    .when(!rtl, |button| button.right(px(16.0)))
                    .capture_any_mouse_down(|_, window, _| window.prevent_default())
                    .child(
                        Button::icon("toast-close", IconName::Xmark)
                            .accessibility_label("Close")
                            .view(ButtonView::Flat)
                            .size(ButtonSize::S)
                            .focusable(open)
                            .on_click(move |_, _window, cx| {
                                host.update(cx, |host, cx| host.dismiss(instance, cx));
                            }),
                    ),
            );
        }

        let content = match &toast.content {
            Some(ToastContent::Text(text)) if !text.is_empty() => Some(
                selectable_wrapped_text(
                    "toast-description",
                    text.clone(),
                    TextWordBreak::BreakWord,
                )
                .into_any_element(),
            ),
            Some(ToastContent::View(view)) => Some(view.clone().into_any_element()),
            _ => None,
        };
        if let Some(content) = content {
            container = container.child(
                div()
                    .when(!has_title && rtl, |this| this.pl(px(32.0)))
                    .when(!has_title && !rtl, |this| this.pr(px(32.0)))
                    .when(has_title, |this| this.mt(px(8.0)))
                    .child(content),
            );
        }

        let actions = match &toast.actions {
            ToastActions::View(view) => vec![view.clone().into_any_element()],
            ToastActions::Buttons(buttons) => buttons
                .iter()
                .enumerate()
                .map(|(index, action)| {
                    let on_click = action.on_click.clone();
                    let remove_after_click = action.remove_after_click;
                    let host = host.clone();
                    let button = Button::new(format!("toast-action-{index}"))
                        .label(action.label.clone())
                        .view(action.view)
                        .size(ButtonSize::L)
                        .max_width_full()
                        .focusable(open)
                        .on_click(move |_, window, cx| {
                            if !host
                                .read(cx)
                                .toasts
                                .iter()
                                .any(|entry| entry.instance == instance && entry.is_open())
                            {
                                return;
                            }
                            (on_click)(window, cx);
                            if remove_after_click {
                                host.update(cx, |host, cx| host.dismiss(instance, cx));
                            }
                        });
                    if remove_after_click {
                        div()
                            .max_w_full()
                            .capture_any_mouse_down(|_, window, _| window.prevent_default())
                            .child(button)
                            .into_any_element()
                    } else {
                        button.into_any_element()
                    }
                })
                .collect(),
        };
        if !actions.is_empty() {
            container = container.child(
                div()
                    .flex()
                    .debug_selector(move || format!("toast-actions-{instance}"))
                    .mt(px(12.0))
                    .flex_wrap()
                    .gap(px(8.0))
                    .when(rtl, |row| row.flex_row_reverse())
                    .children(actions),
            );
        }

        let border = toast.style.border.map_or(Pixels::ZERO, |(width, _)| width);
        root = root.child(
            crate::ScrollContainer::new(format!("toast-body-{instance}"))
                .max_height((max_height - border * 2.).max(Pixels::ZERO))
                .child(body.child(container)),
        );

        if toast.progress && toast.auto_hide.is_some() {
            root = root.child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(2.0))
                    .bg(theme.color.base_generic)
                    .when(rtl, |bar| bar.flex().justify_end())
                    .when_some(progress_frame, |bar, frame_requested| {
                        bar.child(
                            canvas(
                                move |bounds, window, _| {
                                    if bounds.size.width > Pixels::ZERO
                                        && bounds.intersects(&window.content_mask().bounds)
                                        && !frame_requested.replace(true)
                                    {
                                        window.request_animation_frame();
                                    }
                                },
                                |_, (), _, _| {},
                            )
                            .absolute()
                            .inset_0(),
                        )
                    })
                    .child(
                        div()
                            .debug_selector(move || format!("toast-progress-{instance}"))
                            .w(width * entry.progress(now))
                            .h(px(2.0))
                            .rounded(px(1.0))
                            .bg(toast.theme.icon_color(cx)),
                    ),
            );
        }

        root.into_any_element()
    }
}

enum ToastMotion {
    Queued,
    Entering(Instant),
    Settled,
    Leaving(Instant),
}

impl ToastMotion {
    fn sample(&self, now: Instant, reduced_motion: bool) -> (ToastFrame, bool) {
        let (start, leaving) = match self {
            Self::Queued => return (ToastFrame::hidden(), false),
            Self::Entering(start) => (*start, false),
            Self::Settled => return (ToastFrame::settled(), false),
            Self::Leaving(start) => (*start, true),
        };
        let time = (now.saturating_duration_since(start).as_secs_f32()
            / TOAST_TRANSITION.as_secs_f32())
        .min(1.0);
        let visible = if leaving { 1.0 - time } else { time };
        let ease = |value| OverlayEasing::EaseOut.at(value);
        let frame = if reduced_motion {
            ToastFrame {
                reveal: 1.0,
                opacity: ease(visible),
                offset: 0.0,
            }
        } else {
            let opacity = ease((visible * 2.0 - 1.0).max(0.0));
            ToastFrame {
                reveal: ease((visible * 2.0).min(1.0)),
                opacity,
                offset: 1.0 - opacity,
            }
        };
        (frame, time < 1.0)
    }
}

struct ToastFrame {
    reveal: f32,
    opacity: f32,
    offset: f32,
}

impl ToastFrame {
    const fn hidden() -> Self {
        Self {
            reveal: 0.0,
            opacity: 0.0,
            offset: 1.0,
        }
    }

    const fn settled() -> Self {
        Self {
            reveal: 1.0,
            opacity: 1.0,
            offset: 0.0,
        }
    }
}

struct ToastStack {
    offset: Rc<Cell<Pixels>>,
    max_offset: Pixels,
    rows: Vec<(Option<u64>, AnyElement, ToastFrame)>,
    gap: Pixels,
    mobile: bool,
    rtl: bool,
    host: WeakEntity<ToasterHost>,
    hovered: Option<u64>,
    mouse_outside: bool,
}

fn hovered_toast(areas: &[(u64, LayerArea)], position: Point<Pixels>) -> Option<u64> {
    areas
        .iter()
        .rev()
        .find_map(|(instance, area)| area.contains(position).then_some(*instance))
}

impl Element for ToastStack {
    type RequestLayoutState = ();
    type PrepaintState = Vec<(Option<u64>, InlineLayer)>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static std::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut App,
    ) -> (LayoutId, ()) {
        (window.request_layout(Style::default(), [], cx), ())
    }

    fn prepaint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        window: &mut Window,
        cx: &mut App,
    ) -> Self::PrepaintState {
        let viewport = window.viewport_size();
        let available = size(
            AvailableSpace::Definite(viewport.width),
            AvailableSpace::MaxContent,
        );
        let sizes: Vec<_> = self
            .rows
            .iter_mut()
            .map(|(_, element, frame)| {
                let size = element.layout_as_root(available, window, cx);
                let height = (size.height + self.gap) * frame.reveal;
                (size, height)
            })
            .collect();
        let from_left = self.rtl && !self.mobile;
        let mut y = sizes
            .iter()
            .fold(viewport.height, |y, (_, height)| y - *height);
        self.max_offset = (TOASTER_EDGE_OFFSET - y).max(Pixels::ZERO);
        self.offset.set(self.offset.get().min(self.max_offset));
        y += self.offset.get();
        let previous_reveal = window.take_autoscroll();
        let layers = std::mem::take(&mut self.rows)
            .into_iter()
            .zip(sizes)
            .filter_map(|((instance, element, frame), (size, height))| {
                let x = if self.mobile {
                    (viewport.width - size.width) / 2.0
                } else if from_left {
                    TOASTER_EDGE_OFFSET
                } else {
                    viewport.width - size.width - TOASTER_EDGE_OFFSET
                };
                let offset = TOASTER_EDGE_OFFSET * frame.offset;
                let origin = if self.mobile {
                    point(x, y + offset)
                } else if from_left {
                    point(x - offset, y)
                } else {
                    point(x + offset, y)
                };
                y += height;
                (frame.opacity > 0.0).then(|| {
                    let layer = InlineLayer::prepaint(
                        element,
                        Bounds::new(origin, size),
                        origin,
                        None,
                        window,
                        cx,
                    );
                    (instance, layer)
                })
            })
            .collect();
        if let Some(target) = window.take_autoscroll() {
            let delta = super::scroll_container::reveal_axis(
                target.top(),
                target.bottom(),
                TOASTER_EDGE_OFFSET,
                viewport.height - self.gap,
            );
            let next = (self.offset.get() + delta).clamp(Pixels::ZERO, self.max_offset);
            if self.offset.replace(next) != next {
                window.request_animation_frame();
            }
        }
        if let Some(target) = previous_reveal {
            window.request_autoscroll(target);
        }
        layers
    }

    fn paint(
        &mut self,
        _: Option<&GlobalElementId>,
        _: Option<&InspectorElementId>,
        _: Bounds<Pixels>,
        _: &mut (),
        layers: &mut Self::PrepaintState,
        window: &mut Window,
        cx: &mut App,
    ) {
        let areas: Vec<_> = layers
            .iter()
            .filter_map(|(instance, layer)| instance.map(|instance| (instance, layer.area())))
            .collect();
        if self.max_offset > Pixels::ZERO {
            let offset = self.offset.clone();
            let max = self.max_offset;
            let targets = areas.clone();
            let gap = self.gap;
            window.on_mouse_event(move |event: &gpui::ScrollEvent, phase, window, cx| {
                if phase != DispatchPhase::Bubble {
                    return;
                }
                let position = event.position;
                let between = point(Pixels::ZERO, gap);
                if hovered_toast(&targets, position).is_none()
                    && (hovered_toast(&targets, position - between).is_none()
                        || hovered_toast(&targets, position + between).is_none())
                {
                    return;
                }
                let delta = event.delta.pixel_delta(window.line_height());
                if delta.y.abs() <= delta.x.abs() {
                    return;
                }
                let next = (offset.get() + delta.y).clamp(Pixels::ZERO, max);
                if offset.replace(next) != next {
                    window.refresh();
                    cx.stop_propagation();
                }
            });
        }
        if !self.mouse_outside {
            let hovered = hovered_toast(&areas, window.mouse_position());
            if self.hovered != hovered {
                let host = self.host.clone();
                cx.defer(move |cx| {
                    let _ = host.update(cx, |host, cx| {
                        if !host.mouse_outside {
                            host.set_hovered(hovered, false, cx);
                        }
                    });
                });
            }
        }
        let host = self.host.clone();
        window.on_mouse_event(move |event: &MouseMoveEvent, phase, _, cx| {
            if phase == DispatchPhase::Capture {
                let hovered = hovered_toast(&areas, event.position);
                let _ = host.update(cx, |host, cx| host.set_hovered(hovered, false, cx));
            }
        });
        let host = self.host.clone();
        window.on_mouse_event(move |_: &MouseExitEvent, phase, _, cx| {
            if phase == DispatchPhase::Capture {
                let _ = host.update(cx, |host, cx| host.set_hovered(None, true, cx));
            }
        });
        for (_, layer) in layers {
            layer.paint(window, cx);
        }
    }
}

impl Render for ToasterHost {
    fn render(&mut self, window: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
        let rtl = self
            .rtl
            .unwrap_or_else(|| crate::theme::direction(cx).is_rtl());
        let mobile = self.mobile.unwrap_or_else(|| crate::theme::is_mobile(cx));
        let viewport = window.viewport_size();
        let available_width = (viewport.width - TOASTER_EDGE_OFFSET * 2.0).max(Pixels::ZERO);
        let style = &cx.theme().toaster;
        let gap = style.item_gap;
        let width = style.width.map_or(
            if mobile {
                available_width
            } else {
                TOASTER_WIDTH
            },
            |width| width.resolve(viewport, viewport.width),
        );
        let now = cx.background_executor().now();
        let host = cx.entity();
        let mut needs_frame = false;
        let mut progress_frame_requested = None;
        let mut rows = Vec::with_capacity(self.toasts.len());
        let reduced_motion = self
            .reduced_motion
            .unwrap_or_else(|| cx.reduce_motion() || crate::prefers_reduced_motion(cx));
        for entry in &mut self.toasts {
            entry.mount(now, cx);
            let (frame, transitioning) = entry.motion.sample(now, reduced_motion);
            if !transitioning && entry.is_open() {
                entry.motion = ToastMotion::Settled;
            }
            needs_frame |= transitioning;
            let width = if mobile {
                width
            } else {
                entry.toast.style.width.unwrap_or(width)
            }
            .clamp(Pixels::ZERO, available_width);
            let progress_frame =
                (entry.is_open() && entry.toast.progress && entry.expires_at.is_some())
                    .then(|| Rc::clone(progress_frame_requested.get_or_insert_with(Rc::default)));
            let element = Self::render_toast(
                entry,
                host.clone(),
                width,
                (viewport.height - gap - TOASTER_EDGE_OFFSET).max(Pixels::ZERO),
                frame.opacity,
                rtl,
                now,
                progress_frame,
                cx,
            );
            rows.push((entry.is_open().then_some(entry.instance), element, frame));
        }
        if needs_frame {
            window.request_animation_frame();
        }

        let stack = ToastStack {
            offset: self.stack_offset.clone(),
            max_offset: Pixels::ZERO,
            rows,
            gap,
            mobile,
            rtl,
            host: host.downgrade(),
            hovered: self
                .toasts
                .iter()
                .find(|entry| entry.is_open() && entry.hovered)
                .map(|entry| entry.instance),
            mouse_outside: self.mouse_outside,
        };
        window_layer(
            format!("toaster-layer-{}", cx.entity_id()),
            layer::TOASTER,
            None,
            stack,
        )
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
        let host = Self::host(cx);
        host.update(cx, |host, cx| host.push(toast, cx))
    }

    /// Updates an active toast in place. An unknown id leaves the stack unchanged.
    pub fn update(cx: &mut App, id: &ToastId, update: impl FnOnce(Toast) -> Toast) {
        let host = Self::host(cx);
        host.update(cx, |host, cx| host.update(id, update, cx));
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

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn toast_stack_scroll_reveals_old_notifications(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let (host, cx) = cx.add_window_view(|_, cx| ToasterHost::new(cx));
        cx.simulate_resize(size(px(400.), px(200.)));
        host.update(cx, |host, cx| {
            for index in 0..6 {
                host.push(Toast::normal(format!("Message {index}")).no_auto_hide(), cx);
            }
        });
        cx.run_until_parked();
        cx.executor().advance_clock(TOAST_TRANSITION);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let first = |cx: &mut gpui::VisualTestContext| cx.debug_bounds("toast-surface-0").unwrap();
        let last = |cx: &mut gpui::VisualTestContext| cx.debug_bounds("toast-surface-5").unwrap();
        let wheel = |cx: &mut gpui::VisualTestContext, position, delta| {
            cx.simulate_mouse_move(position, None, Default::default());
            cx.simulate_event(gpui::ScrollEvent {
                position,
                delta: gpui::ScrollDelta::Pixels(point(px(0.), px(delta))),
                ..Default::default()
            });
            cx.run_until_parked();
        };
        let initial = first(cx);
        assert!(initial.top() < Pixels::ZERO);
        wheel(cx, point(px(2.), px(100.)), 1000.);
        assert_eq!(first(cx), initial);
        let bottom = last(cx).center();
        let previous = cx.debug_bounds("toast-surface-4").unwrap();
        let gap = (previous.bottom() + last(cx).top()) / 2.;
        wheel(cx, point(bottom.x, gap), 5.);
        assert_eq!(first(cx).top(), initial.top() + px(5.));
        wheel(cx, bottom, 1000.);
        assert_eq!(first(cx).top(), TOASTER_EDGE_OFFSET);
        let top = first(cx).center();
        wheel(cx, top, -1000.);
        assert_eq!(first(cx), initial);
        cx.update(|window, cx| {
            window.activate_window();
            window.focus_next(cx);
        });
        cx.run_until_parked();
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let close = cx.debug_bounds("toast-close-area-0").unwrap();
        assert!(close.top() >= TOASTER_EDGE_OFFSET, "{close:?}");
        cx.simulate_resize(size(px(400.), px(600.)));
        cx.run_until_parked();
        assert!(first(cx).top() > Pixels::ZERO);
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn toast_scroll_reaches_actions_and_close_in_short_windows(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        let (host, cx) = cx.add_window_view(|_, cx| ToasterHost::new(cx));
        cx.simulate_resize(size(px(200.), px(260.)));
        let id = host.update(cx, |host, cx| {
            host.push(
                Toast::danger("A long notification title")
                    .description("A message with many words. ".repeat(6))
                    .actions([
                        ToastAction::new("Retry", |_, _| {}),
                        ToastAction::new("Cancel", |_, _| {}),
                    ])
                    .no_auto_hide(),
                cx,
            )
        });
        cx.run_until_parked();
        cx.executor().advance_clock(TOAST_TRANSITION);
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        let bounds = cx.debug_bounds("toast-surface-0").unwrap();
        let close = cx.debug_bounds("toast-close-area-0").unwrap();
        assert!(
            bounds.top() >= px(10.) && bounds.bottom() <= px(250.),
            "{bounds:?}"
        );
        assert!(bounds.contains(&close.center()));
        let scroll = |cx: &mut gpui::VisualTestContext, delta| {
            cx.simulate_mouse_move(bounds.center(), None, Default::default());
            cx.simulate_event(gpui::ScrollEvent {
                position: bounds.center(),
                delta: gpui::ScrollDelta::Pixels(point(px(0.), px(delta))),
                ..Default::default()
            });
            cx.run_until_parked();
        };
        scroll(cx, -1000.);
        let actions = cx.debug_bounds("toast-actions-0").unwrap();
        assert!(
            actions.top() >= bounds.top() && actions.bottom() <= bounds.bottom(),
            "{actions:?} {bounds:?}"
        );
        scroll(cx, 1000.);
        assert_eq!(cx.debug_bounds("toast-close-area-0"), Some(close));
        cx.simulate_click(close.center(), Default::default());
        cx.run_until_parked();
        cx.update(|_, cx| assert!(!host.read(cx).has(&id)));
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn toast_hover_restarts_the_visible_countdown(cx: &mut gpui::TestAppContext) {
        cx.update(crate::init);
        cx.update(|cx| crate::set_motion_preference(cx, crate::MotionPreference::Full));
        let closed = Rc::new(Cell::new(0));
        let (host, cx) = cx.add_window_view(|_, cx| ToasterHost::new(cx));
        cx.simulate_resize(size(px(600.), px(400.)));
        cx.simulate_mouse_move(point(px(5.), px(5.)), None, Default::default());
        let calls = closed.clone();
        host.update(cx, |host, cx| {
            host.push(
                Toast::normal("Saved")
                    .auto_hide(Duration::from_secs(2))
                    .progress(true)
                    .on_close(move |_| calls.set(calls.get() + 1)),
                cx,
            );
        });
        let tick = |cx: &mut gpui::VisualTestContext, ms| {
            cx.executor().advance_clock(Duration::from_millis(ms));
            cx.update(|window, _| window.refresh());
            cx.run_until_parked();
            cx.debug_bounds("toast-progress-0")
        };
        assert!(tick(cx, 0).is_none());
        let half = tick(cx, 1000).unwrap();
        cx.simulate_mouse_move(half.center(), None, Default::default());
        let full = tick(cx, 0).unwrap();
        assert_eq!(full.size.width, half.size.width * 2.);
        assert_eq!(tick(cx, 3000), Some(full));
        cx.simulate_mouse_move(point(px(5.), px(5.)), None, Default::default());
        tick(cx, 0);
        assert_eq!(tick(cx, 1000), Some(half));
        tick(cx, 999);
        assert_eq!(closed.get(), 0);
        assert_eq!(tick(cx, 1).unwrap().size.width, px(0.));
        assert_eq!(closed.get(), 1);
        tick(cx, 600);
        cx.update(|_, cx| assert!(host.read(cx).toasts.is_empty()));
    }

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

    #[test]
    fn toast_reserves_space_before_fading_in_and_reclaims_it_after_fading_out() {
        let start = Instant::now();
        let at = |ms| start + Duration::from_millis(ms);
        let enter = ToastMotion::Entering(start);
        let exit = ToastMotion::Leaving(start);

        let (opening, _) = enter.sample(at(150), false);
        assert!((opening.reveal - 0.68464).abs() < 0.001);
        assert_eq!(opening.opacity, 0.0);
        let (middle, _) = enter.sample(at(300), false);
        assert_eq!(
            (middle.reveal, middle.opacity, middle.offset),
            (1.0, 0.0, 1.0)
        );
        let (closing, _) = exit.sample(at(150), false);
        assert_eq!(closing.reveal, 1.0);
        assert!((closing.opacity - 0.68464).abs() < 0.001);
        let (closed, transitioning) = exit.sample(at(600), false);
        assert_eq!((closed.reveal, closed.opacity), (0.0, 0.0));
        assert!(!transitioning);

        let (reduced, _) = enter.sample(at(150), true);
        assert_eq!((reduced.reveal, reduced.offset), (1.0, 0.0));
        assert!((reduced.opacity - 0.378138).abs() < 0.001);
    }
}
