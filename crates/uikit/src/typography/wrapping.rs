use std::ops::Range;

use gpui::{Pixels, ShapedLine};

use super::TextWordBreak;

pub(super) fn cluster_offsets(line: &ShapedLine) -> Vec<usize> {
    let mut offsets: Vec<_> = line
        .runs
        .iter()
        .flat_map(|run| run.glyphs.iter())
        .map(|glyph| glyph.index)
        .filter(|&index| line.text.is_char_boundary(index))
        .collect();
    offsets.extend([0, line.text.len()]);
    offsets.sort_unstable();
    offsets.dedup();
    offsets
}

pub(super) fn wrap(
    text: &str,
    width: Option<Pixels>,
    preserve_spaces: bool,
    word_break: TextWordBreak,
    limit: usize,
    shape: &impl Fn(&str) -> ShapedLine,
) -> Vec<Range<usize>> {
    let mut lines = Vec::new();
    let paragraphs = text.split('\n').scan(0, |offset, paragraph| {
        let start = *offset;
        *offset += paragraph.len() + 1;
        Some((start, paragraph))
    });
    for (offset, paragraph) in paragraphs {
        if lines.len() == limit {
            break;
        }
        let Some(width) = width.filter(|_| !paragraph.is_empty()) else {
            lines.push(offset..offset + paragraph.len());
            continue;
        };

        let shaped = shape(paragraph);
        if shaped.width <= width {
            lines.push(offset..offset + paragraph.len());
            continue;
        }
        let offsets = cluster_offsets(&shaped);
        let mut start = 0;
        while start < paragraph.len() && lines.len() < limit {
            let first = offsets.partition_point(|&offset| offset <= start);
            let remaining = &offsets[first..];
            let fit = fitting_prefix(remaining, |end| {
                let prefix = &paragraph[start..end];
                shape(if preserve_spaces {
                    prefix
                } else {
                    prefix.trim_end_matches(' ')
                })
                .width
                    <= width
            });

            let end = if fit == remaining.len() {
                paragraph.len()
            } else {
                choose_break(paragraph, start, remaining, fit, word_break)
            };
            let line = &paragraph[start..end];
            if preserve_spaces {
                lines.push(offset + start..offset + end);
                start = end;
            } else {
                lines.push(offset + start..offset + start + line.trim_end_matches(' ').len());
                start =
                    end + (paragraph[end..].len() - paragraph[end..].trim_start_matches(' ').len());
            }
        }
    }
    lines
}

fn fitting_prefix(offsets: &[usize], fits: impl Fn(usize) -> bool) -> usize {
    let mut end = 1;
    while end <= offsets.len() && fits(offsets[end - 1]) {
        end = end.saturating_mul(2);
    }
    let start = (end / 2).min(offsets.len());
    start + offsets[start..end.min(offsets.len())].partition_point(|&end| fits(end))
}

fn choose_break(
    text: &str,
    start: usize,
    offsets: &[usize],
    fit: usize,
    word_break: TextWordBreak,
) -> usize {
    let boundary = |end| break_between(&text[start..end], &text[end..]);
    if word_break != TextWordBreak::BreakAll
        && let Some(end) = offsets[..fit]
            .iter()
            .rev()
            .copied()
            .find(|&end| boundary(end))
    {
        return end;
    }
    if word_break != TextWordBreak::Normal {
        let cluster = |end| allows_split(&text[start..end], &text[end..], word_break);
        return offsets[..fit]
            .iter()
            .rev()
            .copied()
            .find(|&end| cluster(end))
            .or_else(|| offsets.iter().copied().find(|&end| cluster(end)))
            .unwrap_or(text.len());
    }

    offsets[fit..]
        .iter()
        .copied()
        .find(|&end| boundary(end))
        .unwrap_or(text.len())
}

fn break_between(before: &str, after: &str) -> bool {
    let Some(left) = before.chars().next_back() else {
        return false;
    };
    let Some(right) = after.chars().next() else {
        return true;
    };
    allows_split(before, after, TextWordBreak::Normal)
        && (matches!(left, ' ' | '\t' | '-' | '/' | '\u{200b}' | '\u{2010}')
            || ((is_cjk(left) || is_cjk(right))
                && !"([{（「『【".contains(left)
                && !",.!?)]}、。，！？）」』】".contains(right)))
}

fn allows_split(before: &str, after: &str, word_break: TextWordBreak) -> bool {
    let left = before.chars().next_back();
    let right = after.chars().next();
    ![left, right].into_iter().flatten().any(|ch| {
        matches!(ch, '\u{200d}' | '\u{2060}')
            || (word_break != TextWordBreak::BreakWord && matches!(ch, '\u{00a0}' | '\u{202f}'))
    }) && !right.is_some_and(|ch| matches!(ch, '\u{fe00}'..='\u{fe0f}' | '\u{1f3fb}'..='\u{1f3ff}'))
        && (!matches!(right, Some(' ' | '\t')) || matches!(left, Some(' ' | '\t')))
}

fn is_cjk(ch: char) -> bool {
    matches!(
        ch,
        '\u{3040}'..='\u{30ff}'
            | '\u{3400}'..='\u{9fff}'
            | '\u{ac00}'..='\u{d7af}'
            | '\u{f900}'..='\u{faff}'
            | '\u{20000}'..='\u{323af}'
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exact_fit_and_emergency_breaks_only_use_valid_boundaries() {
        let text = "aa bbbbb";
        let offsets = [1, 2, 3, 4, 5, 6, 7, 8];
        let fit = fitting_prefix(&offsets, |end| text[..end].trim_end_matches(' ').len() <= 2);
        assert_eq!(fit, 3);
        assert_eq!(
            choose_break(text, 0, &offsets, fit, TextWordBreak::BreakWord),
            3
        );
        assert_eq!(
            choose_break(text, 3, &offsets[3..], 2, TextWordBreak::BreakWord),
            5
        );
        assert_eq!(
            choose_break(text, 3, &offsets[3..], 2, TextWordBreak::Normal),
            8
        );
        assert_eq!(
            choose_break("abcdef", 0, &[1, 2, 3, 4, 5, 6], 3, TextWordBreak::BreakAll),
            3
        );
    }

    #[test]
    fn keeps_nonbreaking_spaces_and_joined_emoji_intact() {
        assert!(!break_between("a\u{00a0}", "b"));
        assert!(!allows_split("👩", "\u{200d}💻", TextWordBreak::BreakAll));
        assert!(!allows_split("👩\u{200d}", "💻", TextWordBreak::BreakWord));
        assert!(break_between("東京", "大阪"));
        assert!(!break_between("東京", "、大阪"));
        assert!(break_between("a ", "  b"));
    }

    #[test]
    fn emergency_wrapping_can_split_next_to_a_nonbreaking_space() {
        for space in ['\u{00a0}', '\u{202f}'] {
            let text = format!("ab{space}defgh");
            let after_space = 2 + space.len_utf8();
            let offsets: Vec<_> = text
                .char_indices()
                .skip(1)
                .map(|(index, _)| index)
                .chain([text.len()])
                .collect();
            assert_eq!(
                choose_break(&text, 0, &offsets, 3, TextWordBreak::BreakWord),
                after_space
            );
            assert_eq!(
                choose_break(&text, 0, &offsets, 3, TextWordBreak::BreakAll),
                1
            );
            assert_eq!(
                choose_break(&text, 0, &offsets, 3, TextWordBreak::Normal),
                text.len()
            );
        }
    }
}
