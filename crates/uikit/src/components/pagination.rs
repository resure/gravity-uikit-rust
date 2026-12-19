//! Gravity [`Pagination`] — page navigation with first/previous/next buttons and a page
//! numeration with ellipses.
//!
//! Ported from `@gravity-ui/uikit` v8.3.0 (`Pagination/Pagination.tsx`,
//! `Pagination/utils.ts`, `Pagination/hooks/usePagination.ts`, `Pagination/components/*`,
//! `Pagination.scss` and the `PaginationEllipsis`/`PaginationPageOf` styles). The numeration is the
//! same `getDesktopNumerationList` algorithm as the web version, the buttons are Gravity
//! [`Button`]s (so they inherit its views, sizes, focus ring and loading/hover colours) and the
//! selected page uses `view="normal" selected` (selection background) while the other pages are
//! `flat`, exactly like `PaginationPage.tsx`.
//!
//! # Deviations from the web component
//!
//! * Unknown totals are opt-in with [`Pagination::total_unknown`]. The default remains one
//!   page until an explicit total is supplied.
//! * Use [`Pagination::on_update`] for native navigation. Router links (`pageComponent` and
//!   `getPageProps`) are specific to the web component.
//! * [`Pagination::mobile`] overrides Gravity's scoped mobile setting.

use std::rc::Rc;

use gpui::{
    AnyElement, App, IntoElement, ParentElement, Pixels, RenderOnce, SharedString, Styled, Window,
    div, prelude::FluentBuilder, px,
};

use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::components::select::{Select, SelectOption, SelectSize, SelectView};
use crate::components::text_input::{TextInput, TextInputState, TextInputView};
use crate::components::tooltip::Tooltip;
use crate::icons::{Icon, IconName};
use crate::styling::h_flex;
use crate::theme::{ActiveTheme, Theme, direction, is_mobile, spacing};
use crate::typography::{Text, TextStyled as _, TextVariant};

/// Size of a [`Pagination`], mirroring Gravity's `size` prop (`s`/`m`/`l`/`xl`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PaginationSize {
    /// `s` — 24px controls.
    S,
    /// `m` — 28px controls. The default.
    #[default]
    M,
    /// `l` — 36px controls.
    L,
    /// `xl` — 44px controls.
    Xl,
}

impl PaginationSize {
    /// All sizes, in Gravity's order.
    pub const ALL: [PaginationSize; 4] = [Self::S, Self::M, Self::L, Self::Xl];

    /// The Gravity CSS name, e.g. `"m"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::S => "s",
            Self::M => "m",
            Self::L => "l",
            Self::Xl => "xl",
        }
    }

    /// The matching Gravity [`ButtonSize`].
    pub const fn button_size(self) -> ButtonSize {
        match self {
            Self::S => ButtonSize::S,
            Self::M => ButtonSize::M,
            Self::L => ButtonSize::L,
            Self::Xl => ButtonSize::Xl,
        }
    }

    /// Bottom padding of the `...` item (`PaginationEllipsis.scss`).
    pub fn ellipsis_padding_bottom(self) -> Pixels {
        match self {
            Self::S => px(3.0),
            Self::M => px(5.0),
            Self::L => px(9.0),
            Self::Xl => px(11.0),
        }
    }

    fn select_size(self) -> SelectSize {
        match self {
            Self::S => SelectSize::S,
            Self::M => SelectSize::M,
            Self::L => SelectSize::L,
            Self::Xl => SelectSize::Xl,
        }
    }

    fn input_width(self) -> Pixels {
        match self {
            Self::S => px(70.0),
            Self::M => px(80.0),
            Self::L => px(90.0),
            Self::Xl => px(100.0),
        }
    }

    fn simple_page_padding(self) -> Pixels {
        match self {
            Self::S => spacing::X2,
            Self::M => px(13.0),
            Self::L => px(18.0),
            Self::Xl => px(21.0),
        }
    }
}

/// Appearance of the pagination controls, mirroring Gravity's `view` prop.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum PaginationView {
    /// Outlined buttons (`view="outlined"`, `Pagination.tsx`'s default).
    #[default]
    Outlined,
    /// Flat (background-less) buttons (`view="clear"`, mapped to the `flat` button view).
    Clear,
}

impl PaginationView {
    /// The Gravity CSS name, e.g. `"clear"`.
    pub const fn name(self) -> &'static str {
        match self {
            Self::Outlined => "outlined",
            Self::Clear => "clear",
        }
    }

    fn select_view(self) -> SelectView {
        match self {
            Self::Outlined => SelectView::Normal,
            Self::Clear => SelectView::Clear,
        }
    }

    fn button_view(self) -> ButtonView {
        match self {
            Self::Outlined => ButtonView::Outlined,
            Self::Clear => ButtonView::Flat,
        }
    }
}

/// One entry of the page numeration.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum NumerationEntry {
    Page(usize),
    Ellipsis,
}

/// Gravity's `getDesktopNumerationList` (`Pagination/utils.ts`).
fn numeration_list(page: usize, number_of_pages: usize) -> Vec<NumerationEntry> {
    let page = page.clamp(1, number_of_pages.max(1));
    let prev_page = page.saturating_sub(1).max(1);
    let mut right_page = page.saturating_add(1).min(number_of_pages);
    let mut list = vec![
        NumerationEntry::Page(prev_page),
        NumerationEntry::Page(page),
        NumerationEntry::Page(right_page),
    ];
    if page == 1 {
        right_page = right_page.saturating_add(1).min(number_of_pages);
        list.push(NumerationEntry::Page(right_page));
    }
    if number_of_pages.saturating_sub(right_page) >= 2 {
        list.push(NumerationEntry::Ellipsis);
    }
    if number_of_pages.saturating_sub(page) == 1 {
        list.insert(0, NumerationEntry::Page(page.saturating_sub(2).max(1)));
    }
    if page == number_of_pages {
        list.insert(0, NumerationEntry::Page(page.saturating_sub(2).max(1)));
        list.insert(0, NumerationEntry::Page(page.saturating_sub(3).max(1)));
    }
    list.push(NumerationEntry::Page(number_of_pages.max(1)));

    // `uniq` from es-toolkit: first occurrence wins.
    let mut unique = Vec::with_capacity(list.len());
    for entry in list {
        if !unique.contains(&entry) {
            unique.push(entry);
        }
    }
    unique
}

/// The number of pages for a `total` item count and `page_size` (`getNumberOfPages`).
fn number_of_pages(page_size: usize, total: usize) -> usize {
    let page_size = page_size.max(1);
    (total.saturating_sub(1)) / page_size + 1
}

fn valid_page_input(value: &str) -> bool {
    value.is_empty() || (!value.starts_with('0') && value.bytes().all(|byte| byte.is_ascii_digit()))
}

fn page_from_input(value: &str, pages: Option<usize>) -> Option<usize> {
    if value.is_empty() || !valid_page_input(value) {
        return None;
    }
    match (value.parse::<usize>(), pages) {
        (Ok(page), Some(limit)) => Some(page.min(limit)),
        (Ok(page), None) => Some(page),
        (Err(_), limit) => limit,
    }
}

fn page_after_resize(page: usize, page_size: usize, total: Option<usize>) -> usize {
    total.map_or(1, |total| page.min(number_of_pages(page_size, total)))
}

type UpdateHandler = Rc<dyn Fn(usize, usize, &mut Window, &mut App) + 'static>;

/// A Gravity pagination control.
///
/// ```no_run
/// # use gpui::prelude::*;
/// # use gravity_uikit::prelude::*;
/// # use gravity_uikit::Pagination;
/// # fn build() -> impl gpui::IntoElement {
/// Pagination::new("pages", 3)
///     .page_size(20)
///     .total(200)
///     .on_change(|page, _, _| println!("page {page}"))
/// # }
/// ```
#[derive(IntoElement)]
pub struct Pagination {
    id: SharedString,
    page: usize,
    page_size: usize,
    total: Option<usize>,
    size: Option<PaginationSize>,
    view: PaginationView,
    compact: bool,
    mobile: Option<bool>,
    show_pages: bool,
    show_input: bool,
    page_size_options: Option<Vec<usize>>,
    on_update: Option<UpdateHandler>,
}

impl Pagination {
    /// A pagination control for `page` (1-based) with `id` (used for the button element ids).
    pub fn new(id: impl Into<SharedString>, page: usize) -> Self {
        Self {
            id: id.into(),
            page,
            page_size: 1,
            total: Some(1),
            size: None,
            view: PaginationView::Outlined,
            compact: true,
            mobile: None,
            show_pages: true,
            show_input: false,
            page_size_options: None,
            on_update: None,
        }
    }

    /// Number of data items per page (Gravity's `pageSize`; default `1`).
    pub fn page_size(mut self, page_size: usize) -> Self {
        self.page_size = page_size.max(1);
        self
    }

    /// Total number of data items (Gravity's `total`). Defaults to one page.
    pub fn total(mut self, total: usize) -> Self {
        self.total = Some(total);
        self
    }

    /// Enable Gravity's unknown-total mode. Next remains available and the current page is text.
    pub fn total_unknown(mut self) -> Self {
        self.total = None;
        self
    }

    /// The control size. Gravity defaults to M on desktop and L on mobile.
    pub fn size(mut self, size: PaginationSize) -> Self {
        self.size = Some(size);
        self
    }

    /// The button appearance (default [`PaginationView::Outlined`]).
    pub fn view(mut self, view: PaginationView) -> Self {
        self.view = view;
        self
    }

    /// Hide the First/Previous/Next labels, leaving icon-only buttons (Gravity's `compact`,
    /// default `true`).
    pub fn compact(mut self, compact: bool) -> Self {
        self.compact = compact;
        self
    }

    /// Use Gravity's mobile layout with icon-only controls and a page count.
    pub fn mobile(mut self, mobile: bool) -> Self {
        self.mobile = Some(mobile);
        self
    }

    /// Show the page numeration (Gravity's `showPages`, default `true`).
    pub fn show_pages(mut self, show_pages: bool) -> Self {
        self.show_pages = show_pages;
        self
    }

    /// Show the "Page #" field and jump to the entered page on Enter or blur (Gravity `showInput`).
    /// Call [`crate::text_input::init`] to register the field's key bindings.
    pub fn show_input(mut self, show_input: bool) -> Self {
        self.show_input = show_input;
        self
    }

    /// Show the page size select with these values (Gravity `pageSizeOptions`).
    pub fn page_size_options(mut self, options: impl IntoIterator<Item = usize>) -> Self {
        self.page_size_options = Some(options.into_iter().filter(|size| *size > 0).collect());
        self
    }

    /// Report the requested page and page size (Gravity `onUpdate`).
    pub fn on_update(
        mut self,
        handler: impl Fn(usize, usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_update = Some(Rc::new(handler));
        self
    }

    /// Report the requested page. Use [`Self::on_update`] to receive page size changes as well.
    pub fn on_change(self, handler: impl Fn(&usize, &mut Window, &mut App) + 'static) -> Self {
        self.on_update(move |page, _, window, cx| handler(&page, window, cx))
    }

    fn control_size(&self, mobile: bool) -> PaginationSize {
        self.size.unwrap_or(if mobile {
            PaginationSize::L
        } else {
            PaginationSize::M
        })
    }

    fn nav_button(
        &self,
        suffix: &str,
        icon: IconName,
        label: &'static str,
        disabled: bool,
        target_page: usize,
        mobile: bool,
    ) -> AnyElement {
        let id = format!("{}-{suffix}", self.id);
        let compact = mobile || self.compact;
        let mut button = Button::new(id.clone())
            .accessibility_label(label)
            .start_icon(Icon::new(icon))
            .size(self.control_size(mobile).button_size())
            .view(self.view.button_view())
            .disabled(disabled);
        if !compact {
            button = button.label(label);
        }
        if !disabled && let Some(handler) = self.on_update.clone() {
            let page_size = self.page_size;
            button =
                button.on_click(move |_, window, cx| handler(target_page, page_size, window, cx));
        }
        if compact {
            Tooltip::new(label)
                .trigger(format!("{id}-tooltip"), button)
                .into_any_element()
        } else {
            button.into_any_element()
        }
    }

    fn page_button(&self, page: usize, is_current: bool, mobile: bool) -> Button {
        let mut button = Button::new(format!("{}-page-{page}", self.id))
            .label(page.to_string())
            .size(self.control_size(mobile).button_size())
            .view(if is_current {
                ButtonView::Normal
            } else {
                ButtonView::Flat
            })
            .selected(is_current);
        if let Some(handler) = self.on_update.clone() {
            let page_size = self.page_size;
            button = button.on_click(move |_, window, cx| handler(page, page_size, window, cx));
        }
        button
    }

    fn simple_page(&self, page: usize, mobile: bool) -> gpui::Div {
        let size = self.control_size(mobile);
        div()
            .h(size.select_size().height())
            .flex()
            .items_center()
            .px(size.simple_page_padding())
            .child(Text::new(page.to_string()))
    }

    fn separator(&self, text: &'static str, theme: &Theme, mobile: bool) -> gpui::Div {
        let size = self.control_size(mobile);
        div()
            .h(size.select_size().height())
            .flex()
            .items_end()
            .pb(size.ellipsis_padding_bottom())
            .text_variant(TextVariant::Body1, theme)
            .text_color(theme.color.text_secondary)
            .child(text)
    }

    fn page_input(
        &self,
        pages: Option<usize>,
        mobile: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> impl IntoElement {
        let id = SharedString::from(format!("{}-jump", self.id));
        let state = window.use_keyed_state(id.clone(), cx, |_, cx| TextInputState::empty(cx));
        let on_update = self.on_update.clone();
        let page_size = self.page_size;
        let size = self.control_size(mobile);

        auxiliary(
            TextInput::new(id, state)
                .accessibility_label("Go to page")
                .placeholder("Page #")
                .size(size.select_size().filter_size())
                .view(if mobile && self.view == PaginationView::Clear {
                    TextInputView::Clear
                } else {
                    TextInputView::Normal
                })
                .validate_edit(valid_page_input)
                .on_commit(move |value, window, cx| {
                    if let (Some(page), Some(handler)) = (page_from_input(value, pages), &on_update)
                    {
                        handler(page, page_size, window, cx);
                    }
                }),
        )
        .w(size.input_width())
    }

    fn page_sizer(&self, page: usize, options: &[usize], mobile: bool) -> impl IntoElement {
        let total = self.total;
        let on_update = self.on_update.clone();
        let size = self.control_size(mobile).select_size();
        auxiliary(
            Select::new(format!("{}-page-size", self.id))
                .accessibility_label("Select page size")
                .match_popup_width()
                .mobile(mobile)
                .size(size)
                .view(self.view.select_view())
                .options(options.iter().map(|size| {
                    let label = size.to_string();
                    SelectOption::new(label.clone(), label)
                }))
                .value([self.page_size.to_string()])
                .on_change(move |values, window, cx| {
                    if let (Some(size), Some(handler)) = (
                        values.first().and_then(|value| value.parse::<usize>().ok()),
                        &on_update,
                    ) {
                        handler(page_after_resize(page, size, total), size, window, cx);
                    }
                }),
        )
        .when(mobile, |sizer| sizer.h(size.height()))
    }
}

impl std::fmt::Debug for Pagination {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Pagination")
            .field("id", &self.id)
            .field("page", &self.page)
            .field("page_size", &self.page_size)
            .field("total", &self.total)
            .field("size", &self.size)
            .field("view", &self.view)
            .field("compact", &self.compact)
            .field("mobile", &self.mobile)
            .field("show_pages", &self.show_pages)
            .field("show_input", &self.show_input)
            .field("page_size_options", &self.page_size_options)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for Pagination {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let rtl = direction(cx).is_rtl();
        let mobile = self.mobile.unwrap_or_else(|| is_mobile(cx));
        let pages = self
            .total
            .map(|total| number_of_pages(self.page_size, total));
        let page = if self.page > 0 && pages.is_none_or(|limit| self.page <= limit) {
            self.page
        } else {
            1
        };

        let mut row = h_flex()
            .when(rtl, Styled::flex_row_reverse)
            .child(item(
                self.nav_button(
                    "first",
                    IconName::ChevronsLeft,
                    "First",
                    page == 1,
                    1,
                    mobile,
                ),
                rtl,
            ))
            .child(item(
                self.nav_button(
                    "previous",
                    IconName::ChevronLeft,
                    "Previous",
                    page == 1,
                    page.saturating_sub(1),
                    mobile,
                ),
                rtl,
            ));

        if self.show_pages {
            let theme = cx.theme();
            match pages {
                None => row = row.child(item(self.simple_page(page, mobile), rtl)),
                Some(pages) if mobile => {
                    row = row
                        .child(item(self.simple_page(page, mobile), rtl))
                        .child(item(self.separator("of", theme, mobile), rtl))
                        .child(if page == pages {
                            item(self.simple_page(pages, mobile), rtl)
                        } else {
                            item(self.page_button(pages, false, mobile), rtl)
                        });
                }
                Some(pages) => {
                    for entry in numeration_list(page, pages) {
                        row = match entry {
                            NumerationEntry::Page(number) => row
                                .child(item(self.page_button(number, page == number, mobile), rtl)),
                            NumerationEntry::Ellipsis => {
                                row.child(item(self.separator("...", theme, mobile), rtl))
                            }
                        };
                    }
                }
            }
        }

        let next = page.saturating_add(1);
        row = row.child(item(
            self.nav_button(
                "next",
                IconName::ChevronRight,
                "Next",
                next == page || pages.is_some_and(|limit| page >= limit),
                next,
                mobile,
            ),
            rtl,
        ));
        if self.show_input {
            row = row.child(self.page_input(pages, mobile, window, cx));
        }
        if let Some(options) = &self.page_size_options {
            row = row.child(self.page_sizer(page, options, mobile));
        }
        row
    }
}

fn item(element: impl IntoElement, rtl: bool) -> gpui::Div {
    div()
        .flex_shrink_0()
        .when_else(
            rtl,
            |item| item.ml(spacing::X1),
            |item| item.mr(spacing::X1),
        )
        .child(element)
}

fn auxiliary(element: impl IntoElement) -> gpui::Div {
    div().flex_shrink_0().mx(spacing::X1).child(element)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[gpui::test]
    fn compact_navigation_names_are_available_without_hover(cx: &mut gpui::TestAppContext) {
        struct Pages(bool);
        impl gpui::Render for Pages {
            fn render(&mut self, _: &mut Window, _: &mut gpui::Context<Self>) -> impl IntoElement {
                Pagination::new("pages", 1)
                    .total(10)
                    .mobile(self.0)
                    .compact(!self.0)
            }
        }
        cx.update(crate::init);
        for mobile in [false, true] {
            let (_, cx) = cx.add_window_view(|_, _| Pages(mobile));
            cx.simulate_accessibility_activation();
            cx.run_until_parked();
            let tree = cx
                .update(|window, _| window.debug_a11y_tree_json())
                .unwrap();
            for label in ["First", "Previous", "Next"] {
                assert!(tree.contains(&format!(r#""label": "{label}""#)), "{tree}");
            }
        }
    }

    #[gpui::test]
    fn pagination_controls_commit_page_then_resize(cx: &mut gpui::TestAppContext) {
        struct Pages {
            total: Option<usize>,
            updates: Vec<(usize, usize)>,
        }
        impl gpui::Render for Pages {
            fn render(&mut self, _: &mut Window, cx: &mut gpui::Context<Self>) -> impl IntoElement {
                let (page, size) = self.updates.last().copied().unwrap_or((1, 20));
                let view = cx.weak_entity();
                Pagination::new("pages", page)
                    .total_unknown()
                    .when_some(self.total, Pagination::total)
                    .page_size(size)
                    .page_size_options([20, 100])
                    .show_input(true)
                    .on_update(move |page, size, _, cx| {
                        view.update(cx, |pages, cx| {
                            pages.updates.push((page, size));
                            cx.notify();
                        })
                        .unwrap();
                    })
            }
        }
        cx.update(crate::init);
        cx.update(crate::text_input::init);
        for (total, jump, resized) in [(Some(950), 48, 10), (None, 49, 1)] {
            let (pages, cx) = cx.add_window_view(|_, _| Pages {
                total,
                updates: Vec::new(),
            });
            cx.simulate_accessibility_activation();
            cx.update(|window, _| window.activate_window());
            cx.run_until_parked();
            let tree = cx
                .update(|window, _| window.debug_a11y_tree_json())
                .unwrap();
            assert!(tree.contains("Select page size") && tree.contains("Go to page"));
            for _ in 0..2 {
                cx.update(|window, cx| window.focus_prev(cx));
                cx.run_until_parked();
            }
            cx.simulate_keystrokes("0 4 x 9 enter");
            cx.simulate_event(gpui::KeyUpEvent {
                keystroke: gpui::Keystroke::parse("enter").unwrap(),
            });
            cx.run_until_parked();
            let updates =
                |cx: &gpui::VisualTestContext| cx.read(|cx| pages.read(cx).updates.clone());
            assert_eq!(updates(cx), [(jump, 20)]);
            cx.update(|window, cx| window.focus_next(cx));
            cx.run_until_parked();
            cx.simulate_keystrokes("down down enter");
            cx.run_until_parked();
            assert_eq!(updates(cx), [(jump, 20), (resized, 100)]);
            cx.update(|window, cx| window.focus_prev(cx));
            cx.run_until_parked();
            cx.simulate_keystrokes("3");
            cx.update(|window, cx| window.blur(cx));
            cx.run_until_parked();
            assert_eq!(updates(cx), [(jump, 20), (resized, 100), (3, 100)]);
        }
    }

    #[test]
    fn mobile_uses_large_controls_unless_size_is_explicit() {
        assert_eq!(
            Pagination::new("pages", 1).control_size(false),
            PaginationSize::M
        );
        assert_eq!(
            Pagination::new("pages", 1).control_size(true),
            PaginationSize::L,
        );
        assert_eq!(
            Pagination::new("pages", 1)
                .size(PaginationSize::S)
                .control_size(true),
            PaginationSize::S,
        );
    }

    #[test]
    fn numeration_matches_gravity_utils() {
        use NumerationEntry::{Ellipsis, Page};
        assert_eq!(numeration_list(1, 1), vec![Page(1)]);
        assert_eq!(numeration_list(1, 2), vec![Page(1), Page(2)]);
        assert_eq!(numeration_list(1, 3), vec![Page(1), Page(2), Page(3)]);
        assert_eq!(
            numeration_list(1, 10),
            vec![Page(1), Page(2), Page(3), Ellipsis, Page(10)]
        );
        assert_eq!(
            numeration_list(5, 10),
            vec![Page(4), Page(5), Page(6), Ellipsis, Page(10)]
        );
        assert_eq!(
            // Gravity's `getDesktopNumerationList` test asserts `[7, 8, 9, 10]` here: on the
            // penultimate page the left sibling chain is left-padded with page 7, not page 1.
            numeration_list(9, 10),
            vec![Page(7), Page(8), Page(9), Page(10)]
        );
        assert_eq!(
            // Same on the last page: Gravity's util keeps the four trailing pages
            // (`[7, 8, 9, 10]` in its own test) and never prepends page 1.
            numeration_list(10, 10),
            vec![Page(7), Page(8), Page(9), Page(10)]
        );
    }

    #[test]
    fn page_updates_clamp_only_with_a_known_total() {
        assert_eq!(page_from_input("48", Some(10)), Some(10));
        assert_eq!(page_from_input("48", None), Some(48));
        assert_eq!(page_from_input("01", None), None);
        assert_eq!(page_from_input("1.2", Some(10)), None);
        assert_eq!(page_from_input("", Some(10)), None);
        let overflow = format!("{}0", usize::MAX);
        assert_eq!(page_from_input(&overflow, Some(10)), Some(10));
        assert_eq!(page_from_input(&overflow, None), None);
        assert_eq!(page_after_resize(48, 100, Some(950)), 10);
        assert_eq!(page_after_resize(2, 100, Some(950)), 2);
        assert_eq!(page_after_resize(48, 100, None), 1);
    }

    #[test]
    fn page_count_and_size_mapping() {
        assert_eq!(number_of_pages(100, 950), 10);
        assert_eq!(number_of_pages(1, 1), 1);
        assert_eq!(number_of_pages(0, 5), 5);
        assert_eq!(
            PaginationSize::ALL.map(PaginationSize::name),
            ["s", "m", "l", "xl"]
        );
        assert_eq!(PaginationSize::L.button_size(), ButtonSize::L);
        assert_eq!(PaginationView::default(), PaginationView::Outlined);
        assert_eq!(PaginationView::Clear.name(), "clear");
    }
}
