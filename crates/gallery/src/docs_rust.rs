use std::sync::LazyLock;

use regex::Regex;

use super::source::{Highlight, SyntaxKind};

static TOKENS: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(
        r#"(?x)
        (?P<block> /\* )
        | (?P<line> //[^\n\r]* )
        | (?P<raw> (?:br|cr|r)(?P<hashes>\#*)" )
        | (?P<string> [bc]?"(?:\\[\s\S]|[^"\\])*" )
        | (?P<char> b?'(?:\\(?:u\{[0-9a-fA-F_]+\}|x[0-9a-fA-F]{2}|[^\r\n])|[^'\\\r\n])' )
        | (?P<lifetime> '[\p{XID_Start}_]\p{XID_Continue}* )
        | (?P<ident> (?:r\#)?[\p{XID_Start}_]\p{XID_Continue}* )
        | (?P<number> (?:0x[0-9a-fA-F_]+|0b[01_]+|0o[0-7_]+|
                        [0-9][0-9_]*(?:\.[0-9][0-9_]*)?(?:[eE][+-]?[0-9][0-9_]*)?)
                       (?:[iu](?:size|8|16|32|64|128)|f(?:32|64))? )
        "#,
    )
    .expect("Rust syntax pattern")
});

pub(super) fn highlight(code: &str) -> Vec<Highlight> {
    let mut spans = Vec::new();
    let mut cursor = 0;
    while let Some(token) = TOKENS.captures_at(code, cursor) {
        let found = token.get(0).expect("whole token");
        let start = found.start();
        cursor = found.end();
        let kind = if token.name("block").is_some() {
            cursor += block_comment_len(&code[cursor..]);
            Some(SyntaxKind::Comment)
        } else if token.name("line").is_some() {
            Some(SyntaxKind::Comment)
        } else if let Some(hashes) = token.name("hashes") {
            let terminator = format!("\"{}", hashes.as_str());
            let tail = &code[cursor..];
            cursor += tail
                .find(&terminator)
                .map_or(tail.len(), |offset| offset + terminator.len());
            Some(SyntaxKind::String)
        } else if token.name("string").is_some() || token.name("char").is_some() {
            Some(SyntaxKind::String)
        } else if token.name("number").is_some() {
            Some(SyntaxKind::Number)
        } else if token.name("lifetime").is_some() {
            Some(SyntaxKind::Type)
        } else {
            identifier_kind(found.as_str(), &code[cursor..])
        };
        if let Some(kind) = kind {
            spans.push(Highlight {
                start,
                end: cursor,
                kind,
            });
        }
    }
    spans
}

fn block_comment_len(tail: &str) -> usize {
    let bytes = tail.as_bytes();
    let (mut offset, mut depth) = (0, 1);
    while let Some(pair) = bytes.get(offset..offset + 2) {
        match pair {
            b"/*" => depth += 1,
            b"*/" => {
                depth -= 1;
                if depth == 0 {
                    return offset + 2;
                }
            }
            _ => {
                offset += 1;
                continue;
            }
        }
        offset += 2;
    }
    tail.len()
}

fn identifier_kind(name: &str, tail: &str) -> Option<SyntaxKind> {
    let tail = tail.trim_start();
    match name {
        "as" | "async" | "await" | "break" | "const" | "continue" | "crate" | "dyn" | "else"
        | "enum" | "extern" | "fn" | "for" | "gen" | "if" | "impl" | "in" | "let" | "loop"
        | "match" | "mod" | "move" | "mut" | "pub" | "ref" | "return" | "self" | "static"
        | "struct" | "super" | "trait" | "type" | "union" | "unsafe" | "use" | "where"
        | "while" => Some(SyntaxKind::Keyword),
        "true" | "false" => Some(SyntaxKind::Number),
        "bool" | "char" | "f32" | "f64" | "i8" | "i16" | "i32" | "i64" | "i128" | "isize"
        | "str" | "u8" | "u16" | "u32" | "u64" | "u128" | "usize" => Some(SyntaxKind::Type),
        _ if tail.starts_with('!') && !tail.starts_with("!=") => Some(SyntaxKind::Attribute),
        _ if name.chars().next().is_some_and(char::is_uppercase) => Some(SyntaxKind::Type),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn colors_literals_and_comments_without_matching_keywords_inside_them() {
        let code = r###"fn sample<'a>(x: &'a str) {
            /* let /* nested */ fn */
            let _ = r##"// Rust 🦀 "# key"##;
            let _ = '\u{20ac}';
            let _ = format!("{}", 1.25e-3_f32);
        }"###;
        let spans = highlight(code);
        let fragments = spans
            .iter()
            .map(|span| &code[span.start..span.end])
            .collect::<Vec<_>>();
        assert_eq!(
            fragments,
            [
                "fn",
                "'a",
                "'a",
                "str",
                "/* let /* nested */ fn */",
                "let",
                r###"r##"// Rust 🦀 "# key"##"###,
                "let",
                r"'\u{20ac}'",
                "let",
                "format",
                "\"{}\"",
                "1.25e-3_f32"
            ],
        );
        assert!(matches!(spans[4].kind, SyntaxKind::Comment));
        assert!(matches!(spans[6].kind, SyntaxKind::String));
        assert!(matches!(spans[10].kind, SyntaxKind::Attribute));
    }

    #[test]
    fn leaves_raw_identifiers_and_inequality_out_of_keyword_and_macro_highlights() {
        let code = "if r#match != crate::VALUE { format !(\"test\", 1..=3u32) }";
        let spans = highlight(code);
        assert_eq!(
            spans
                .iter()
                .map(|span| &code[span.start..span.end])
                .collect::<Vec<_>>(),
            ["if", "crate", "VALUE", "format", "\"test\"", "1", "3u32"],
        );
        assert!(matches!(spans[3].kind, SyntaxKind::Attribute));
    }
}
