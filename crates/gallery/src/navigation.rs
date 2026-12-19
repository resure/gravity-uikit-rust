use std::{cell::RefCell, collections::HashMap, ops::Range, rc::Rc, sync::LazyLock};

use gpui::{
    AnyElement, Context, ElementId, FocusHandle, Focusable, HighlightStyle, Hsla, ImageSource,
    KeyDownEvent, Keystroke, Modifiers, Pixels, Resource, ScrollHandle, SharedString, StyledText,
    Window, canvas, div, img, point, prelude::*, px,
};

use gravity_uikit::prelude::*;
use gravity_uikit::styling::{keyboard_focus_ring, keyed_focus_handle};
use gravity_uikit::theme::{TextMetrics, spacing};
use gravity_uikit::{
    Button, ButtonSize, ButtonView, ButtonWidth, PopupPlacement, TextInput, TextInputSize,
    TextInputView, Tooltip,
};

use super::{
    COMPACT_TOOLBAR_HEIGHT, FOUNDATIONS, GALLERY_LOGO, Gallery, SIDEBAR_WIDTH, TITLEBAR_HEIGHT,
    sections, theme_control, viewport,
};

pub(super) const COMPACT_WIDTH: f32 = 600.0;
const SEARCH_LAYOUT_THRESHOLD: usize = 64;
const SEARCH_OVERSCAN: Pixels = px(96.0);

const RESULT_ICON: Pixels = px(14.);
const RESULT_ICON_TOP: Pixels = px(2.);
const RESULT_PADDING: Pixels = px(7.);
const RESULT_CAPTION: Pixels = px(12.);

fn result_row() -> gpui::Div {
    h_flex()
        .flex_shrink_0()
        .items_start()
        .gap(px(6.))
        .px(spacing::X2)
        .py(RESULT_PADDING)
}

fn result_title(theme: &gravity_uikit::Theme) -> gpui::Div {
    div()
        .text_variant(TextVariant::BodyShort, theme)
        .text_size(px(14.))
}

fn measure_result(title: &'static str, theme: &gravity_uikit::Theme) -> gpui::Div {
    result_row()
        .child(
            div()
                .flex_none()
                .w(RESULT_ICON)
                .h(RESULT_ICON + RESULT_ICON_TOP),
        )
        .child(
            v_flex()
                .flex_1()
                .min_w_0()
                .child(result_title(theme).child(StyledText::new(title)))
                .child(div().h(RESULT_CAPTION)),
        )
}

fn tree_row() -> gpui::Div {
    h_flex()
        .min_h(px(28.0))
        .flex_shrink_0()
        .items_start()
        .gap(px(6.0))
        .pt(px(5.0))
        .pb(px(4.0))
        .pr(px(6.0))
        .rounded(px(4.0))
}

fn tree_label(title: &'static str, active: bool) -> Text {
    Text::new(title)
        .word_break(gravity_uikit::TextWordBreak::BreakWord)
        .selectable(false)
        .when(active, |text| {
            text.inherit_color().weight(gpui::FontWeight::BOLD)
        })
}

fn tree_icon(icon: Icon) -> gpui::Div {
    let size = if matches!(icon.name(), IconName::ChevronDown | IconName::ChevronRight) {
        12.0
    } else {
        14.0
    };
    div()
        .flex_shrink_0()
        .mt(px((18.0 - size) / 2.0))
        .child(icon.size(px(size)))
}

fn reveal_tree_row(scroll: &ScrollHandle) -> impl IntoElement + use<> {
    let scroll = scroll.clone();
    canvas(
        move |row, window, cx| {
            let viewport = scroll.bounds();
            let clip = window.content_mask().bounds;
            let top = viewport.top().max(clip.top()) + spacing::X1;
            let bottom = viewport.bottom().min(clip.bottom()) - spacing::X1;
            let delta = if row.top() < top {
                top - row.top()
            } else if row.bottom() > bottom {
                bottom - row.bottom()
            } else {
                return;
            };
            let offset = scroll.offset();
            let y = (offset.y + delta).clamp(-scroll.max_offset().y, Pixels::ZERO);
            if offset.y != y {
                let scroll = scroll.clone();
                window.defer(cx, move |window, _| {
                    scroll.set_offset(point(offset.x, y));
                    window.refresh();
                });
            }
        },
        |_, (), _, _| {},
    )
    .absolute()
    .inset_0()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum TreeRow {
    Group(&'static str),
    Section {
        id: &'static str,
        group: &'static str,
        has_examples: bool,
    },
    Example {
        section: &'static str,
        group: &'static str,
        id: &'static str,
    },
}

fn step_row(current: Option<usize>, count: usize, backwards: bool) -> usize {
    if backwards {
        current
            .filter(|&index| index > 0)
            .map_or(count - 1, |index| index - 1)
    } else {
        current.map_or(0, |index| (index + 1) % count)
    }
}

fn search_alias(value: &str) -> String {
    value
        .chars()
        .filter(|character| character.is_alphanumeric())
        .flat_map(char::to_lowercase)
        .collect()
}

fn search_terms(query: &str) -> impl Iterator<Item = &str> {
    query
        .split(|character: char| character.is_whitespace() || matches!(character, '/' | '›'))
        .filter(|term| !term.is_empty())
}

fn first_difference(left: &[u8], right: &[u8]) -> usize {
    left.iter()
        .zip(right)
        .position(|(left, right)| left != right)
        .unwrap_or(left.len().min(right.len()))
}

fn within_one_edit(left: &[u8], right: &[u8]) -> bool {
    let first_difference = first_difference(left, right);
    match left.len().cmp(&right.len()) {
        std::cmp::Ordering::Equal => {
            first_difference == left.len()
                || left[first_difference + 1..] == right[first_difference + 1..]
        }
        std::cmp::Ordering::Less => left[first_difference..] == right[first_difference + 1..],
        std::cmp::Ordering::Greater => left[first_difference + 1..] == right[first_difference..],
    }
}

fn approximate_match(name: &str, term: &str) -> Option<std::ops::Range<usize>> {
    if term.len() < 5 || !name.is_ascii() || !term.is_ascii() {
        return None;
    }
    let name = name.as_bytes();
    let term = term.as_bytes();
    (term.len() - 1..=term.len() + 1)
        .filter_map(|length| {
            name.windows(length)
                .position(|candidate| within_one_edit(candidate, term))
                .map(|start| start..start + length)
        })
        .min_by_key(|range| (range.start, range.len().abs_diff(term.len())))
}

fn name_match(name: &str, term: &str) -> Option<(bool, usize)> {
    if name == term {
        Some((false, 0))
    } else if let Some(start) = name.find(term) {
        Some((false, start + 1))
    } else {
        approximate_match(name, term).map(|matched| (true, matched.start))
    }
}

struct SectionSearchEntry {
    section: sections::SectionInfo,
    title_alias: String,
    id_alias: String,
    group: String,
    group_alias: String,
    path: String,
    path_alias: String,
    examples: Vec<ExampleSearchEntry>,
}

struct ExampleSearchEntry {
    example: sections::ExampleInfo,
    title_alias: String,
    id_alias: String,
    group_alias: String,
}

static SEARCH_ENTRIES: LazyLock<Vec<SectionSearchEntry>> = LazyLock::new(|| {
    sections::all()
        .iter()
        .copied()
        .map(|section| {
            let path = section.group_path();
            SectionSearchEntry {
                section,
                title_alias: search_alias(section.title),
                id_alias: search_alias(section.id),
                group: section.group.to_lowercase(),
                group_alias: search_alias(section.group),
                path: path.to_lowercase(),
                path_alias: search_alias(&path),
                examples: section
                    .examples()
                    .iter()
                    .copied()
                    .map(|example| ExampleSearchEntry {
                        example,
                        title_alias: search_alias(example.title),
                        id_alias: search_alias(example.id),
                        group_alias: sections::example_group(section.id, example.id)
                            .map(search_alias)
                            .unwrap_or_default(),
                    })
                    .collect(),
            }
        })
        .collect()
});

fn matching_sections(query: &str) -> Vec<sections::SectionInfo> {
    let terms: Vec<_> = search_terms(query)
        .map(|term| (term.to_lowercase(), search_alias(term)))
        .collect();
    if terms.is_empty() {
        return Vec::new();
    }
    let query_alias = search_alias(query);
    let mut matches: Vec<_> = SEARCH_ENTRIES
        .iter()
        .filter_map(|entry| {
            let score = terms.iter().try_fold(
                (0, 0, 0),
                |(path_terms, typos, name_offset), (term, alias)| {
                    if !alias.is_empty()
                        && let Some((typo, offset)) = [
                            name_match(&entry.title_alias, alias),
                            name_match(&entry.id_alias, alias),
                        ]
                        .into_iter()
                        .flatten()
                        .min()
                    {
                        Some((path_terms, typos + usize::from(typo), name_offset + offset))
                    } else if entry.group.contains(term.as_str())
                        || entry.path.contains(term.as_str())
                        || (!alias.is_empty() && entry.group_alias.contains(alias))
                    {
                        Some((path_terms + 1, typos, name_offset))
                    } else {
                        None
                    }
                },
            )?;
            let name_matches = query_alias == entry.title_alias || query_alias == entry.id_alias;
            Some((!name_matches, score, entry.title_alias.len(), entry.section))
        })
        .collect();
    matches.sort_by_key(|(partial, score, length, item)| (*partial, *score, *length, item.title));
    matches.into_iter().map(|(_, _, _, item)| item).collect()
}

#[derive(Clone, Copy)]
struct SearchHit {
    section: sections::SectionInfo,
    example: Option<sections::ExampleInfo>,
}

fn story_path(section: &sections::SectionInfo, example: Option<sections::ExampleInfo>) -> String {
    let mut path = format!("{} / {}", section.group_path(), section.title);
    if let Some(example) = example {
        if let Some(group) = sections::example_group(section.id, example.id) {
            path.push_str(" / ");
            path.push_str(group);
        }
        path.push_str(" / ");
        path.push_str(example.title);
    }
    path
}

fn compact_path<'a>(path: &'a str, title: &str, mut fits: impl FnMut(&str) -> bool) -> &'a str {
    let mut label = path;
    while label != title && !fits(label) {
        let Some((_, suffix)) = label.split_once(" / ") else {
            break;
        };
        label = suffix;
    }
    label
}

impl SearchHit {
    fn accessible_name(&self) -> gpui::SharedString {
        let mut path = story_path(&self.section, self.example);
        if self.example.is_none() {
            path.push_str(" / Docs");
        }
        path.into()
    }

    fn title(&self) -> &'static str {
        self.example.map_or("Docs", |example| example.title)
    }
}

#[derive(Default)]
pub(super) struct SearchCache {
    query: String,
    hits: Rc<[SearchHit]>,
    geometry: Rc<RefCell<Option<Rc<SearchGeometry>>>>,
    heights: Rc<RefCell<HashMap<&'static str, Pixels>>>,
}

impl SearchCache {
    fn hits(&mut self, query: &str) -> Rc<[SearchHit]> {
        if self.query != query {
            self.hits = search_matches(query).into();
            self.query.clear();
            self.query.push_str(query);
        }
        self.hits.clone()
    }
}

#[derive(Clone, PartialEq)]
struct SearchLayoutStyle {
    width: Pixels,
    compact: bool,
    title: TextMetrics,
    title_family: SharedString,
    caption: TextMetrics,
    caption_family: SharedString,
}

struct SearchGeometry {
    hits: Rc<[SearchHit]>,
    style: SearchLayoutStyle,
    edges: Vec<Pixels>,
}

impl SearchGeometry {
    fn measure(
        hits: Rc<[SearchHit]>,
        style: SearchLayoutStyle,
        scroll: &ScrollHandle,
        heights: &mut HashMap<&'static str, Pixels>,
    ) -> Option<Self> {
        let mut edges = Vec::with_capacity(hits.len() + 1);
        edges.push(Pixels::ZERO);
        let mut end = Pixels::ZERO;
        for (index, hit) in hits.iter().enumerate() {
            let height = scroll.bounds_for_item(index)?.size.height;
            if height <= Pixels::ZERO {
                return None;
            }
            heights.insert(hit.title(), height);
            end += height;
            edges.push(end);
        }
        Some(Self { hits, style, edges })
    }

    fn visible_rows(&self, top: Pixels, height: Pixels) -> Range<usize> {
        let start = self.edges[1..].partition_point(|edge| *edge <= top - SEARCH_OVERSCAN);
        let end = self.edges[..self.hits.len()]
            .partition_point(|edge| *edge < top + height + SEARCH_OVERSCAN);
        start..end
    }

    fn mount(
        self: Rc<Self>,
        scroll: &ScrollHandle,
        viewport_height: Pixels,
        cursor: Option<usize>,
    ) -> MountedSearchRows {
        let top = -scroll.offset().y;
        let height = viewport_height.max(scroll.bounds().size.height);
        let earliest_top = top.min((self.edges[self.hits.len()] - height).max(Pixels::ZERO));
        let visible = self.visible_rows(earliest_top, height + (top - earliest_top));
        let reveal = cursor
            .filter(|&index| index < self.hits.len() && !visible.contains(&index))
            .map_or(0..0, |index| {
                let target = if self.edges[index] < top {
                    self.edges[index]
                } else {
                    self.edges[index + 1] - height
                };
                self.visible_rows(target, height)
            });
        MountedSearchRows {
            geometry: self,
            visible,
            reveal,
        }
    }
}

struct MountedSearchRows {
    geometry: Rc<SearchGeometry>,
    visible: Range<usize>,
    reveal: Range<usize>,
}

impl MountedSearchRows {
    fn placeholder_height(&self, index: usize) -> Option<Pixels> {
        (!self.visible.contains(&index) && !self.reveal.contains(&index))
            .then(|| self.geometry.edges[index + 1] - self.geometry.edges[index])
    }
}

fn matching_examples(query: &str) -> Vec<SearchHit> {
    let terms: Vec<_> = search_terms(query)
        .map(search_alias)
        .filter(|term| !term.is_empty())
        .collect();
    if terms.is_empty() {
        return Vec::new();
    }
    let alias = search_alias(query);
    let query = alias.strip_prefix("components").unwrap_or(&alias);
    let mut hits = Vec::new();
    for entry in SEARCH_ENTRIES
        .iter()
        .filter(|entry| !entry.examples.is_empty())
    {
        let in_group = query.strip_prefix(&entry.group_alias).unwrap_or(query);
        let direct = in_group
            .strip_prefix(&entry.title_alias)
            .or_else(|| in_group.strip_prefix(&entry.id_alias));
        hits.extend(entry.examples.iter().filter_map(|example| {
            let title = example.title_alias.as_str();
            let id = example.id_alias.as_str();
            let group = example.group_alias.as_str();
            let direct = direct
                .map(|suffix| suffix.strip_prefix(group).unwrap_or(suffix))
                .filter(|suffix| !suffix.is_empty());
            let score = if direct.is_some_and(|suffix| title == suffix || id == suffix) {
                (0, 0, 0, 0, 0)
            } else if direct
                .is_some_and(|suffix| title.starts_with(suffix) || id.starts_with(suffix))
            {
                (1, 0, 0, 0, 0)
            } else if title == query || id == query {
                (2, 0, 0, 0, 0)
            } else {
                let context = [
                    entry.title_alias.as_str(),
                    entry.id_alias.as_str(),
                    entry.path_alias.as_str(),
                    group,
                ];
                let (typos, contextual, offset) =
                    terms
                        .iter()
                        .try_fold((0, 0, 0), |(typos, contextual, offset), term| {
                            let in_context = context.iter().any(|field| field.contains(term));
                            match [name_match(title, term), name_match(id, term)]
                                .into_iter()
                                .flatten()
                                .min()
                            {
                                Some((false, start)) => Some((typos, contextual, offset + start)),
                                _ if in_context => Some((typos, contextual + 1, offset)),
                                Some((true, start)) => {
                                    Some((typos + 1, contextual, offset + start))
                                }
                                None => None,
                            }
                        })?;
                if contextual == terms.len() {
                    return None;
                }
                (3, typos, contextual, offset, title.len())
            };
            Some((
                score,
                SearchHit {
                    section: entry.section,
                    example: Some(example.example),
                },
            ))
        }));
    }
    hits.sort_by_key(|(score, _)| *score);
    hits.into_iter().map(|(_, hit)| hit).collect()
}

fn search_matches(query: &str) -> Vec<SearchHit> {
    let alias = search_alias(query);
    let (exact, related): (Vec<_>, Vec<_>) = matching_sections(query)
        .into_iter()
        .map(|section| SearchHit {
            section,
            example: None,
        })
        .partition(|hit| {
            alias == search_alias(hit.section.title) || alias == search_alias(hit.section.id)
        });
    let has_exact_section = !exact.is_empty();
    let stories = matching_examples(query).into_iter().filter(|hit| {
        !has_exact_section
            || hit.example.is_some_and(|example| {
                search_alias(example.title).contains(&alias)
                    || search_alias(example.id).contains(&alias)
            })
    });
    let mut remaining: Vec<_> = stories.chain(related).collect();
    if !alias.is_empty() && search_terms(query).count() == 1 {
        remaining.sort_by_cached_key(|hit| short_query_rank(hit, &alias));
    }
    exact.into_iter().chain(remaining).collect()
}

fn short_query_rank(hit: &SearchHit, query: &str) -> (bool, usize, usize, usize) {
    let title = hit
        .example
        .map_or(hit.section.title, |example| example.title);
    let name = search_alias(title);
    let Some(offset) = name.find(query) else {
        return (true, usize::MAX, 0, 0);
    };
    let words = title.split_whitespace();
    let whole_word = words.clone().any(|word| search_alias(word) == query);
    (
        !whole_word && name != query,
        words.count(),
        offset,
        name.len() - query.len(),
    )
}

fn highlight_matching_title(path: &str, term: &str, ranges: &mut Vec<std::ops::Range<usize>>) {
    let title = path.rsplit(" / ").next().unwrap_or(path);
    let name = search_alias(title);
    let term = search_alias(term);
    if term.is_empty() || !name.is_ascii() || !term.is_ascii() {
        return;
    }
    let (matched, skipped) = if let Some(start) = name.find(&term) {
        (start..start + term.len(), None)
    } else if let Some(matched) = approximate_match(&name, &term) {
        let skipped = (matched.len() >= term.len())
            .then(|| first_difference(&name.as_bytes()[matched.clone()], term.as_bytes()));
        (matched, skipped)
    } else {
        return;
    };
    let title_start = path.len() - title.len();
    ranges.extend(
        title
            .char_indices()
            .filter(|(_, ch)| ch.is_ascii_alphanumeric())
            .skip(matched.start)
            .take(matched.len())
            .enumerate()
            .filter(|(index, _)| Some(*index) != skipped)
            .map(|(_, (offset, _))| title_start + offset..title_start + offset + 1),
    );
}

fn result_path(path: String, query: &str, color: Hsla) -> StyledText {
    let lowercase = path.to_ascii_lowercase();
    let mut ranges = Vec::new();
    for term in search_terms(query) {
        let term = term.to_ascii_lowercase();
        let before = ranges.len();
        ranges.extend(
            lowercase
                .match_indices(&term)
                .map(|(start, text)| start..start + text.len()),
        );
        if ranges.len() == before {
            highlight_matching_title(&path, &term, &mut ranges);
        }
    }
    ranges.sort_unstable_by_key(|range| range.start);
    let mut merged: Vec<std::ops::Range<usize>> = Vec::new();
    for range in ranges {
        if let Some(last) = merged.last_mut()
            && range.start <= last.end
        {
            last.end = last.end.max(range.end);
        } else {
            merged.push(range);
        }
    }
    let highlight = HighlightStyle {
        color: Some(color),
        ..Default::default()
    };
    StyledText::new(path).with_highlights(merged.into_iter().map(|range| (range, highlight)))
}

type SectionGroup = (&'static str, Vec<sections::SectionInfo>);

static GROUPS: LazyLock<Vec<SectionGroup>> = LazyLock::new(|| {
    let mut groups: Vec<(_, Vec<_>)> = Vec::new();
    for &section in sections::all() {
        match groups.iter_mut().find(|(group, _)| *group == section.group) {
            Some((_, items)) => items.push(section),
            None => groups.push((section.group, vec![section])),
        }
    }
    let order = [
        FOUNDATIONS,
        "Inputs",
        "Data Display",
        "Feedback",
        "Navigation",
        "Overlays",
        "Utils",
        "Layout",
        "Lab",
        "Branding",
        "Hooks",
        "Legacy",
    ];
    groups.sort_by_key(|(group, _)| {
        order
            .iter()
            .position(|entry| entry == group)
            .unwrap_or(order.len())
    });
    for (group, items) in &mut groups {
        if *group != FOUNDATIONS {
            items.sort_by_key(|item| item.title);
        }
    }
    groups
});

impl Gallery {
    pub(super) fn compact(&self, window: &Window) -> bool {
        self.options.section.is_none() && window.viewport_size().width < px(COMPACT_WIDTH)
    }

    fn search_hits(&mut self, query: &str) -> Rc<[SearchHit]> {
        if query.trim().is_empty() {
            self.recent_sections
                .iter()
                .filter_map(|&(id, example)| {
                    let section = *sections::all().iter().find(|item| item.id == id)?;
                    let example = example.and_then(|id| {
                        section
                            .examples()
                            .iter()
                            .find(|example| example.id == id)
                            .copied()
                    });
                    Some(SearchHit { section, example })
                })
                .collect()
        } else {
            self.search_cache.hits(query)
        }
    }

    fn reset_search(&mut self, cx: &mut Context<Self>) {
        self.search.update(cx, |state, cx| state.clear(cx));
        self.search_committed = false;
        self.search_cursor = None;
        self.search_scroll.set_offset(point(px(0.0), px(0.0)));
        cx.notify();
    }

    pub(super) fn select(
        &mut self,
        id: &'static str,
        group: &'static str,
        example: Option<&'static str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.set_docs_anchor(None);
        let search = self.search.read(cx);
        if !search.value().trim().is_empty()
            && (!self.search_committed || search.is_focused(window))
        {
            self.search_committed = true;
            self.search_cursor = None;
            self.reveal_selection = true;
        }
        if search.is_focused(window) {
            if !self.navigation_open {
                window.blur(cx);
            }
            self.search_cursor = None;
            self.reveal_selection = true;
        }
        if self.selected != id || self.selected_example != example {
            self.selected = id;
            self.selected_example = example;
            self.content_scroll.set_offset(point(px(0.0), px(0.0)));
        }
        self.recent_sections
            .retain(|(recent, story)| *recent != id || story.is_some() != example.is_some());
        self.recent_sections.insert(0, (id, example));
        if self.navigation_open && !self.options.bare {
            window.focus(&self.content_focus, cx);
        }
        self.navigation_open = false;
        self.open_groups.insert(group);
        if !sections::examples(id).is_empty() {
            self.open_examples.insert(id);
        }
        cx.notify();
    }

    fn jump_to_adjacent_story(&mut self, key: &str, window: &mut Window, cx: &mut Context<Self>) {
        let components_only = matches!(key, "up" | "down");
        let sections = GROUPS.iter().flat_map(|(_, sections)| sections);
        let destinations: Vec<_> = sections
            .flat_map(|section| {
                std::iter::once((section, None)).chain(
                    section
                        .examples()
                        .iter()
                        .copied()
                        .filter(move |_| !components_only)
                        .map(move |example| (section, Some(example))),
                )
            })
            .collect();
        let example = if components_only {
            None
        } else {
            self.selected_example
        };
        let offset = if matches!(key, "left" | "up") { -1 } else { 1 };
        if let Some(position) = destinations.iter().position(|(section, item)| {
            section.id == self.selected && item.map(|item| item.id) == example
        }) && let Some((section, item)) = position
            .checked_add_signed(offset)
            .and_then(|next| destinations.get(next))
        {
            self.reveal_selection = true;
            self.select(
                section.id,
                section.group,
                item.map(|item| item.id),
                window,
                cx,
            );
        }
    }

    pub(super) fn navigate_by_key(
        &mut self,
        key: &Keystroke,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> bool {
        if self.preview_full_screen
            && key.key == "escape"
            && !key.modifiers.modified()
            && window.focused(cx).is_none()
            && !self.theme_editor.open
            && self.rust_example_dialog.is_none()
        {
            self.toggle_preview_full_screen(cx);
            return true;
        }
        if key.modifiers
            == (Modifiers {
                alt: true,
                ..Modifiers::default()
            })
            && matches!(
                key.key.as_str(),
                "f" | "r" | "s" | "left" | "right" | "up" | "down"
            )
            && !self.options.bare
            && !self.theme_editor.open
            && !self.navigation_open
            && !window
                .context_stack()
                .iter()
                .any(|context| context.contains("TextInput"))
        {
            match key.key.as_str() {
                "f" if self.options.section.is_none()
                    && (self.preview_full_screen || !self.compact(window)) =>
                {
                    self.toggle_preview_full_screen(cx);
                    return true;
                }
                "r" => {
                    self.reload_story(cx);
                    return true;
                }
                "s" if self.options.section.is_none() && !self.compact(window) => {
                    self.toggle_sidebar(window, cx);
                    return true;
                }
                "left" | "right" | "up" | "down" if self.options.section.is_none() => {
                    self.jump_to_adjacent_story(&key.key, window, cx);
                    return true;
                }
                _ => {}
            }
        }
        if self.options.section.is_some() {
            return false;
        }
        if key.key == "k" && key.modifiers == Modifiers::secondary_key(cx) {
            if self.preview_full_screen {
                self.preview_full_screen = false;
                cx.notify();
            }
            if self.compact(window) && !self.navigation_open {
                self.navigation_open = true;
                cx.notify();
            } else {
                if !self.compact(window) && self.sidebar_size.reopen() {
                    cx.notify();
                }
                self.search.read(cx).focus_handle(cx).focus(window, cx);
            }
            return true;
        }
        let search = self.search.read(cx);
        if key.modifiers.modified() || !search.is_focused(window) {
            return false;
        }
        if key.key == "escape" {
            if !search.value().is_empty() {
                self.reset_search(cx);
                self.reveal_selection = true;
                return true;
            }
            if self.compact(window) {
                self.navigation_open = false;
            } else {
                window.blur(cx);
            }
            cx.notify();
            return true;
        }
        if !matches!(key.key.as_str(), "up" | "down" | "home" | "end" | "enter") {
            return false;
        }
        let recent = search.value().trim().is_empty();
        let items = self.search_hits(search.value());
        match key.key.as_str() {
            "up" | "down" | "home" | "end" => {
                if !items.is_empty() {
                    let index = match key.key.as_str() {
                        "home" => 0,
                        "end" => items.len() - 1,
                        key => step_row(self.search_cursor, items.len(), key == "up"),
                    };
                    self.search_cursor = Some(index);
                    self.search_scroll
                        .scroll_to_item(index + usize::from(recent));
                    cx.notify();
                }
            }
            "enter" => {
                if let Some(index) = self.search_cursor
                    && let Some(item) = items.get(index)
                {
                    self.select(
                        item.section.id,
                        item.section.group,
                        item.example.map(|example| example.id),
                        window,
                        cx,
                    );
                }
            }
            _ => return false,
        }
        true
    }

    fn navigate_tree(
        &mut self,
        event: &KeyDownEvent,
        rows: &[(TreeRow, FocusHandle)],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let key = &event.keystroke;
        if key.modifiers.modified() {
            return;
        }
        let sidebar_focused = self.sidebar_focus.is_focused(window);
        let index = rows.iter().position(|(_, focus)| focus.is_focused(window));
        let index = if sidebar_focused {
            rows.iter().rposition(|(row, _)| match row {
                TreeRow::Example { section, id, .. } => {
                    *section == self.selected && Some(*id) == self.selected_example
                }
                TreeRow::Section { id, .. } => *id == self.selected,
                TreeRow::Group(_) => false,
            })
        } else {
            index
        };
        let Some(index) = index else {
            if sidebar_focused && matches!(key.key.as_str(), "up" | "down") {
                rows[step_row(None, rows.len(), key.key == "up")]
                    .1
                    .focus(window, cx);
                cx.stop_propagation();
                cx.notify();
            }
            return;
        };
        match (key.key.as_str(), rows[index].0) {
            ("up" | "down", _) => {
                rows[step_row(Some(index), rows.len(), key.key == "up")]
                    .1
                    .focus(window, cx);
            }
            ("left", TreeRow::Example { section, .. }) => {
                if let Some((_, focus)) = rows
                    .iter()
                    .find(|(row, _)| matches!(row, TreeRow::Section { id, .. } if *id == section))
                {
                    focus.focus(window, cx);
                }
            }
            ("left", TreeRow::Section { id, group, .. }) => {
                if self.open_examples.remove(id) {
                    cx.stop_propagation();
                    cx.notify();
                    return;
                }
                if let Some((_, focus)) = rows.iter().find(
                    |(row, _)| matches!(row, TreeRow::Group(candidate) if *candidate == group),
                ) {
                    focus.focus(window, cx);
                }
            }
            ("left" | "right", TreeRow::Group(group)) => {
                let expand = key.key == "right";
                let changed = if expand {
                    self.open_groups.insert(group)
                } else {
                    self.open_groups.remove(group)
                };
                if !changed {
                    for section in sections::all()
                        .iter()
                        .filter(|item| item.group == group && !item.examples().is_empty())
                    {
                        if expand {
                            self.open_examples.insert(section.id);
                        } else {
                            self.open_examples.remove(section.id);
                        }
                    }
                }
            }
            (
                "right",
                TreeRow::Section {
                    id,
                    has_examples: true,
                    ..
                },
            ) => {
                if !self.open_examples.insert(id)
                    && let Some((_, focus)) = rows.iter().find(
                        |(row, _)| matches!(row, TreeRow::Example { section, .. } if *section == id),
                    )
                {
                    focus.focus(window, cx);
                }
            }
            ("enter" | "space", TreeRow::Group(group)) if !event.is_held => {
                if !self.open_groups.remove(group) {
                    self.open_groups.insert(group);
                }
            }
            ("enter" | "space", TreeRow::Section { id, group, .. }) if !event.is_held => {
                self.select(id, group, None, window, cx);
            }
            ("enter" | "space", TreeRow::Example { section, group, id }) if !event.is_held => {
                self.select(section, group, Some(id), window, cx);
            }
            _ => return,
        }
        cx.stop_propagation();
        cx.notify();
    }

    fn toggle_compact_navigation(&mut self, cx: &mut Context<Self>) {
        self.navigation_open = !self.navigation_open;
        cx.notify();
    }

    pub(super) fn compact_toolbar(
        &self,
        section: &sections::SectionInfo,
        example: Option<sections::ExampleInfo>,
        window: &Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let path: SharedString = story_path(section, example).into();
        let title = example.map_or(section.title, |example| example.title);
        let size = ButtonSize::S;
        let available = window.viewport_size().width
            - spacing::X2 * 3
            - size.height()
            - size.padding() * 2
            - size.icon_space()
            - size.icon_offset();
        let theme = cx.theme();
        let metrics = theme.typography.body_1;
        let mut run = window.text_style().to_run(0);
        run.font = gpui::font(theme.font_family(metrics.font_family));
        run.font.weight = metrics.font_weight;
        let label = compact_path(&path, title, |candidate| {
            run.len = candidate.len();
            window
                .text_system()
                .shape_line(
                    candidate.to_owned().into(),
                    metrics.font_size,
                    std::slice::from_ref(&run),
                    None,
                )
                .width
                .ceil()
                <= available
        });
        h_flex()
            .h(px(COMPACT_TOOLBAR_HEIGHT))
            .flex_shrink_0()
            .items_center()
            .justify_between()
            .gap(spacing::X2)
            .px(spacing::X2)
            .border_t_1()
            .border_color(cx.theme().color.line_generic)
            .child(
                div().min_w_0().child(
                    Button::new("gallery-components")
                        .label(label.to_owned())
                        .accessibility_label(path.clone())
                        .when(label != path.as_ref(), |button| {
                            button.tooltip(move |window, cx| {
                                Tooltip::new(path.clone()).build(window, cx)
                            })
                        })
                        .start_icon(IconName::LayoutSideContentLeft)
                        .view(ButtonView::Flat)
                        .size(ButtonSize::S)
                        .width(ButtonWidth::Max)
                        .selected(self.navigation_open)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_compact_navigation(cx);
                        })),
                ),
            )
            .child(div().flex_shrink_0().child(self.rust_example_button(cx)))
    }

    fn search_results(
        &self,
        items: impl ExactSizeIterator<Item = SearchHit>,
        query: &str,
        mounted: Option<&MountedSearchRows>,
        reuse_below: Option<Pixels>,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let theme = cx.theme().clone();
        let total = items.len();
        let (match_color, selected, hovered) = theme_control::search_colors(theme.mode);
        let heights = self.search_cache.heights.borrow();
        let mut earliest_top = Pixels::ZERO;
        items
            .enumerate()
            .map(|(index, hit)| {
                if let Some(bottom) = reuse_below {
                    let height = heights.get(hit.title()).copied();
                    let offscreen = earliest_top >= bottom;
                    earliest_top +=
                        height.unwrap_or(RESULT_ICON + RESULT_ICON_TOP + RESULT_PADDING * 2.);
                    if offscreen {
                        return match height {
                            Some(height) => div().h(height).flex_shrink_0(),
                            None => measure_result(hit.title(), &theme),
                        }
                        .into_any_element();
                    }
                } else if let Some(height) = mounted.and_then(|rows| rows.placeholder_height(index))
                {
                    return div().h(height).flex_shrink_0().into_any_element();
                }
                let item = hit.section;
                let recent = query.trim().is_empty();
                let component = recent && hit.example.is_some();
                let standalone = recent && item.examples().is_empty();
                let mut path = item.group_path();
                if !component && !standalone {
                    path.push_str(" / ");
                    path.push_str(item.title);
                }
                if !recent
                    && let Some(group) = hit
                        .example
                        .and_then(|example| sections::example_group(item.id, example.id))
                {
                    path.push_str(" / ");
                    path.push_str(group);
                }
                let id = hit.example.map_or_else(
                    || ElementId::Name(item.id.into()),
                    |example| ElementId::Name(format!("{}-{}", item.id, example.id).into()),
                );
                result_row()
                    .id(id)
                    .role(gpui::Role::ListBoxOption)
                    .aria_label(hit.accessible_name())
                    .aria_position_in_set(index + 1)
                    .aria_size_of_set(total)
                    .aria_selected(self.search_cursor == Some(index))
                    .when(self.search_cursor == Some(index), |row| {
                        row.aria_active_descendant()
                    })
                    .rounded(px(4.0))
                    .cursor_pointer()
                    .when(self.search_cursor == Some(index), |row| row.bg(selected))
                    .hover(|row| row.bg(hovered))
                    .on_mouse_move(cx.listener(
                        move |this, event: &gpui::MouseMoveEvent, window, cx| {
                            if event.pressed_button.is_none()
                                && this.search.read(cx).is_focused(window)
                                && this.search_cursor != Some(index)
                            {
                                this.search_cursor = Some(index);
                                cx.notify();
                            }
                        },
                    ))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.select(
                            item.id,
                            item.group,
                            hit.example.map(|example| example.id),
                            window,
                            cx,
                        )
                    }))
                    .child(
                        div().flex_shrink_0().mt(RESULT_ICON_TOP).child(
                            if component {
                                Icon::new(IconName::LayoutCells).color(theme.color.base_info_heavy)
                            } else if hit.example.is_some() {
                                Icon::new(IconName::Bookmark).color(theme.color.text_link)
                            } else {
                                Icon::new(IconName::FileText).color(theme.color.text_warning_heavy)
                            }
                            .size(RESULT_ICON),
                        ),
                    )
                    .child(
                        v_flex()
                            .flex_1()
                            .min_w_0()
                            .child(
                                result_title(&theme).child(result_path(
                                    if component || standalone {
                                        item.title
                                    } else {
                                        hit.title()
                                    }
                                    .to_owned(),
                                    query,
                                    match_color.into(),
                                )),
                            )
                            .child(
                                div()
                                    .whitespace_nowrap()
                                    .text_ellipsis()
                                    .text_variant(TextVariant::Caption2, &theme)
                                    .line_height(RESULT_CAPTION)
                                    .child(result_path(path, query, match_color.into())),
                            ),
                    )
                    .into_any_element()
            })
            .collect()
    }

    pub(super) fn sidebar(
        &mut self,
        compact: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = cx.theme().clone();
        let search = self.search.read(cx);
        let searching = search.is_focused(window);
        if !searching {
            self.search_cursor = None;
        }
        let query = search.value().to_owned();
        let has_query = !query.is_empty();
        let filtering = !query.trim().is_empty() && (!self.search_committed || searching);
        let recent = searching && query.trim().is_empty();
        let results_visible = filtering || recent;
        let groups = if results_visible {
            &[][..]
        } else {
            self.search_scroll.set_offset(point(px(0.0), px(0.0)));
            GROUPS.as_slice()
        };
        search.focus_handle(cx).tab_stop(true);
        let hits = results_visible.then(|| self.search_hits(&query));
        let results = hits.as_deref().unwrap_or_default();
        let active = self
            .search_cursor
            .and_then(|index| results.get(index))
            .map(SearchHit::accessible_name);
        let search = TextInput::new("gallery-search-input", self.search.clone())
            .accessibility_label("Search for components")
            .combo_box(results_visible, active)
            .placeholder(if searching {
                "Type to find…"
            } else {
                "Find components"
            })
            .size(TextInputSize::M)
            .view(TextInputView::Clear)
            .start_content(
                h_flex().w(px(25.0)).justify_center().child(
                    Icon::new(IconName::Magnifier)
                        .size_14()
                        .color(theme.color.text_secondary),
                ),
            )
            .when(has_query, |search| {
                let label = "Clear search";
                search.end_content(
                    Tooltip::new(label)
                        .trigger(
                            "gallery-search-clear-tip",
                            Button::icon(
                                "gallery-search-clear",
                                Icon::new(IconName::Xmark).size(px(14.0)),
                            )
                            .accessibility_label(label)
                            .view(ButtonView::FlatSecondary)
                            .size(ButtonSize::S)
                            .on_click(cx.listener(
                                |this, _, window, cx| {
                                    this.reset_search(cx);
                                    this.reveal_selection = true;
                                    this.search.read(cx).focus_handle(cx).focus(window, cx);
                                },
                            )),
                        )
                        .placement(PopupPlacement::BottomEnd),
                )
            })
            .when(!compact && !searching && !has_query, |search| {
                let mac = cfg!(target_os = "macos");
                search.end_content(
                    h_flex()
                        .items_center()
                        .flex_shrink_0()
                        .gap(px(4.0))
                        .mx(px(5.0))
                        .text_variant(TextVariant::Caption2, &theme)
                        .text_color(if theme.mode.is_dark() {
                            theme.color.text_secondary
                        } else {
                            theme.color.text_primary
                        })
                        .child(
                            div()
                                .when(mac, |key| key.text_size(px(14.0)))
                                .child(if mac { "⌘" } else { "Ctrl" }),
                        )
                        .child("K"),
                )
            })
            .on_change(cx.listener(|this, _: &str, _, cx| {
                this.search_committed = false;
                this.search_cursor = None;
                this.search_scroll.set_offset(point(px(0.0), px(0.0)));
                cx.notify();
            }));
        let search = if compact {
            let mut input_theme = theme.clone();
            input_theme.typography.body_short.font_size = px(16.0);
            input_theme.typography.body_short.line_height = px(20.0);
            gravity_uikit::ThemeProvider::new(input_theme)
                .bg(gpui::transparent_black())
                .w_full()
                .child(search)
                .into_any_element()
        } else {
            search.into_any_element()
        };
        let search = div()
            .debug_selector(|| "gallery-search-field".into())
            .relative()
            .p(if compact { px(3.0) } else { px(1.0) })
            .rounded(theme.radius.m)
            .border_1()
            .border_color(theme.color.line_generic)
            .when(searching, |frame| {
                frame.bg(theme.color.base_background).child(
                    div()
                        .absolute()
                        .inset(px(-4.0))
                        .rounded(theme.radius.xl)
                        .border_2()
                        .border_color(theme.color.base_info_heavy),
                )
            })
            .child(search);

        let width = if compact {
            px(SIDEBAR_WIDTH)
        } else {
            self.sidebar_size.width(window)
        };
        let layout_style =
            (filtering && results.len() >= SEARCH_LAYOUT_THRESHOLD).then(|| SearchLayoutStyle {
                width: width.min(window.viewport_size().width),
                compact,
                title: TextVariant::BodyShort.metrics(&theme),
                title_family: theme.text_font_family(TextVariant::BodyShort),
                caption: TextVariant::Caption2.metrics(&theme),
                caption_family: theme.text_font_family(TextVariant::Caption2),
            });
        let layout = layout_style.as_ref().and_then(|style| {
            let geometry = self.search_cache.geometry.borrow();
            if !geometry
                .as_ref()
                .is_some_and(|geometry| geometry.style == *style)
            {
                self.search_cache.heights.borrow_mut().clear();
                return None;
            }
            geometry
                .as_ref()
                .filter(|geometry| {
                    hits.as_ref()
                        .is_some_and(|hits| Rc::ptr_eq(&geometry.hits, hits))
                })
                .cloned()
        });
        let (scroll, scrollbar) = if results_visible {
            (&self.search_scroll, &self.search_scrollbar)
        } else {
            (&self.sidebar_scroll, &self.sidebar_scrollbar)
        };
        let mounted = layout.map(|geometry| {
            geometry.mount(scroll, window.viewport_size().height, self.search_cursor)
        });
        let measure = layout_style.filter(|_| mounted.is_none()).zip(hits.clone());
        let reuse_below = (measure.is_some()
            && self.search_cursor.is_none()
            && scroll.offset().y == Pixels::ZERO)
            .then(|| window.viewport_size().height + SEARCH_OVERSCAN);
        let mut entries = v_flex()
            .when_some(measure, |entries, (style, hits)| {
                let geometry = self.search_cache.geometry.clone();
                let heights = self.search_cache.heights.clone();
                let scroll = scroll.clone();
                entries.on_children_prepainted(move |_, _, _| {
                    if let Some(new_geometry) = SearchGeometry::measure(
                        hits.clone(),
                        style.clone(),
                        &scroll,
                        &mut heights.borrow_mut(),
                    ) {
                        *geometry.borrow_mut() = Some(Rc::new(new_geometry));
                    }
                })
            })
            .id("gallery-navigation")
            .when(!results_visible, |entries| {
                entries
                    .role(gpui::Role::Tree)
                    .aria_label("Component navigation")
            })
            .when(results_visible, |entries| {
                entries.role(gpui::Role::ListBox).aria_label(if recent {
                    "Recently opened"
                } else {
                    "Search results"
                })
            })
            .flex_1()
            .min_h_0()
            .px(spacing::X3)
            .pb(spacing::X3)
            .overflow_y_scroll()
            .track_scroll(scroll);

        if filtering && results.is_empty() {
            entries = entries.child(
                v_flex()
                    .items_center()
                    .text_center()
                    .gap(spacing::X1)
                    .pt(spacing::X5)
                    .px(spacing::X2)
                    .child(Text::new("No components found").variant(TextVariant::Subheader1))
                    .child(
                        Text::new("Find components by name or path.")
                            .variant(TextVariant::Caption2)
                            .color(TextColor::Secondary),
                    ),
            );
        }
        if recent {
            let heading = h_flex()
                .group("gallery-recent-heading")
                .h(px(28.0))
                .flex_shrink_0()
                .justify_between()
                .items_center()
                .child(
                    Text::new("RECENTLY OPENED")
                        .variant(TextVariant::Caption2)
                        .color(TextColor::Secondary)
                        .weight(gpui::FontWeight::BOLD),
                );
            entries = entries.child(heading.when(!results.is_empty(), |heading| {
                let label = "Clear recently opened items";
                heading.child(
                    div()
                        .opacity(0.0)
                        .group_hover("gallery-recent-heading", |button| button.opacity(1.0))
                        .child(
                            Button::icon("gallery-clear-recent", IconName::TrashBin)
                                .accessibility_label(label)
                                .view(ButtonView::Flat)
                                .size(ButtonSize::Xs)
                                .focusable(false)
                                .tooltip(move |window, cx| Tooltip::new(label).build(window, cx))
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.recent_sections.truncate(1);
                                    this.search_cursor = None;
                                    if this.search.read(cx).is_focused(window) {
                                        window.blur(cx);
                                    }
                                    this.reveal_selection = true;
                                    cx.notify();
                                })),
                        ),
                )
            }));
        }
        if results_visible {
            entries = entries.children(self.search_results(
                results.iter().copied(),
                &query,
                mounted.as_ref(),
                reuse_below,
                cx,
            ));
        }
        let components: Vec<_> = groups
            .iter()
            .map(|(group, _)| *group)
            .filter(|group| *group != FOUNDATIONS)
            .collect();
        let mut expand_all = Some(components);
        let mut focused_row = None;
        let tree_size = gpui::size(width, window.viewport_size().height);
        let resized = !results_visible
            && self
                .tree_size
                .replace(tree_size)
                .is_some_and(|old| old != tree_size);
        let reveal_active = |index: usize| {
            self.reveal_selection
                || (resized
                    && scroll.bounds_for_item(index).is_some_and(|row| {
                        let viewport = scroll.bounds();
                        let offset = scroll.offset().y;
                        row.top() + offset >= viewport.top()
                            && row.bottom() + offset <= viewport.bottom()
                    }))
        };
        let (expand_focus, expanding) =
            keyed_focus_handle("gallery-expand-groups-focus".into(), window, cx);
        let navigating = !expanding
            && self.focused_row.is_some()
            && self.sidebar_focus.contains_focused(window, cx);
        let mut tree_rows = Vec::new();
        for &(group, ref items) in groups {
            if group != FOUNDATIONS
                && let Some(components) = expand_all.take()
            {
                let expanded = components
                    .iter()
                    .all(|group| self.open_groups.contains(group));
                let label = if expanded {
                    "Collapse all"
                } else {
                    "Expand all"
                };
                let icon = if expanded {
                    IconName::ChevronsCollapseVertical
                } else {
                    IconName::ChevronsExpandVertical
                };
                entries = entries.child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .px(spacing::X2)
                        .pt(spacing::X3)
                        .pb(spacing::X1)
                        .child(
                            Text::new("COMPONENTS")
                                .variant(TextVariant::Caption2)
                                .color(TextColor::Secondary)
                                .weight(gpui::FontWeight::SEMIBOLD),
                        )
                        .child(
                            Button::icon(
                                "gallery-expand-groups",
                                Icon::new(icon).size_16().color(theme.color.text_secondary),
                            )
                            .with_focus_handle(expand_focus.clone())
                            .accessibility_label(label)
                            .view(ButtonView::Flat)
                            .size(ButtonSize::Xs)
                            .tooltip(move |window, cx| Tooltip::new(label).build(window, cx))
                            .on_click(cx.listener(
                                move |this, _, _, cx| {
                                    if expanded {
                                        this.open_groups.retain(|group| *group == FOUNDATIONS);
                                    } else {
                                        this.open_groups.extend(components.iter().copied());
                                    }
                                    cx.notify();
                                },
                            )),
                        ),
                );
            }
            let open = self.open_groups.contains(group);
            let group_id = ElementId::Name(format!("gallery-group-{group}").into());
            let (focus, focused) = keyed_focus_handle(group_id.clone(), window, cx);
            tree_rows.push((TreeRow::Group(group), focus.clone()));
            if focused {
                focused_row = Some(TreeRow::Group(group));
            }
            let contains_selection = !open && items.iter().any(|item| item.id == self.selected);
            let focus = focus.tab_stop(focused || (!navigating && contains_selection));
            entries = entries.child(keyboard_focus_ring(
                tree_row()
                    .id(group_id)
                    .role(gpui::Role::TreeItem)
                    .aria_label(group)
                    .aria_level(1)
                    .aria_expanded(open)
                    .when(focused && self.focused_row != focused_row, |row| {
                        row.child(reveal_tree_row(scroll))
                    })
                    .pl(px(8.0))
                    .track_focus(&focus)
                    .cursor_pointer()
                    .hover(|style| style.bg(theme.color.base_simple_hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if !this.open_groups.remove(group) {
                            this.open_groups.insert(group);
                        }
                        cx.notify();
                    }))
                    .child(tree_icon(
                        Icon::new(if open {
                            IconName::ChevronDown
                        } else {
                            IconName::ChevronRight
                        })
                        .color(theme.color.text_secondary),
                    ))
                    .child(tree_icon(
                        Icon::new(IconName::Folder).color(theme.color.text_misc),
                    ))
                    .child(tree_label(group, false)),
                &focus,
                theme.color.line_focus,
                px(0.0),
                window,
                cx,
            ));
            if !open {
                continue;
            }
            for &item in items {
                let examples = item.examples();
                let has_examples = !examples.is_empty();
                let examples_open = self.open_examples.contains(item.id);
                let active =
                    item.id == self.selected && (self.selected_example.is_none() || !examples_open);
                let id = ElementId::Name(item.id.into());
                let (focus, focused) = keyed_focus_handle(id.clone(), window, cx);
                let row = TreeRow::Section {
                    id: item.id,
                    group,
                    has_examples,
                };
                tree_rows.push((row, focus.clone()));
                if focused {
                    focused_row = Some(row);
                }
                let reveal = (active
                    && reveal_active(tree_rows.len() - 1 + usize::from(expand_all.is_none())))
                    || (focused && self.focused_row != focused_row);
                entries = entries.child(keyboard_focus_ring(
                    tree_row()
                        .id(id)
                        .role(gpui::Role::TreeItem)
                        .aria_label(item.title)
                        .aria_level(2)
                        .aria_selected(active)
                        .when(has_examples, |row| row.aria_expanded(examples_open))
                        .when(reveal, |row| row.child(reveal_tree_row(scroll)))
                        .track_focus(&focus.clone().tab_stop(focused || (!navigating && active)))
                        .pl(if has_examples { px(8.0) } else { px(22.0) })
                        .cursor_pointer()
                        .when(active, |row| {
                            row.bg(theme.color.base_selection).text_color(gpui::white())
                        })
                        .when(!active, |row| {
                            row.hover(|style| style.bg(theme.color.base_simple_hover))
                        })
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.select(item.id, item.group, None, window, cx)
                        }))
                        .when(has_examples, |row| {
                            row.child(
                                div()
                                    .id("toggle-examples")
                                    .w(px(12.0))
                                    .pt(px(3.0))
                                    .flex_shrink_0()
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        if !this.open_examples.remove(item.id) {
                                            this.open_examples.insert(item.id);
                                        }
                                        cx.stop_propagation();
                                        cx.notify();
                                    }))
                                    .child(
                                        Icon::new(if examples_open {
                                            IconName::ChevronDown
                                        } else {
                                            IconName::ChevronRight
                                        })
                                        .size(px(12.0))
                                        .color(
                                            if active {
                                                gpui::rgb(0xffffff)
                                            } else {
                                                theme.color.text_secondary
                                            },
                                        ),
                                    ),
                            )
                        })
                        .child(tree_icon(
                            Icon::new(if group == FOUNDATIONS {
                                IconName::FileText
                            } else {
                                IconName::LayoutCells
                            })
                            .color(if active {
                                gpui::rgb(0xffffff)
                            } else if group == FOUNDATIONS {
                                theme.color.text_warning_heavy
                            } else {
                                theme.color.base_info_heavy
                            }),
                        ))
                        .child(tree_label(item.title, active)),
                    &focus,
                    theme.color.line_focus,
                    px(0.0),
                    window,
                    cx,
                ));
                if !examples_open {
                    continue;
                }
                for example in examples {
                    let active =
                        self.selected == item.id && self.selected_example == Some(example.id);
                    let row = TreeRow::Example {
                        section: item.id,
                        group,
                        id: example.id,
                    };
                    let id = ElementId::Name(format!("{}-example-{}", item.id, example.id).into());
                    let (focus, focused) = keyed_focus_handle(id.clone(), window, cx);
                    tree_rows.push((row, focus.clone()));
                    if focused {
                        focused_row = Some(row);
                    }
                    let reveal = (active
                        && reveal_active(tree_rows.len() - 1 + usize::from(expand_all.is_none())))
                        || (focused && self.focused_row != focused_row);
                    entries = entries.child(keyboard_focus_ring(
                        tree_row()
                            .id(id)
                            .role(gpui::Role::TreeItem)
                            .aria_label(example.title)
                            .aria_level(3)
                            .aria_selected(active)
                            .when(reveal, |row| row.child(reveal_tree_row(scroll)))
                            .track_focus(
                                &focus.clone().tab_stop(focused || (!navigating && active)),
                            )
                            .when(active, |row| row.debug_selector(|| "selected-story".into()))
                            .pl(px(44.0))
                            .cursor_pointer()
                            .when(active, |row| {
                                row.bg(theme.color.base_selection).text_color(gpui::white())
                            })
                            .when(!active, |row| {
                                row.hover(|style| style.bg(theme.color.base_simple_hover))
                            })
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.select(item.id, group, Some(example.id), window, cx);
                            }))
                            .child(tree_icon(Icon::new(IconName::Bookmark).color(if active {
                                gpui::rgb(0xffffff)
                            } else {
                                theme.color.text_link
                            })))
                            .child(tree_label(example.title, active)),
                        &focus,
                        theme.color.line_focus,
                        px(0.0),
                        window,
                        cx,
                    ));
                }
            }
        }

        self.focused_row = focused_row;
        if !compact || self.navigation_open {
            self.reveal_selection = false;
        }
        v_flex()
            .w(width)
            .h_full()
            .track_focus(&self.sidebar_focus)
            .when(!tree_rows.is_empty(), |sidebar| {
                sidebar.on_key_down(cx.listener(move |this, event, window, cx| {
                    this.navigate_tree(event, &tree_rows, window, cx);
                }))
            })
            .bg(theme.color.base_generic_ultralight)
            .flex_shrink_0()
            .when(compact, |sidebar| sidebar.pt(px(TITLEBAR_HEIGHT)))
            .when(!compact, |sidebar| {
                sidebar.border_r_1().border_color(theme.color.line_generic)
            })
            .child(
                v_flex()
                    .gap(spacing::X4)
                    .p(spacing::X3)
                    .child(
                        h_flex()
                            .gap(spacing::X2)
                            .items_start()
                            .px(spacing::X2)
                            .child(
                                img(ImageSource::Resource(Resource::Embedded(
                                    GALLERY_LOGO.into(),
                                )))
                                .size(px(32.0)),
                            )
                            .child(
                                v_flex()
                                    .flex_1()
                                    .text_color(gpui::rgba(if theme.mode.is_dark() {
                                        0xffffffd9
                                    } else {
                                        0x000000d9
                                    }))
                                    .child(
                                        Text::new("Gravity UI")
                                            .variant(TextVariant::Header2)
                                            .inherit_color(),
                                    )
                                    .child(
                                        Text::new(format!(
                                            "UIKit v{}",
                                            gravity_uikit::GRAVITY_UI_VERSION
                                        ))
                                        .variant(TextVariant::Body2)
                                        .color(TextColor::Secondary),
                                    ),
                            )
                            .when(compact, |brand| {
                                brand.child(
                                    Button::new("gallery-close-navigation")
                                        .label("Close")
                                        .view(ButtonView::Flat)
                                        .size(ButtonSize::S)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.navigation_open = false;
                                            cx.notify();
                                        })),
                                )
                            }),
                    )
                    .child(search),
            )
            .child(viewport::scroll_pane(entries, scroll, scrollbar, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn section_ids(query: &str) -> Vec<&'static str> {
        matching_sections(query)
            .into_iter()
            .map(|item| item.id)
            .collect()
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn reveal_includes_the_last_line_of_a_wrapped_story(cx: &mut gpui::TestAppContext) {
        cx.update(gravity_uikit::init);
        cx.update(gravity_uikit::text_input::init);
        let (gallery, cx) =
            cx.add_window_view(|window, cx| Gallery::new(crate::Options::default(), window, cx));
        cx.simulate_resize(gpui::size(px(890.0), px(540.0)));
        cx.run_until_parked();
        let route = crate::component_docs::storybook_path(
            "/story/components-inputs-select--with-custom-renderer-and-tooltip-at-disabled-item",
        )
        .unwrap();
        cx.update(|window, cx| {
            gallery.update(cx, |gallery, cx| {
                route.open(gallery, window, cx);
                cx.notify();
            })
        });
        cx.run_until_parked();
        let assert_visible = |cx: &mut gpui::VisualTestContext| {
            let row = cx.debug_bounds("selected-story").unwrap();
            let viewport = cx.update(|_, cx| gallery.read(cx).sidebar_scroll.bounds());
            assert!(row.size.height > px(28.0));
            assert!(
                row.top() >= viewport.top() && row.bottom() <= viewport.bottom(),
                "{row:?} {viewport:?}"
            );
        };
        assert_visible(cx);
        cx.simulate_resize(gpui::size(px(890.0), px(420.0)));
        cx.run_until_parked();
        assert_visible(cx);
        cx.update(|window, cx| {
            gallery
                .read(cx)
                .sidebar_scroll
                .set_offset(point(px(0.0), px(0.0)));
            window.refresh();
        });
        cx.run_until_parked();
        cx.simulate_resize(gpui::size(px(890.0), px(500.0)));
        cx.run_until_parked();
        cx.update(|_, cx| assert_eq!(gallery.read(cx).sidebar_scroll.offset().y, px(0.0)));
    }

    #[gpui::test]
    fn tree_tab_skips_unselected_rows_and_returns_to_visible_parent(cx: &mut gpui::TestAppContext) {
        cx.update(gravity_uikit::init);
        cx.update(gravity_uikit::text_input::init);
        let (gallery, cx) =
            cx.add_window_view(|window, cx| Gallery::new(crate::Options::default(), window, cx));
        cx.simulate_resize(gpui::size(px(1024.), px(600.)));
        cx.update(|window, cx| {
            gallery.update(cx, |page, cx| {
                page.select("button", "Inputs", Some("pin"), window, cx);
                window.focus(&page.content_focus, cx);
            })
        });
        cx.run_until_parked();
        let tab = |cx: &mut gpui::VisualTestContext, backwards| {
            cx.update(|window, cx| gravity_uikit::overlay::traverse_focus(window, cx, backwards));
            cx.run_until_parked();
            cx.read(|cx| gallery.read(cx).focused_row)
        };
        assert!(matches!(
            tab(cx, true),
            Some(TreeRow::Example { id: "pin", .. })
        ));
        assert!(tab(cx, true).is_none());
        assert!(matches!(
            tab(cx, false),
            Some(TreeRow::Example { id: "pin", .. })
        ));
        cx.simulate_keystrokes("up");
        cx.run_until_parked();
        assert!(matches!(
            cx.read(|cx| gallery.read(cx).focused_row),
            Some(TreeRow::Example { id: "width", .. })
        ));
        assert!(tab(cx, false).is_none());
        assert!(matches!(
            tab(cx, true),
            Some(TreeRow::Example { id: "pin", .. })
        ));
        cx.simulate_keystrokes("left left");
        cx.run_until_parked();
        assert!(tab(cx, false).is_none());
        assert!(matches!(
            tab(cx, true),
            Some(TreeRow::Section { id: "button", .. })
        ));
        cx.simulate_keystrokes("left left");
        cx.run_until_parked();
        assert!(tab(cx, false).is_none());
        assert!(matches!(tab(cx, true), Some(TreeRow::Group("Inputs"))));
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn tree_group_arrows_toggle_descendants_without_changing_selection(
        cx: &mut gpui::TestAppContext,
    ) {
        cx.update(gravity_uikit::init);
        cx.update(gravity_uikit::text_input::init);
        let (gallery, cx) =
            cx.add_window_view(|window, cx| Gallery::new(crate::Options::default(), window, cx));
        cx.simulate_resize(gpui::size(px(1024.), px(600.)));
        cx.simulate_accessibility_activation();
        cx.run_until_parked();
        cx.update(|window, cx| window.focus(&gallery.read(cx).sidebar_focus.clone(), cx));
        cx.simulate_keystrokes("left left down");
        for (key, open, children) in [
            ("right", true, false),
            ("right", true, true),
            ("left", false, true),
            ("left", false, false),
            ("right", true, false),
        ] {
            cx.simulate_keystrokes(key);
            cx.run_until_parked();
            cx.update(|window, cx| {
                let page = gallery.read(cx);
                assert!(matches!(page.focused_row, Some(TreeRow::Group("Inputs"))));
                assert_eq!(page.selected, "overview");
                assert_eq!(page.open_groups.contains("Inputs"), open);
                assert_eq!(page.open_examples.contains("button"), children);
                assert_eq!(page.open_examples.contains("text_input"), children);
                assert!(!page.open_examples.contains("colors"));
                let tree = window.debug_a11y_tree_json().unwrap();
                assert!(tree.contains(r#""role": "Tree""#));
                assert!(tree.contains(r#""role": "TreeItem""#));
                assert_eq!(tree.contains(r#""label": "Pin""#), open && children);
            });
        }
    }

    #[cfg(debug_assertions)]
    #[gpui::test]
    fn search_exposes_highlighted_path(cx: &mut gpui::TestAppContext) {
        cx.update(gravity_uikit::init);
        cx.update(gravity_uikit::text_input::init);
        let (_, cx) =
            cx.add_window_view(|window, cx| Gallery::new(crate::Options::default(), window, cx));
        cx.simulate_resize(gpui::size(px(1024.), px(600.)));
        cx.simulate_accessibility_activation();
        let tree = |cx: &mut gpui::VisualTestContext| {
            cx.run_until_parked();
            cx.update(|window, _| window.debug_a11y_tree_json())
                .unwrap()
        };
        let initial = tree(cx);
        assert!(initial.contains(r#""role": "EditableComboBox""#));
        assert!(initial.contains(r#""label": "Search for components""#));
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-k"
        } else {
            "ctrl-k"
        });
        assert!(tree(cx).contains(r#""label": "Recently opened""#));
        cx.simulate_keystrokes("b u t t o n home");
        let results = tree(cx);
        assert!(results.contains(r#""role": "ListBoxOption""#));
        assert!(results.contains(r#""label": "Search results""#));
        assert!(results.contains(r#""description": "Components / Inputs / Button / Docs""#));
        cx.simulate_keystrokes("down");
        assert!(!tree(cx).contains(r#""description": "Components / Inputs / Button / Docs""#));
        cx.simulate_keystrokes("enter");
        assert!(!tree(cx).contains(r#""label": "Search results""#));
    }

    #[gpui::test]
    fn recent_search_keeps_docs_and_the_latest_story_separate(cx: &mut gpui::TestAppContext) {
        cx.update(gravity_uikit::init);
        cx.update(gravity_uikit::text_input::init);
        let (gallery, cx) =
            cx.add_window_view(|window, cx| Gallery::new(crate::Options::default(), window, cx));
        cx.simulate_resize(gpui::size(px(1024.0), px(600.0)));
        cx.update(|window, cx| {
            gallery.update(cx, |gallery, cx| {
                for example in [Some("default"), None, Some("pin")] {
                    gallery.select("button", "Inputs", example, window, cx);
                }
                let hits = gallery.search_hits("");
                assert_eq!(hits.len(), 3);
                assert_eq!(hits[0].example.unwrap().id, "pin");
                assert_eq!(hits[1].section.id, "button");
                assert_eq!(hits[1].title(), "Docs");
            })
        });
        #[cfg(debug_assertions)]
        assert_eq!(
            cx.debug_bounds("gallery-search-field").unwrap().size.height,
            px(32.0)
        );
        let shortcut = if cfg!(target_os = "macos") {
            "cmd-k"
        } else {
            "ctrl-k"
        };
        for expected in [None, Some("pin")] {
            cx.simulate_keystrokes(shortcut);
            cx.simulate_keystrokes("home down enter");
            cx.update(|_, cx| {
                let gallery = gallery.read(cx);
                assert_eq!(gallery.selected, "button");
                assert_eq!(gallery.selected_example, expected);
            });
        }
    }

    #[gpui::test]
    fn search_heights_survive_reordering_and_reset_on_resize(cx: &mut gpui::TestAppContext) {
        cx.update(gravity_uikit::init);
        cx.update(gravity_uikit::text_input::init);
        let (gallery, cx) =
            cx.add_window_view(|window, cx| Gallery::new(crate::Options::default(), window, cx));
        cx.simulate_resize(gpui::size(px(1024.0), px(600.0)));
        cx.run_until_parked();
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-k"
        } else {
            "ctrl-k"
        });
        let edges = |cx: &mut gpui::VisualTestContext| {
            cx.update(|_, cx| {
                gallery
                    .read(cx)
                    .search_cache
                    .geometry
                    .borrow()
                    .as_ref()
                    .unwrap()
                    .edges
                    .clone()
            })
        };
        cx.simulate_keystrokes("t");
        let initial = edges(cx);
        cx.update(|_, cx| {
            gallery.update(cx, |gallery, cx| {
                gallery.search_cache.geometry.borrow_mut().take();
                gallery.search_cursor = Some(0);
                cx.notify();
            })
        });
        cx.run_until_parked();
        assert_eq!(
            edges(cx),
            initial,
            "offscreen measurements must match fully rendered rows"
        );
        cx.simulate_keystrokes("backspace e backspace t");
        assert_eq!(edges(cx), initial);
        cx.simulate_keystrokes("end");
        cx.run_until_parked();
        cx.update(|_, cx| assert!(gallery.read(cx).search_scroll.offset().y < px(-100.0)));
        cx.simulate_resize(gpui::size(px(540.0), px(600.0)));
        cx.run_until_parked();
        cx.simulate_keystrokes(if cfg!(target_os = "macos") {
            "cmd-k"
        } else {
            "ctrl-k"
        });
        cx.run_until_parked();
        cx.update(|_, cx| {
            assert!(
                gallery
                    .read(cx)
                    .search_cache
                    .geometry
                    .borrow()
                    .as_ref()
                    .unwrap()
                    .style
                    .compact
            )
        });
    }

    #[test]
    fn repeated_queries_reuse_hits_until_the_query_changes() {
        let mut cache = SearchCache::default();
        let loading = cache.hits("Button / Loading");
        assert_eq!(loading[0].example.unwrap().id, "loading");
        assert!(Rc::ptr_eq(&loading, &cache.hits("Button / Loading")));

        let pin = cache.hits("Button / Pin");
        assert_eq!(pin[0].example.unwrap().id, "pin");
        assert!(!Rc::ptr_eq(&loading, &pin));
        assert!(Rc::ptr_eq(&pin, &cache.hits("Button / Pin")));
    }

    #[test]
    fn compact_path_preserves_the_active_story_when_space_runs_out() {
        let path = "Components / Utils / ClipboardButton / With Custom Icon Position";
        let title = "With Custom Icon Position";
        for expected in [
            path,
            "Utils / ClipboardButton / With Custom Icon Position",
            "ClipboardButton / With Custom Icon Position",
            title,
        ] {
            assert_eq!(
                compact_path(path, title, |label| label.len() <= expected.len()),
                expected
            );
        }
        assert_eq!(
            compact_path(
                "Foundations / Typography / Word Break",
                "Typography / Word Break",
                |_| false
            ),
            "Typography / Word Break"
        );
    }

    #[test]
    fn search_can_target_a_component_example() {
        for (query, section, example) in [
            ("button loa", "button", "loading"),
            ("Button / Loading", "button", "loading"),
            (
                "Components / Inputs / Button / Loading",
                "button",
                "loading",
            ),
            (
                "Components / Data Display / Accordion / Default",
                "accordion",
                "default",
            ),
            (
                "Components / Feedback / Alert / Content Width",
                "alert",
                "content-width",
            ),
            (
                "Components / Utils / ArrowToggle / Interactive",
                "arrow_toggle",
                "interactive",
            ),
            (
                "Components / Utils / HelpMark / With Controls",
                "help_mark",
                "with-controls",
            ),
            (
                "Components / Navigation / Toc / With Links",
                "toc",
                "with-links",
            ),
            (
                "Components / Utils / ClipboardButton / With Custom Icon Position",
                "clipboard_button",
                "with-custom-icon-position",
            ),
            (
                "Components / Utils / ClipboardIcon / Error",
                "clipboard_icon",
                "error",
            ),
            ("FileDropZone / Errors", "file_drop_zone", "errors"),
            ("FilePreview / Collage", "file_preview", "collage"),
            ("ColorPicker / With Alpha", "color_picker", "with-alpha"),
            ("Palette / Single Select", "palette", "single-select"),
            (
                "SegmentedRadioGroup / Showcase",
                "segmented_radio_group",
                "showcase-story",
            ),
            ("ThemeProvider / Scoped", "theme_provider", "scoped"),
            ("Colors / Private", "colors", "private"),
            ("Typography / Fonts", "typography", "fonts"),
            ("Hooks / useDropZone / Default", "drop_zone", "default"),
            (
                "Hooks / useCollapseChildren / Showcase",
                "collapse_children",
                "showcase-story",
            ),
            (
                "Hooks / useColorGenerator / Default",
                "color_generator",
                "default",
            ),
            ("Hooks / useFileInput / Default", "file_input", "default"),
            (
                "Hooks / useAsyncActionHandler / Showcase",
                "async_action",
                "showcase",
            ),
            (
                "Branding / Palette Generator / Default",
                "branding_palette",
                "default",
            ),
            (
                "Legacy / List / Item / Selected",
                "legacy_list_item",
                "selected",
            ),
            (
                "Legacy / DropdownMenu / With nested items",
                "dropdown_menu",
                "with-nested-items",
            ),
            (
                "Legacy / Table / HOC With Table Sorting",
                "table",
                "hoc-with-table-sorting",
            ),
            (
                "Legacy / TableColumnSetup / With Sticky Columns",
                "table_column_setup",
                "with-sticky-columns",
            ),
            ("Legacy / Menu / Item Active", "legacy_menu", "item-active"),
            ("Components / Layout / Col / Dynamic", "col", "dynamic"),
            (
                "Components / Layout / Row / Zero Spacings",
                "row",
                "zero-spacings",
            ),
            ("Card / Selection Type", "card", "selection-type"),
            ("Action Tooltip / Hotkey", "action_tooltip", "hotkey"),
            ("Checkbox / Indeterminate", "checkbox", "indeterminate"),
            (
                "Breadcrumbs / Mutable Content",
                "breadcrumbs",
                "mutable-content",
            ),
            (
                "Components / Data Display / List / Focus Owner",
                "list",
                "focus-owner",
            ),
            (
                "Components / Data Display / List / Drag and drop integrations / Dnd Kit Virtualized",
                "list",
                "dnd-kit-virtualized",
            ),
            (
                "Components / Data Display / ListItemView / Drag Handle",
                "list_item_view",
                "drag-handle",
            ),
            ("Icon / Size", "icon", "size"),
            (
                "Text / Label With Controlled Focus",
                "text",
                "label-with-controlled-focus",
            ),
            (
                "PlaceholderContainer / Custom Max Width",
                "placeholder_container",
                "custom-max-width",
            ),
            ("Link / Showcase", "link", "showcase"),
            ("Pagination / Pages Set", "pagination", "pages-set"),
            (
                "Stepper / Interactive Showcase",
                "stepper",
                "interactive-showcase",
            ),
            ("TabList / Content Overflow", "tabs", "content-overflow"),
            ("Tabs / Content Overflow", "tabs", "content-overflow"),
            ("Toc / With Links", "toc", "with-links"),
            ("Dialog / Showcase", "dialog", "showcase"),
            ("Drawer / Disable Portal", "drawer", "disable-portal"),
            ("Loader / Size", "loader", "size"),
            ("Menu / Inside Popup", "menu", "inside-popup"),
            ("Modal / Default", "modal", "default"),
            ("Number Input / Min Max", "number_input", "min-max"),
            ("Overlay / Table", "overlay", "table"),
            (
                "Password Input / With Generate Random Value",
                "password_input",
                "with-generate-random-value",
            ),
            ("Pin Input / With Label", "pin_input", "with-label"),
            ("Popover / Focus Management", "popover", "focus-management"),
            ("Popup / Position", "popup", "position"),
            ("Progress / Color Stops", "progress", "color-stops"),
            ("Radio / Checked", "radio", "checked"),
            ("Radio Group / Direction", "radio_group", "direction"),
            ("Select / With Custom Popup", "select", "with-custom-popup"),
            ("Sheet / With Menu Showcase", "sheet", "with-menu-showcase"),
            (
                "Components / Feedback / Skeleton / Animations / Pulse",
                "skeleton",
                "animations-pulse",
            ),
            ("Slider / Showcase", "slider", "showcase"),
            ("Spin / Custom", "spin", "custom"),
            ("Lab / Suggest / Custom Input", "suggest", "custom-input"),
            ("Switch / Loading", "switch", "loading"),
            (
                "Text Area / Inside Disclosure",
                "text_area",
                "inside-disclosure",
            ),
            ("Text Input / Custom Theme", "text_input", "custom-theme"),
            (
                "Toaster / Toast (Playground)",
                "toaster",
                "toast-playground",
            ),
            ("Tooltip / Delay Group", "tooltip", "delay-group"),
        ] {
            let hits = matching_examples(query);
            assert_eq!(hits[0].section.id, section, "{query}");
            assert_eq!(hits[0].example.unwrap().id, example, "{query}");
        }
        assert!(matching_examples("button XYZ").is_empty());
    }

    #[test]
    fn search_finds_stories_by_name_and_unordered_path_words() {
        for (query, section, example) in [
            (
                "with sticky columns",
                "table_column_setup",
                "with-sticky-columns",
            ),
            ("load more items", "legacy_list", "with-loading-more-items"),
            ("drag handle", "list_item_view", "drag-handle"),
            ("with links toc", "toc", "with-links"),
            ("loading button", "button", "loading"),
        ] {
            let first = search_matches(query).into_iter().next().unwrap();
            assert_eq!(first.section.id, section, "{query}");
            assert_eq!(first.example.unwrap().id, example, "{query}");
        }
        let hits = search_matches("button");
        assert_eq!(hits[0].section.id, "button");
        assert!(hits[0].example.is_none());
        assert_eq!(hits[1].example.unwrap().title, "More Button");
        assert_eq!(hits[2].section.id, "clipboard_button");
        assert!(hits[2].example.is_none());
        assert_eq!(hits[3].example.unwrap().title, "More Button Omit");
        assert!(
            search_matches("radio")
                .iter()
                .all(|hit| hit.example.is_none())
        );
    }

    #[test]
    fn search_ranks_exact_component_names_first() {
        assert_eq!(&section_ids("tooltip")[..2], ["tooltip", "action_tooltip"]);
        assert_eq!(&section_ids("USER")[..2], ["user", "user_label"]);
        assert_eq!(section_ids("textinput").first(), Some(&"text_input"));
        assert_eq!(section_ids("overlays / tooltip").first(), Some(&"tooltip"));
        assert!(section_ids("Components / Inputs").contains(&"checkbox"));
    }

    #[test]
    fn search_finds_component_names_with_a_single_typo() {
        for query in ["swtch", "switvh", "switcch"] {
            assert_eq!(section_ids(query).first(), Some(&"switch"));
        }
        assert!(!section_ids("swt").contains(&"switch"));
        assert!(section_ids("///").is_empty());
    }

    #[test]
    fn search_highlights_the_matching_letters_around_a_typo() {
        let mut ranges = Vec::new();
        highlight_matching_title("Switch", "swtch", &mut ranges);
        assert_eq!(ranges, [0..1, 1..2, 3..4, 4..5, 5..6]);
    }
}
