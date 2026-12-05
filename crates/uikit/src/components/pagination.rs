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
//! * `pageSizeOptions` (the `<Select>` page sizer) and `showInput` (the "Page #" text input) are
//!   not ported: the page size is a fixed builder value and [`Pagination::on_change`] reports the
//!   page only. A Select/TextInput based sizer can be composed by the app.
//! * `pageComponent`/`getPageProps` (router links) are web-specific and omitted; navigation is
//!   [`Pagination::on_change`].
//! * The mobile layout (`useMobile`, the `pageOf` item and the compact forced mode) is not
//!   implemented — desktop windows always use the desktop numeration.
//! * The `Pagination.scss` layout (4px inline gap) is not implemented with Button pins: the
//!   v8.3.0 `Pagination` does **not** use `ButtonPin` (unlike the legacy tabs/button groups); every
//!   item is a full `round-round` button with a 4px end margin, so the port mirrors that.
//! * No entrance animation/transition (GPUI has none).

use std::rc::Rc;

use gpui::{App, IntoElement, ParentElement, RenderOnce, SharedString, Styled, Window, div, px};

use crate::components::button::{Button, ButtonSize, ButtonView};
use crate::icons::IconName;
use crate::styling::h_flex;
use crate::theme::{ActiveTheme, TextMetrics, spacing};
use crate::typography::TextStyled as _;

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
    pub fn ellipsis_padding_bottom(self) -> gpui::Pixels {
        match self {
            Self::S => px(3.0),
            Self::M => px(5.0),
            Self::L => px(9.0),
            Self::Xl => px(11.0),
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

    /// The [`ButtonView`] Gravity's `getViews` maps this to.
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
    let mut right_page = (page + 1).min(number_of_pages);
    let mut list = vec![
        NumerationEntry::Page(prev_page),
        NumerationEntry::Page(page),
        NumerationEntry::Page(right_page),
    ];
    if page == 1 {
        right_page = (right_page + 1).min(number_of_pages);
        list.push(NumerationEntry::Page(right_page));
    }
    if number_of_pages.saturating_sub(right_page) >= 2 {
        list.push(NumerationEntry::Ellipsis);
    }
    if number_of_pages.saturating_sub(page) == 1 {
        list.insert(0, NumerationEntry::Page(page.saturating_sub(2).max(1)));
    }
    if page == number_of_pages {
        list.insert(
            0,
            NumerationEntry::Page(page.saturating_sub(2).max(1)),
        );
        list.insert(
            0,
            NumerationEntry::Page(page.saturating_sub(3).max(1)),
        );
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

type ChangeHandler = Rc<dyn Fn(&usize, &mut Window, &mut App) + 'static>;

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
    size: PaginationSize,
    view: PaginationView,
    compact: bool,
    show_pages: bool,
    on_change: Option<ChangeHandler>,
}

impl Pagination {
    /// A pagination control for `page` (1-based) with `id` (used for the button element ids).
    pub fn new(id: impl Into<SharedString>, page: usize) -> Self {
        Self {
            id: id.into(),
            page,
            page_size: 1,
            total: None,
            size: PaginationSize::M,
            view: PaginationView::Outlined,
            compact: true,
            show_pages: true,
            on_change: None,
        }
    }

    /// Number of data items per page (Gravity's `pageSize`; default `1`).
    pub fn page_size(mut self, page_size: usize) -> Self {
        self.page_size = page_size.max(1);
        self
    }

    /// Total number of data items (Gravity's `total`). When omitted the control assumes a single
    /// page, like the web version's "total unknown" mode.
    pub fn total(mut self, total: usize) -> Self {
        self.total = Some(total);
        self
    }

    /// The control size (default [`PaginationSize::M`]).
    pub fn size(mut self, size: PaginationSize) -> Self {
        self.size = size;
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

    /// Show the page numeration (Gravity's `showPages`, default `true`).
    pub fn show_pages(mut self, show_pages: bool) -> Self {
        self.show_pages = show_pages;
        self
    }

    /// Called with the next page number when a button is activated.
    pub fn on_change(
        mut self,
        handler: impl Fn(&usize, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_change = Some(Rc::new(handler));
        self
    }

    fn nav_button(
        &self,
        suffix: &str,
        icon: IconName,
        label: &'static str,
        disabled: bool,
        target_page: usize,
        view: ButtonView,
    ) -> impl IntoElement {
        let mut button = Button::new(format!("{}-{suffix}", self.id))
            .start_icon(icon)
            .size(self.size.button_size())
            .view(view)
            .disabled(disabled);
        if !self.compact {
            button = button.label(label);
        }
        let on_change = self.on_change.clone();
        button
            .on_click(move |_, window, cx| {
                if let Some(handler) = on_change.as_ref() {
                    handler(&target_page, window, cx);
                }
            })
            .into_any_element()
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
            .field("show_pages", &self.show_pages)
            .finish_non_exhaustive()
    }
}

impl RenderOnce for Pagination {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = cx.theme().clone();
        let body_metrics: TextMetrics = theme.typography.body_1;
        let text_secondary = theme.color.text_secondary;

        // `getResultTotal`: an unknown or zero total is treated as one item.
        let result_total = self.total.filter(|total| *total > 0).unwrap_or(1);
        let pages = number_of_pages(self.page_size, result_total);
        // `getResultPage`: out-of-range pages fall back to page 1.
        let page = if self.page > 0 && self.page <= pages {
            self.page
        } else {
            1
        };
        let button_view = self.view.button_view();
        let primary_view = ButtonView::Normal;
        let page_view = ButtonView::Flat;

        let mut row = h_flex().items_end();

        // First and previous buttons (`PaginationButton.tsx`).
        let disabled_back = page <= 1;
        row = row
            .child(item(
                self.nav_button(
                    "first",
                    IconName::ChevronsLeft,
                    "First",
                    disabled_back,
                    1,
                    button_view,
                ),
                self.size,
            ))
            .child(item(
                self.nav_button(
                    "previous",
                    IconName::ChevronLeft,
                    "Previous",
                    disabled_back,
                    page.saturating_sub(1).max(1),
                    button_view,
                ),
                self.size,
            ));

        if self.show_pages {
            for entry in numeration_list(page, pages) {
                match entry {
                    NumerationEntry::Page(page_number) => {
                        let is_current = page_number == page;
                        let mut button = Button::new(format!("{}-page-{page_number}", self.id))
                            .label(page_number.to_string())
                            .size(self.size.button_size())
                            .view(if is_current {
                                primary_view
                            } else {
                                page_view
                            })
                            .selected(is_current);
                        let on_change = self.on_change.clone();
                        button = button.on_click(move |_, window, cx| {
                            if let Some(handler) = on_change.as_ref() {
                                handler(&page_number, window, cx);
                            }
                        });
                        row = row.child(item(button.into_any_element(), self.size));
                    }
                    NumerationEntry::Ellipsis => {
                        // `PaginationEllipsis`: body-1 text, secondary colour, aligned to the
                        // bottom of the control row.
                        row = row.child(item(
                            div()
                                .flex()
                                .items_end()
                                .pb(self.size.ellipsis_padding_bottom())
                                .text_metrics(body_metrics, &theme)
                                .text_color(text_secondary)
                                .child("...")
                                .into_any_element(),
                            self.size,
                        ));
                    }
                }
            }
        }

        // Next button.
        row = row.child(item(
            self.nav_button(
                "next",
                IconName::ChevronRight,
                "Next",
                page >= pages,
                (page + 1).min(pages),
                button_view,
            ),
            self.size,
        ));

        row
    }
}

/// `.g-pagination__pagination-item { margin-inline-end: 4px; flex-shrink: 0 }`.
fn item(element: impl IntoElement, _size: PaginationSize) -> impl IntoElement {
    div()
        .flex_shrink_0()
        .mr(spacing::X1)
        .child(element.into_any_element())
}

#[cfg(test)]
mod tests {
    use super::*;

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
    fn page_count_and_size_mapping() {
        assert_eq!(number_of_pages(100, 950), 10);
        assert_eq!(number_of_pages(1, 1), 1);
        assert_eq!(number_of_pages(0, 5), 5);
        assert_eq!(PaginationSize::ALL.map(PaginationSize::name), ["s", "m", "l", "xl"]);
        assert_eq!(PaginationSize::L.button_size(), ButtonSize::L);
        assert_eq!(PaginationView::default(), PaginationView::Outlined);
        assert_eq!(PaginationView::Clear.name(), "clear");
    }
}
