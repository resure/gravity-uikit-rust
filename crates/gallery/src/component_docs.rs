use std::{collections::BTreeMap, ops::Range, sync::LazyLock};

use gpui::{
    AnyElement, App, Div, FontStyle, FontWeight, Hsla, Pixels, ScrollHandle, SharedString,
    StyledText, TextRun, WeakEntity, Window, canvas, div, font, img, point, prelude::*, px,
};
use gravity_uikit::{
    ActiveTheme, Button, ButtonSize, ButtonView, Icon, IconName, Text, TextStyled, TextVariant,
    Tooltip, copy_text, h_flex,
    theme::{Theme, direction, spacing},
    typography::{selectable_styled_links_with_hover, selectable_styled_text},
    v_flex,
};
use serde::Deserialize;

use super::{Gallery, rust_examples, sections, viewport::focusable_button};

#[path = "docs_rust.rs"]
mod rust;
#[path = "docs_source.rs"]
mod source;
#[path = "docs_table.rs"]
mod table;

pub(super) const CODE_LINE_HEIGHT: Pixels = px(19.0);

pub(super) fn rust_dialog_code(
    id: &str,
    code: &'static str,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let theme = cx.theme().clone();
    source::Source { code }.code_block(id, &theme, source::CodeSurface::Dialog, window, cx)
}

pub(super) fn rust_code(id: &str, code: &'static str, window: &mut Window, cx: &mut App) -> Div {
    let theme = cx.theme().clone();
    source::Source { code }.code_block(id, &theme, source::CodeSurface::Inline, window, cx)
}

#[derive(Deserialize)]
pub(crate) struct Run {
    text: String,
    #[serde(default)]
    bold: bool,
    #[serde(default)]
    italic: bool,
    #[serde(default)]
    code: bool,
    href: Option<String>,
}

#[derive(Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub(crate) enum Block {
    Heading {
        level: u8,
        runs: Vec<Run>,
        anchor: Option<String>,
    },
    Paragraph {
        runs: Vec<Run>,
    },
    List {
        ordered: bool,
        items: Vec<Vec<Run>>,
        #[serde(default)]
        depth: usize,
        #[serde(default = "first_item")]
        start: usize,
    },
    Table {
        rows: Vec<Vec<Vec<Run>>>,
        #[serde(default)]
        align: Vec<Vec<table::CellAlign>>,
    },
    Quote {
        runs: Vec<Run>,
    },
    Rule,
    Image {
        src: String,
        alt: String,
    },
    Story {
        id: String,
        title: Option<String>,
        #[serde(default)]
        centered: bool,
        #[serde(default)]
        extra_top: u16,
        #[serde(default)]
        extra_bottom: u16,
    },
}

fn first_item() -> usize {
    1
}

static PAGES: LazyLock<BTreeMap<String, Vec<Block>>> = LazyLock::new(|| {
    serde_json::from_str(include_str!("../../../assets/gravity/uikit-docs.json"))
        .expect("valid pinned Storybook docs")
});

#[derive(Deserialize, PartialEq, Eq, Debug)]
struct Route {
    section: String,
    example: Option<String>,
}

static ROUTES: LazyLock<BTreeMap<String, Route>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(
        "../../../assets/gravity/uikit-doc-routes.json"
    ))
    .expect("valid pinned Storybook routes")
});
const STORYBOOK_URL: &str = "https://preview.gravity-ui.com/uikit/";

pub(crate) fn page(section: &str) -> Option<&'static [Block]> {
    PAGES.get(section).map(Vec::as_slice)
}

pub(crate) struct Document {
    pub(crate) blocks: &'static [Block],
    pub(crate) gallery: WeakEntity<Gallery>,
    pub(crate) scroll: ScrollHandle,
    pub(crate) anchor: Option<String>,
}

#[derive(PartialEq, Eq, Debug)]
enum LinkTarget {
    Anchor(String),
    Page(GalleryRoute),
    External(String),
}

#[derive(Clone, Copy)]
pub(super) enum StorybookLink {
    Manager,
    Isolation,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct GalleryRoute {
    section: &'static str,
    example: Option<&'static str>,
    anchor: Option<String>,
}

impl GalleryRoute {
    pub(super) fn section(section: &'static str) -> Self {
        Self {
            section,
            example: None,
            anchor: None,
        }
    }

    pub(super) fn open(
        &self,
        gallery: &mut Gallery,
        window: &mut Window,
        cx: &mut gpui::Context<Gallery>,
    ) {
        if let Some(section) = sections::all()
            .into_iter()
            .find(|item| item.id == self.section)
        {
            gallery.select(section.id, section.group, self.example, window, cx);
            gallery.content_scroll.set_offset(point(px(0.0), px(0.0)));
            gallery.reveal_selection = true;
            gallery.set_docs_anchor(self.anchor.clone());
        }
    }
}

struct Page<'a> {
    section: &'static str,
    theme: &'a Theme,
    rtl: bool,
    gallery: &'a WeakEntity<Gallery>,
}

impl Page<'_> {
    fn rust_button(
        &self,
        id: &str,
        source: rust_examples::RustExample,
        full: bool,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let gallery = self.gallery.clone();
        let button = Button::new(format!("{id}-view-rust"))
            .label(if full {
                "Full Rust source"
            } else {
                "View Rust"
            })
            .label_variant(TextVariant::Caption2)
            .view(ButtonView::FlatInfo)
            .size(ButtonSize::M)
            .on_click(move |_, _, cx| {
                let _ = gallery.update(cx, |gallery, cx| {
                    gallery.show_rust_example(source, full, cx)
                });
            });
        focusable_button(format!("{id}-view-rust-focus"), button, window, cx)
    }

    fn heading_link(
        &self,
        id: &str,
        anchor: &str,
        variant: TextVariant,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let gallery = self.gallery.clone();
        let anchor = anchor.to_owned();
        let button = Button::icon(
            format!("{id}-heading-link"),
            Icon::new(IconName::Link)
                .size(px(14.0))
                .color(self.theme.color.text_link),
        )
        .view(ButtonView::Flat)
        .size(ButtonSize::M)
        .tooltip(|window, cx| Tooltip::new("Copy heading link").build(window, cx))
        .on_click(move |_, _, cx| {
            let _ = gallery.update(cx, |gallery, cx| {
                gallery.set_docs_anchor(Some(anchor.clone()));
                if let Some(url) = gallery.storybook_link(cx.theme().mode, StorybookLink::Manager) {
                    copy_text(cx, url);
                }
                cx.notify();
            });
        });
        let top = (variant.metrics(self.theme).line_height - ButtonSize::M.height()) / 2.0;
        let inset = -(ButtonSize::M.height() + spacing::X2);
        focusable_button(format!("{id}-heading-link-focus"), button, window, cx)
            .absolute()
            .top(top)
            .when_else(self.rtl, |link| link.right(inset), |link| link.left(inset))
    }

    fn inline(
        &self,
        id: &str,
        runs: &[Run],
        variant: TextVariant,
        color: Hsla,
        strong: bool,
    ) -> Div {
        div()
            .min_w_0()
            .whitespace_normal()
            .text_variant(variant, self.theme)
            .when(self.rtl, |root| root.text_right())
            .child(self.inline_text(id, runs, variant, color, strong))
    }

    fn inline_text(
        &self,
        id: &str,
        runs: &[Run],
        variant: TextVariant,
        color: Hsla,
        strong: bool,
    ) -> AnyElement {
        let metrics = variant.metrics(self.theme);
        let mut base = font(self.theme.font_family(metrics.font_family));
        base.weight = metrics.font_weight;
        let code = TextVariant::CodeInline2.metrics(self.theme);
        let mut monospace = font(self.theme.font_family(code.font_family));
        monospace.weight = code.font_weight;

        let mut text = String::new();
        let mut links: Vec<(Range<usize>, LinkTarget)> = Vec::new();
        let mut styles = Vec::new();
        for run in runs {
            let start = text.len();
            text.push_str(&run.text);
            let mut font = if run.code {
                monospace.clone()
            } else {
                base.clone()
            };
            if strong || run.bold {
                font.weight = FontWeight::SEMIBOLD;
            }
            if run.italic {
                font.style = FontStyle::Italic;
            }
            let link = run
                .href
                .as_deref()
                .and_then(|href| resolve_link(self.section, href));
            let link_index = link.map(|link| {
                if let Some((range, previous)) = links.last_mut()
                    && range.end == start
                    && *previous == link
                {
                    range.end = text.len();
                } else {
                    links.push((start..text.len(), link));
                }
                links.len() - 1
            });
            styles.push((
                TextRun {
                    len: run.text.len(),
                    font,
                    color: if link_index.is_some() {
                        self.theme.color.text_link.into()
                    } else if run.code {
                        self.theme.color.text_misc.into()
                    } else {
                        color
                    },
                    background_color: run.code.then(|| self.theme.color.base_misc_light.into()),
                    underline: None,
                    strikethrough: None,
                },
                link_index,
            ));
        }
        if links.is_empty() {
            selectable_styled_text(
                SharedString::from(id.to_owned()),
                StyledText::new(text)
                    .with_runs(styles.into_iter().map(|(style, _)| style).collect()),
            )
            .into_any_element()
        } else {
            let ranges = links.iter().map(|(range, _)| range.clone()).collect();
            let gallery = self.gallery.clone();
            let hover_color = self.theme.color.text_link_hover.into();
            selectable_styled_links_with_hover(
                SharedString::from(id.to_owned()),
                ranges,
                move |hovered| {
                    StyledText::new(text).with_runs(
                        styles
                            .into_iter()
                            .map(|(mut style, index)| {
                                if hovered.is_some() && hovered == index {
                                    style.color = hover_color;
                                }
                                style
                            })
                            .collect(),
                    )
                },
                move |index, window, cx| follow_link(&links[index].1, &gallery, window, cx),
            )
            .into_any_element()
        }
    }

    fn prose(&self, id: &str, runs: &[Run]) -> Div {
        self.inline(
            id,
            runs,
            TextVariant::Body2,
            self.theme.color.text_primary.into(),
            false,
        )
    }

    fn list(&self, id: &str, ordered: bool, items: &[Vec<Run>], depth: usize, start: usize) -> Div {
        let marker_color = self.theme.color.text_primary;
        let indent = spacing::X4 * depth as f32;
        v_flex()
            .gap(spacing::X1)
            .when_else(self.rtl, |list| list.pr(indent), |list| list.pl(indent))
            .children(items.iter().enumerate().map(|(index, runs)| {
                let marker = if ordered {
                    format!("{}.", index + start)
                } else {
                    match depth {
                        0 => "•",
                        1 => "◦",
                        _ => "▪",
                    }
                    .to_owned()
                };
                h_flex()
                    .when(self.rtl, |row| row.flex_row_reverse())
                    .items_start()
                    .child(
                        div()
                            .w(spacing::X4)
                            .flex_shrink_0()
                            .whitespace_nowrap()
                            .when_else(
                                self.rtl,
                                |marker| marker.text_left().pl(spacing::X1),
                                |marker| marker.text_right().pr(spacing::X1),
                            )
                            .text_color(marker_color)
                            .text_variant(TextVariant::Body2, self.theme)
                            .child(marker),
                    )
                    .child(self.prose(&format!("{id}-item-{index}"), runs).flex_auto())
            }))
    }

    fn block(&self, index: usize, block: &Block, window: &mut Window, cx: &mut App) -> Div {
        let id = format!("docs-{}-{index}", self.section);
        let theme = self.theme;
        match block {
            Block::Heading {
                level,
                runs,
                anchor,
            } => {
                let variant = match level {
                    1 => TextVariant::Display3,
                    2 => TextVariant::Display1,
                    3 => TextVariant::Header2,
                    _ => TextVariant::Subheader3,
                };
                let heading = self
                    .inline(&id, runs, variant, theme.color.text_primary.into(), false)
                    .when_some(anchor.as_deref(), |heading, anchor| {
                        heading
                            .relative()
                            .child(self.heading_link(&id, anchor, variant, window, cx))
                    });
                if index != 0 {
                    return heading;
                }
                let default = sections::examples(self.section)
                    .iter()
                    .find(|example| example.id == "default")
                    .map(|example| example.id);
                h_flex()
                    .when(self.rtl, |row| row.flex_row_reverse())
                    .flex_wrap()
                    .items_center()
                    .justify_between()
                    .gap_x(spacing::X3)
                    .child(heading)
                    .when_some(
                        rust_examples::source(self.section, default),
                        |row, source| {
                            row.child(
                                self.rust_button(&id, source, false, window, cx)
                                    .flex_shrink_0(),
                            )
                        },
                    )
            }
            Block::Paragraph { runs } => self.prose(&id, runs),
            Block::List {
                ordered,
                items,
                depth,
                start,
            } => self.list(&id, *ordered, items, *depth, *start),
            Block::Table { rows, align } => table::render(self, &id, rows, align, window, cx),
            Block::Quote { runs } => self
                .prose(&id, runs)
                .border_color(theme.color.base_info_light)
                .px(px(15.0))
                .when_else(
                    self.rtl,
                    |quote| quote.border_r_4(),
                    |quote| quote.border_l_4(),
                ),
            Block::Rule => div().w_full().h(px(1.0)).bg(theme.color.line_generic),
            Block::Image { src, alt } => div()
                .when(external_url(src) && src.starts_with("https://"), |root| {
                    root.child(img(src.clone()).max_w_full())
                })
                .when(!external_url(src) || !src.starts_with("https://"), |root| {
                    root.child(Text::new(alt.clone()).variant(TextVariant::Body2))
                }),
            Block::Story {
                id: story_id,
                title,
                centered,
                extra_top,
                extra_bottom,
            } => {
                let demo = super::sections::examples(self.section)
                    .iter()
                    .find(|example| example.id == story_id)
                    .copied();
                v_flex()
                    .gap(spacing::X3)
                    .when_some(title.as_ref(), |root, title| {
                        root.child(Text::new(title.clone()).variant(TextVariant::Header2))
                    })
                    .when_some(demo, |root, example| {
                        let example_content =
                            sections::example(self.section, example.id, window, cx);
                        let story = v_flex()
                            .id(SharedString::from(id.clone()))
                            .min_w_0()
                            .pt(spacing::X10 + px(f32::from(*extra_top)))
                            .pb(spacing::X10 + px(f32::from(*extra_bottom)))
                            .px(px(30.0))
                            .when(*centered, |story| story.items_center())
                            .child(example_content);

                        let preview = match rust_examples::source(self.section, Some(example.id)) {
                            Some(source) => {
                                let full = self.rust_button(&id, source, true, window, cx);
                                source::Source { code: source.entry }
                                    .preview(&id, story, full, theme, window, cx)
                            }
                            None => source::preview_frame(theme).child(story),
                        };
                        root.child(preview)
                    })
            }
        }
    }
}

fn external_url(url: &str) -> bool {
    url.starts_with("https://") || url.starts_with("http://") || url.starts_with("mailto:")
}

fn heading_index(blocks: &[Block], anchor: &str) -> Option<usize> {
    blocks
        .iter()
        .position(|block| matches!(block, Block::Heading { anchor: Some(id), .. } if id == anchor))
}

fn known_anchor(section: &str, anchor: Option<&str>) -> Option<String> {
    let anchor = anchor?;
    heading_index(page(section)?, anchor).map(|_| anchor.to_owned())
}

fn component_name(value: &str) -> String {
    value
        .chars()
        .filter(char::is_ascii_alphanumeric)
        .map(|ch| ch.to_ascii_lowercase())
        .collect()
}

fn decode_url_component(value: &str) -> Option<String> {
    let mut bytes = value.bytes();
    let mut decoded = Vec::with_capacity(value.len());
    while let Some(byte) = bytes.next() {
        decoded.push(if byte == b'%' {
            let first = char::from(bytes.next()?).to_digit(16)?;
            let second = char::from(bytes.next()?).to_digit(16)?;
            (first * 16 + second) as u8
        } else {
            byte
        });
    }
    String::from_utf8(decoded).ok()
}

pub(super) fn storybook_query_value(href: &str, name: &str) -> Option<String> {
    let (_, query) = href.split('#').next()?.split_once('?')?;
    let value = query
        .split('&')
        .filter_map(|pair| pair.split_once('='))
        .find_map(|(key, value)| (key == name).then_some(value))?;
    decode_url_component(value)
}

pub(super) fn storybook_path(href: &str) -> Option<GalleryRoute> {
    let (path, anchor) = href
        .split_once('#')
        .map_or((href, None), |(path, anchor)| (path, Some(anchor)));
    let base = path.split('?').next()?;
    let path = if let Some(path) = storybook_query_value(path, "path") {
        path
    } else if base.rsplit('/').next() == Some("iframe.html") {
        let kind = storybook_query_value(path, "viewMode")?;
        let id = storybook_query_value(path, "id")?;
        format!("/{kind}/{id}")
    } else {
        decode_url_component(base)?
    };
    let (kind, id) = path.strip_prefix('/')?.split_once('/')?;
    let route = ROUTES.get(id)?;
    match (kind, route.example.as_deref()) {
        ("docs", None) | ("story", Some(_)) => {}
        _ => return None,
    }
    let anchor = if route.example.is_none() {
        anchor
            .and_then(decode_url_component)
            .and_then(|anchor| known_anchor(&route.section, Some(&anchor)))
    } else {
        None
    };
    Some(GalleryRoute {
        section: &route.section,
        example: route.example.as_deref(),
        anchor,
    })
}

pub(super) fn storybook_url(
    section: &str,
    example: Option<&str>,
    anchor: Option<&str>,
    globals: &str,
    link: StorybookLink,
) -> Option<String> {
    let (id, _) = ROUTES
        .iter()
        .find(|(_, route)| route.section == section && route.example.as_deref() == example)?;
    let kind = if example.is_some() { "story" } else { "docs" };
    match link {
        StorybookLink::Manager => {
            let mut url = format!("{STORYBOOK_URL}?path=/{kind}/{id}&globals={globals}");
            if example.is_none()
                && let Some(anchor) = known_anchor(section, anchor)
            {
                url.push('#');
                url.push_str(&anchor);
            }
            Some(url)
        }
        StorybookLink::Isolation if example.is_some() => {
            let globals = globals.replace(':', "%3A").replace(';', "%3B");
            Some(format!(
                "{STORYBOOK_URL}iframe.html?id={id}&viewMode=story&globals={globals}"
            ))
        }
        StorybookLink::Isolation => None,
    }
}

fn resolve_link(section: &str, href: &str) -> Option<LinkTarget> {
    if href.starts_with(STORYBOOK_URL)
        && let Some(route) = storybook_path(href)
    {
        return Some(LinkTarget::Page(route));
    }
    if external_url(href) {
        return Some(LinkTarget::External(href.to_owned()));
    }
    let (path, anchor) = href
        .split_once('#')
        .map_or((href, None), |(path, anchor)| (path, Some(anchor)));
    if path.is_empty() {
        return known_anchor(section, anchor).map(LinkTarget::Anchor);
    }
    if storybook_query_value(path, "path").is_some() && path.starts_with('?') {
        return Some(storybook_path(href).map_or_else(
            || LinkTarget::External(format!("{STORYBOOK_URL}{href}")),
            LinkTarget::Page,
        ));
    }
    if path.starts_with("../") {
        let component = path
            .trim_end_matches('/')
            .strip_suffix("/README.md")
            .unwrap_or(path.trim_end_matches('/'))
            .rsplit('/')
            .next()?;
        if !component.contains('.') {
            let name = component_name(component);
            if let Some((id, _)) = PAGES.iter().find(|(id, _)| component_name(id) == name) {
                return Some(LinkTarget::Page(GalleryRoute {
                    section: id,
                    example: None,
                    anchor: known_anchor(id, anchor),
                }));
            }
        }
    }
    let source = match path.rsplit('/').next()? {
        file @ ("layout-ru.md"
        | "typography-ru.md"
        | "migration-layout-v8.md"
        | "migration-to-v8.md"
        | "migration-from-legacy-list.md") => format!("docs/{file}"),
        "types.ts" if section == "toaster" => "src/components/Toaster/types.ts".to_owned(),
        "README.md" if path.ends_with("/HelloPangeaDnd/README.md") => {
            "src/components/HelloPangeaDnd/README.md".to_owned()
        }
        "README.md" if path.ends_with("/CopyToClipboard/README.md") => {
            "src/components/CopyToClipboard/README.md".to_owned()
        }
        _ => return None,
    };
    let fragment = anchor
        .map(|anchor| format!("#{anchor}"))
        .unwrap_or_default();
    Some(LinkTarget::External(format!(
        "https://github.com/gravity-ui/uikit/blob/49ba8d50e7bb12799ff889d10ae06474427b597a/{source}{fragment}"
    )))
}

fn follow_link(
    target: &LinkTarget,
    gallery: &WeakEntity<Gallery>,
    window: &mut Window,
    cx: &mut App,
) {
    match target {
        LinkTarget::External(url) => cx.open_url(url),
        LinkTarget::Anchor(anchor) => {
            let _ = gallery.update(cx, |gallery, cx| {
                gallery.set_docs_anchor(Some(anchor.clone()));
                cx.notify();
            });
        }
        LinkTarget::Page(route) => {
            let _ = gallery.update(cx, |gallery, cx| route.open(gallery, window, cx));
        }
    }
}

fn margins(block: &Block, previous: Option<&Block>) -> (gpui::Pixels, gpui::Pixels) {
    match block {
        Block::Heading { .. } => (spacing::X10, spacing::X4),
        Block::Paragraph { .. } if matches!(previous, Some(Block::Paragraph { .. })) => {
            (spacing::X2, spacing::X1)
        }
        Block::Paragraph { .. } | Block::List { .. } => (spacing::X1, spacing::X1),
        Block::Story { .. } => (px(25.0), spacing::X10),
        _ => (spacing::X4, spacing::X4),
    }
}

impl Document {
    pub(crate) fn render(self, section: &'static str, window: &mut Window, cx: &mut App) -> Div {
        let theme = cx.theme().clone();
        let page = Page {
            section,
            theme: &theme,
            rtl: direction(cx).is_rtl(),
            gallery: &self.gallery,
        };
        let target = self
            .anchor
            .as_deref()
            .and_then(|anchor| heading_index(self.blocks, anchor));
        let mut content = v_flex().w(px(800.0)).max_w_full().min_w_0();
        let mut previous = None;
        let mut after = px(0.0);
        for (index, block) in self.blocks.iter().enumerate() {
            let (top, bottom) = margins(block, previous);
            let row = page
                .block(index, block, window, cx)
                .when(target == Some(index), |row| {
                    row.relative().child(self.scroll_marker(section))
                });
            content = content.child(div().w_full().pt(top.max(after)).child(row));
            after = bottom;
            previous = Some(block);
        }
        v_flex()
            .w_full()
            .items_center()
            .px(spacing::X10)
            .pb(spacing::X10)
            .child(content)
    }

    fn scroll_marker(&self, section: &'static str) -> impl IntoElement {
        let gallery = self.gallery.clone();
        let scroll = self.scroll.clone();
        let anchor = self.anchor.clone();
        canvas(
            move |bounds, window, cx| {
                let offset = scroll.offset();
                let top = (offset.y + scroll.bounds().top() - bounds.top())
                    .clamp(-scroll.max_offset().height, Pixels::ZERO);
                let gallery = gallery.clone();
                let anchor = anchor.clone();
                let scroll = scroll.clone();
                window.defer(cx, move |_, cx| {
                    let _ = gallery.update(cx, |gallery, cx| {
                        if gallery.selected == section
                            && gallery.selected_example.is_none()
                            && gallery.reveal_docs_anchor
                            && gallery.docs_anchor == anchor
                        {
                            if (scroll.offset().y - top).abs() < px(0.5) {
                                gallery.reveal_docs_anchor = false;
                            } else {
                                scroll.set_offset(point(offset.x, top));
                            }
                            cx.notify();
                        }
                    });
                });
            },
            |_, (), _, _| {},
        )
        .absolute()
        .top_0()
        .left_0()
        .size_0()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_docs_resolve_to_gallery_sections_and_examples() {
        let sections = super::super::sections::all();
        assert!(!PAGES.is_empty());
        for (id, blocks) in PAGES.iter() {
            let section = sections
                .iter()
                .find(|section| section.id == id)
                .unwrap_or_else(|| panic!("missing gallery section for docs: {id}"));
            assert!(!blocks.is_empty(), "empty docs: {id}");
            for block in blocks {
                if let Block::Story { id: story, .. } = block {
                    assert!(
                        section.examples().iter().any(|example| example.id == story),
                        "missing docs example: {id}/{story}"
                    );
                }
            }
        }
        for (id, route) in ROUTES.iter() {
            let section = sections
                .iter()
                .find(|section| section.id == route.section)
                .unwrap_or_else(|| panic!("missing section for Storybook route: {id}"));
            if let Some(example) = &route.example {
                assert!(
                    section
                        .examples()
                        .iter()
                        .any(|candidate| candidate.id == example),
                    "missing example for Storybook route: {id}"
                );
            } else {
                assert!(
                    PAGES.contains_key(section.id),
                    "missing docs for Storybook route: {id}"
                );
            }
        }
    }

    #[test]
    fn doc_links_resolve_anchors_native_routes_and_web_fallbacks() {
        assert_eq!(
            resolve_link("list", "#interactive-rows"),
            Some(LinkTarget::Anchor("interactive-rows".to_owned()))
        );
        assert_eq!(
            resolve_link("list_item_view", "../List/README.md#sizes"),
            Some(LinkTarget::Page(GalleryRoute {
                section: "list",
                example: None,
                anchor: Some("sizes".to_owned())
            }))
        );
        assert_eq!(
            resolve_link(
                "list",
                "?path=/story/components-data-display-list-drag-and-drop-integrations--dnd-kit"
            ),
            Some(LinkTarget::Page(GalleryRoute {
                section: "list",
                example: Some("dnd-kit"),
                anchor: None
            }))
        );
        assert_eq!(
            resolve_link("typography", "?path=/docs/branding-overview--docs"),
            Some(LinkTarget::External(
                "https://preview.gravity-ui.com/uikit/?path=/docs/branding-overview--docs"
                    .to_owned()
            ))
        );
        assert_eq!(
            resolve_link(
                "list",
                "https://preview.gravity-ui.com/uikit/?path=/docs/components-data-display-list--docs#keyboard"
            ),
            Some(LinkTarget::Page(GalleryRoute {
                section: "list",
                example: None,
                anchor: Some("keyboard".to_owned()),
            }))
        );
        assert_eq!(
            resolve_link(
                "text",
                "https://preview.gravity-ui.com/uikit/?path=/story/typography--variants"
            ),
            Some(LinkTarget::Page(GalleryRoute {
                section: "typography",
                example: Some("variants"),
                anchor: None,
            }))
        );
        assert!(
            matches!(resolve_link("toaster", "./types.ts#L9"), Some(LinkTarget::External(target)) if target.ends_with("src/components/Toaster/types.ts#L9"))
        );
        assert!(resolve_link("list", "#missing-section").is_none());
    }

    #[test]
    fn storybook_paths_accept_share_urls_and_percent_encoded_routes() {
        assert_eq!(
            storybook_path("/story/components-inputs-button--loading"),
            Some(GalleryRoute {
                section: "button",
                example: Some("loading"),
                anchor: None,
            })
        );
        let url = "https://preview.gravity-ui.com/uikit/?path=%2Fdocs%2Fcomponents-data-display-list--docs&globals=theme%3Adark%3Bdirection%3Artl#%73izes";
        assert_eq!(
            storybook_path(url),
            Some(GalleryRoute {
                section: "list",
                example: None,
                anchor: Some("sizes".to_owned()),
            })
        );
        assert_eq!(
            storybook_query_value(url, "globals").as_deref(),
            Some("theme:dark;direction:rtl")
        );
        assert!(storybook_path("/docs/components-inputs-button--loading").is_none());
        assert!(storybook_path("/story/components-inputs-button--missing").is_none());
        assert!(storybook_path("?path=%zz").is_none());
    }

    #[test]
    fn storybook_links_round_trip_the_selected_story_or_heading() {
        let globals = "theme:dark-hc;direction:rtl;platform:mobile";
        let story = storybook_url(
            "button",
            Some("default"),
            None,
            globals,
            StorybookLink::Manager,
        )
        .unwrap();
        assert_eq!(
            storybook_query_value(&story, "globals").as_deref(),
            Some(globals)
        );
        assert_eq!(storybook_path(&story).unwrap().example, Some("default"));

        let isolation = storybook_url(
            "button",
            Some("default"),
            None,
            globals,
            StorybookLink::Isolation,
        )
        .unwrap();
        assert_eq!(
            isolation,
            "https://preview.gravity-ui.com/uikit/iframe.html?id=components-inputs-button--default&viewMode=story&globals=theme%3Adark-hc%3Bdirection%3Artl%3Bplatform%3Amobile"
        );
        assert_eq!(storybook_path(&isolation), storybook_path(&story));
        assert!(storybook_url("list", None, None, globals, StorybookLink::Isolation).is_none());

        let docs = storybook_url(
            "list",
            None,
            Some("drag-and-drop"),
            globals,
            StorybookLink::Manager,
        )
        .unwrap();
        assert_eq!(
            storybook_path(&docs).unwrap().anchor.as_deref(),
            Some("drag-and-drop")
        );
        assert!(storybook_url("overview", None, None, globals, StorybookLink::Manager).is_none());
    }
}
