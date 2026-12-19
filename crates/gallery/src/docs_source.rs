use std::time::Duration;

use crate::viewport::{focus_reveal, focusable_button};
use gpui::{
    App, Div, FontStyle, FontWeight, Hsla, ScrollHandle, SharedString, StyledText, Task, TextRun,
    Window, div, font, prelude::*, px,
};
use gravity_uikit::{
    Button, ButtonSize, ButtonView, CopyToClipboardState, ScrollAxes, ScrollContainerState,
    TextVariant, h_flex,
    icons::IconName,
    scroll_horizontal_on_key,
    styling::keyboard_focus_ring,
    theme::{Direction, Theme, ThemeMode, spacing},
    typography::selectable_styled_text,
    v_flex,
};

use super::rust;

pub(crate) struct Highlight {
    pub(super) start: usize,
    pub(super) end: usize,
    pub(super) kind: SyntaxKind,
}

#[derive(Clone, Copy)]
pub(super) enum SyntaxKind {
    Comment,
    Keyword,
    String,
    Type,
    Number,
    Attribute,
}

impl SyntaxKind {
    fn color(self, theme: &Theme) -> Hsla {
        let colors = &theme.color;
        if !theme.mode.is_dark() {
            return match self {
                Self::Comment => colors.text_positive_heavy,
                Self::Keyword => colors.text_info_heavy,
                Self::String => colors.text_danger_heavy,
                Self::Type => colors.private_red_900_solid,
                Self::Number => colors.text_positive,
                Self::Attribute => colors.text_danger,
            }
            .into();
        }
        match self {
            Self::Comment => colors.private_white_550_solid,
            Self::Keyword => colors.text_utility_heavy,
            Self::String => colors.private_green_650_solid,
            Self::Type => colors.private_yellow_850_solid,
            Self::Number => colors.private_purple_850_solid,
            Self::Attribute => colors.private_blue_800_solid,
        }
        .into()
    }
}

#[derive(Default)]
struct CopyFeedback {
    copy: CopyToClipboardState,
    reset: Option<Task<()>>,
}

#[derive(Clone, Copy, PartialEq)]
pub(super) enum CodeSurface {
    Story,
    Inline,
    Dialog,
}

struct SourceLayout {
    code: &'static str,
    highlight: Vec<Highlight>,
    width: Option<(SharedString, gpui::Pixels)>,
}

impl SourceLayout {
    fn new(code: &'static str) -> Self {
        Self {
            code,
            highlight: rust::highlight(code),
            width: None,
        }
    }
}

pub(super) struct Source {
    pub(super) code: &'static str,
}

pub(super) fn preview_frame(theme: &Theme) -> Div {
    v_flex()
        .min_w_0()
        .overflow_hidden()
        .rounded(theme.radius.xs)
        .border_1()
        .border_color(theme.color.line_generic)
}

impl Source {
    pub(super) fn preview(
        self,
        id: &str,
        story: impl IntoElement,
        full_source: Div,
        theme: &Theme,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let state = window.use_keyed_state(
            SharedString::from(format!("{id}-source-expanded")),
            cx,
            |_, _| false,
        );
        let expanded = *state.read(cx);

        let toggle = Button::new(format!("{id}-toggle"))
            .label(if expanded { "Hide Rust" } else { "Show Rust" })
            .start_icon(IconName::Code)
            .label_variant(TextVariant::Caption2)
            .view(ButtonView::FlatInfo)
            .size(ButtonSize::M)
            .selected(expanded)
            .on_click(move |_, _, cx| {
                state.update(cx, |expanded, cx| {
                    *expanded = !*expanded;
                    cx.notify();
                });
            });
        let toggle = focusable_button(format!("{id}-toggle-focus"), toggle, window, cx);
        let copy = self
            .copy_button(id, window, cx)
            .start_icon(IconName::Copy)
            .label_variant(TextVariant::Caption2)
            .view(ButtonView::FlatSecondary)
            .size(ButtonSize::M);
        let copy = focusable_button(format!("{id}-copy-focus"), copy, window, cx);

        v_flex()
            .min_w_0()
            .child(preview_frame(theme).child(story))
            .child(
                h_flex()
                    .min_h(px(40.0))
                    .flex_wrap()
                    .child(toggle)
                    .child(copy)
                    .child(full_source),
            )
            .when(expanded, |preview| {
                let dark = Theme::mode(ThemeMode::Dark);
                preview.child(
                    preview_frame(theme).child(
                        self.code_block(id, &dark, CodeSurface::Story, window, cx)
                            .bg(dark.color.base_generic_ultralight),
                    ),
                )
            })
    }

    fn copy_button(&self, id: &str, window: &mut Window, cx: &mut App) -> Button {
        let state = window.use_keyed_state(
            SharedString::from(format!("{id}-source-copy")),
            cx,
            |_, _| CopyFeedback::default(),
        );
        let copied = state.read(cx).copy.status().is_success();
        let code = self.code;
        Button::new(format!("{id}-copy"))
            .label(if copied { "Copied!" } else { "Copy Rust" })
            .on_click(move |_, window, cx| {
                state.update(cx, |state, cx| {
                    let generation = state.copy.copy(cx, code);
                    state.reset = Some(cx.spawn_in(window, async move |state, cx| {
                        cx.background_executor().timer(Duration::from_secs(2)).await;
                        let _ = state.update(cx, |state, cx| {
                            if state.copy.reset_if(generation) {
                                cx.notify();
                            }
                        });
                    }));
                    cx.notify();
                });
            })
    }

    pub(super) fn code_block(
        &self,
        id: &str,
        theme: &Theme,
        surface: CodeSurface,
        window: &mut Window,
        cx: &mut App,
    ) -> Div {
        let story = surface == CodeSurface::Story;
        let code = self.code;
        let layout = window.use_keyed_state(
            SharedString::from(format!("{id}-rust-syntax")),
            cx,
            |_, _| SourceLayout::new(code),
        );
        if !std::ptr::eq(layout.read(cx).code, code) {
            layout.update(cx, |layout, _| *layout = SourceLayout::new(code));
        }
        let runs = self.runs(theme, story, &layout.read(cx).highlight);
        let code = SharedString::new_static(code);
        let font_size = px(13.0);
        let family = theme.text_font_family(TextVariant::CodeInline2);
        let width = if surface != CodeSurface::Dialog {
            None
        } else if let Some((font, width)) = &layout.read(cx).width
            && font == &family
        {
            Some(*width)
        } else if let Ok(lines) =
            window
                .text_system()
                .shape_text(code.clone(), font_size, &runs, None, None)
        {
            let width = lines
                .iter()
                .map(|line| line.width())
                .fold(px(0.0), gpui::Pixels::max)
                .ceil();
            layout.update(cx, |layout, _| layout.width = Some((family.clone(), width)));
            Some(width)
        } else {
            None
        };
        let text = StyledText::new(code).with_runs(runs);
        let content = div()
            .flex_shrink_0()
            .py(spacing::X5)
            .when_else(
                story,
                |code| code.pl(px(22.0)).pr(px(30.0)),
                |code| code.px(spacing::X5),
            )
            .text_left()
            .font_family(family)
            .text_size(font_size)
            .font_weight(FontWeight::NORMAL)
            .line_height(super::CODE_LINE_HEIGHT)
            .whitespace_nowrap()
            .child(selectable_styled_text(
                SharedString::from(format!("{id}-text")),
                text,
            ));
        if let Some(width) = width {
            return content.min_w(width + spacing::X5 * 2.);
        }
        let (scroll, scrollbar) = window
            .use_keyed_state(
                SharedString::from(format!("{id}-source-scroll")),
                cx,
                |_, _| (ScrollHandle::new(), ScrollContainerState::default()),
            )
            .read(cx)
            .clone();
        let viewport = h_flex()
            .id(SharedString::from(format!("{id}-source")))
            .min_w_0()
            .w_full()
            .child(content);

        let viewport = scrollbar.wrap_with_direction(
            viewport,
            &scroll,
            ScrollAxes::Horizontal,
            Direction::Ltr,
            theme,
        );
        let (focus, reveal) = focus_reveal(format!("{id}-source-focus"), window, cx);
        let focus = focus.tab_stop(true);
        let key_focus = focus.clone();
        let block = v_flex()
            .relative()
            .w_full()
            .min_w_0()
            .track_focus(&focus)
            .on_key_down(move |event, window, cx| {
                if key_focus.is_focused(window) {
                    scroll_horizontal_on_key(&scroll, event, window, cx);
                }
            })
            .child(viewport)
            .child(reveal);
        keyboard_focus_ring(block, &focus, theme.color.line_focus, px(-2.0), window, cx)
    }

    fn runs(&self, theme: &Theme, story: bool, highlight: &[Highlight]) -> Vec<TextRun> {
        let base = font(theme.text_font_family(TextVariant::CodeInline2));
        let foreground = if story {
            theme.color.private_white_1000_solid
        } else {
            theme.color.text_primary
        };
        let mut runs = Vec::new();
        let mut start = 0;
        let mut push = |len, kind: Option<SyntaxKind>| {
            if len == 0 {
                return;
            }
            let mut font = base.clone();
            if matches!(kind, Some(SyntaxKind::Comment)) {
                font.style = FontStyle::Italic;
            }
            runs.push(TextRun {
                len,
                font,
                color: kind.map_or_else(|| foreground.into(), |kind| kind.color(theme)),
                background_color: None,
                underline: None,
                strikethrough: None,
            });
        };
        for span in highlight {
            push(span.start - start, None);
            push(span.end - span.start, Some(span.kind));
            start = span.end;
        }
        push(self.code.len() - start, None);
        runs
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{
        component_docs::{Block, PAGES},
        rust_examples,
    };

    #[test]
    fn embedded_rust_source_highlights_cover_valid_utf8() {
        let theme = Theme::mode(ThemeMode::Dark);
        let mut count = 0;
        for (section, blocks) in PAGES.iter() {
            for block in blocks {
                let Block::Story { id, .. } = block else {
                    continue;
                };
                let example = rust_examples::source(section, Some(id))
                    .unwrap_or_else(|| panic!("missing embedded Rust source: {section}/{id}"));
                let code = example.entry;
                assert!(!code.is_empty(), "{section}/{id}");
                assert!(example.text.contains(code), "{section}/{id}");
                let highlight = rust::highlight(code);
                let mut end = 0;
                for span in &highlight {
                    assert!(end <= span.start && span.start < span.end);
                    assert!(code.get(span.start..span.end).is_some());
                    end = span.end;
                }
                let runs = Source { code }.runs(&theme, true, &highlight);
                assert_eq!(runs.iter().map(|run| run.len).sum::<usize>(), code.len());
                count += 1;
            }
        }
        assert!(count > 0);
    }
}
