//! Static extraction of utility candidates from templates and modules.

use std::collections::HashSet;

use utilitycss_compiler::CandidateInput;

const SEMANTIC_RECIPE_PREFIX: &str = "ui-";
pub(crate) fn without_css_comments(content: &str) -> String {
    let bytes = content.as_bytes();
    let mut output = String::with_capacity(content.len());
    let mut cursor = 0;
    let mut copied = 0;
    let mut quote = None;
    while cursor < bytes.len() {
        let byte = bytes[cursor];
        if let Some(active_quote) = quote {
            if byte == b'\\' {
                cursor += 2;
                continue;
            }
            if byte == active_quote {
                quote = None;
            }
            cursor += 1;
            continue;
        }
        if matches!(byte, b'\'' | b'"') {
            quote = Some(byte);
            cursor += 1;
            continue;
        }
        if byte == b'/' && bytes.get(cursor + 1) == Some(&b'*') {
            output.push_str(&content[copied..cursor]);
            cursor += 2;
            while cursor + 1 < bytes.len() && !(bytes[cursor] == b'*' && bytes[cursor + 1] == b'/')
            {
                cursor += 1;
            }
            cursor = (cursor + 2).min(bytes.len());
            copied = cursor;
            continue;
        }
        cursor += 1;
    }
    output.push_str(&content[copied..]);
    output
}
fn selector_prelude_classes(prelude: &str, classes: &mut HashSet<String>) {
    let bytes = prelude.as_bytes();
    let mut cursor = 0;
    let mut parentheses = 0usize;
    let mut bracket_depth = 0usize;
    let mut quote = None;
    while cursor < bytes.len() {
        let byte = bytes[cursor];
        if let Some(active_quote) = quote {
            if byte == b'\\' {
                cursor += 2;
                continue;
            }
            if byte == active_quote {
                quote = None;
            }
            cursor += 1;
            continue;
        }
        match byte {
            b'\'' | b'"' => quote = Some(byte),
            b'(' => parentheses += 1,
            b')' => parentheses = parentheses.saturating_sub(1),
            b'[' => bracket_depth += 1,
            b']' => bracket_depth = bracket_depth.saturating_sub(1),
            b'.' if parentheses == 0
                && bracket_depth == 0
                && cursor + 1 < bytes.len()
                && (bytes[cursor + 1].is_ascii_alphabetic() || bytes[cursor + 1] == b'_') =>
            {
                let start = cursor + 1;
                let mut end = start;
                while end < bytes.len()
                    && (bytes[end].is_ascii_alphanumeric() || matches!(bytes[end], b'_' | b'-'))
                {
                    end += 1;
                }
                if end > start {
                    classes.insert(prelude[start..end].to_owned());
                }
                cursor = end;
                continue;
            }
            _ => {}
        }
        cursor += 1;
    }
}

pub(crate) fn semantic_recipe_classes(content: &str) -> HashSet<String> {
    let content = without_css_comments(content);
    let bytes = content.as_bytes();
    let mut classes = HashSet::new();
    let mut cursor = 0;
    let mut prelude_start = 0;
    let mut quote = None;
    while cursor < bytes.len() {
        let byte = bytes[cursor];
        if let Some(active_quote) = quote {
            if byte == b'\\' {
                cursor += 2;
                continue;
            }
            if byte == active_quote {
                quote = None;
            }
            cursor += 1;
            continue;
        }
        match byte {
            b'\'' | b'"' => quote = Some(byte),
            b'{' => {
                let prelude = content[prelude_start..cursor].trim();
                if !prelude.starts_with('@') {
                    selector_prelude_classes(prelude, &mut classes);
                }
                cursor += 1;
                prelude_start = cursor;
                continue;
            }
            b'}' | b';' => prelude_start = cursor + 1,
            _ => {}
        }
        cursor += 1;
    }
    classes
}

fn push_token_candidates(
    content: &str,
    start: usize,
    end: usize,
    candidates: &mut Vec<CandidateInput>,
) {
    let mut cursor = start;
    while cursor < end {
        while cursor < end && content.as_bytes()[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        let token_start = cursor;
        while cursor < end && !content.as_bytes()[cursor].is_ascii_whitespace() {
            cursor += 1;
        }
        if token_start < cursor {
            let raw = &content[token_start..cursor];
            if raw.starts_with(SEMANTIC_RECIPE_PREFIX) {
                continue;
            }
            if let Some(span) = utilitycss_span::Span::new(token_start as u32, cursor as u32) {
                candidates.push(CandidateInput::new(raw, span));
            }
        }
    }
}

fn attribute_boundary(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || matches!(byte, b'_' | b'-' | b':')
}

fn looks_like_regex_literal_start(bytes: &[u8], cursor: usize) -> bool {
    let mut previous = cursor;
    while previous > 0 && bytes[previous - 1].is_ascii_whitespace() {
        previous -= 1;
    }
    if previous == 0 {
        return true;
    }
    if bytes[previous - 1] == b'!' {
        return previous < 2
            || !(bytes[previous - 2].is_ascii_alphanumeric()
                || matches!(bytes[previous - 2], b'_' | b')' | b']'));
    }
    matches!(
        bytes[previous - 1],
        b'{' | b'['
            | b'('
            | b'='
            | b':'
            | b','
            | b'?'
            | b';'
            | b'&'
            | b'|'
            | b'+'
            | b'-'
            | b'*'
            | b'%'
            | b'^'
            | b'~'
            | b'<'
            | b'>'
    )
}

fn skip_regex_literal(bytes: &[u8], mut cursor: usize, end: usize) -> usize {
    let mut character_class = false;
    cursor += 1;
    while cursor < end {
        let byte = bytes[cursor];
        if byte == b'\\' {
            cursor += 2;
            continue;
        }
        if byte == b'[' {
            character_class = true;
        } else if byte == b']' {
            character_class = false;
        } else if byte == b'/' && !character_class {
            cursor += 1;
            while cursor < end && bytes[cursor].is_ascii_alphabetic() {
                cursor += 1;
            }
            return cursor;
        }
        cursor += 1;
    }
    cursor
}

fn push_static_class_attribute_candidates(
    content: &str,
    start: usize,
    end: usize,
    candidates: &mut Vec<CandidateInput>,
) {
    let bytes = content.as_bytes();
    let mut cursor = start;
    let mut expression_depth = 0usize;
    let mut token_start = None;
    let mut quote = None;
    let mut line_comment = false;
    let mut block_comment = false;
    while cursor < end {
        let byte = bytes[cursor];
        if line_comment {
            if matches!(byte, b'\n' | b'\r') {
                line_comment = false;
            }
            cursor += 1;
            continue;
        }
        if block_comment {
            if byte == b'*' && bytes.get(cursor + 1) == Some(&b'/') {
                block_comment = false;
                cursor += 2;
            } else {
                cursor += 1;
            }
            continue;
        }
        if let Some(active_quote) = quote {
            if byte == b'\\' {
                cursor += 2;
                continue;
            }
            if byte == active_quote {
                quote = None;
            }
            cursor += 1;
            continue;
        }
        if expression_depth > 0 && byte == b'/' {
            if bytes.get(cursor + 1) == Some(&b'/') {
                line_comment = true;
                cursor += 2;
                continue;
            }
            if bytes.get(cursor + 1) == Some(&b'*') {
                block_comment = true;
                cursor += 2;
                continue;
            }
        }
        if expression_depth > 0
            && byte == b'/'
            && !matches!(bytes.get(cursor + 1), Some(b'/') | Some(b'*'))
            && looks_like_regex_literal_start(bytes, cursor)
        {
            cursor = skip_regex_literal(bytes, cursor, end);
            continue;
        }
        if expression_depth > 0 && matches!(byte, b'\'' | b'"' | b'`') {
            quote = Some(byte);
            cursor += 1;
            continue;
        }
        if byte == b'{' {
            if let Some(token) = token_start.take() {
                push_token_candidates(content, token, cursor, candidates);
            }
            expression_depth += 1;
        } else if byte == b'}' && expression_depth > 0 {
            expression_depth -= 1;
        } else if expression_depth == 0 && byte.is_ascii_whitespace() {
            if let Some(token) = token_start.take() {
                push_token_candidates(content, token, cursor, candidates);
            }
        } else if expression_depth == 0 && token_start.is_none() {
            token_start = Some(cursor);
        }
        cursor += 1;
    }
    if let Some(token) = token_start {
        push_token_candidates(content, token, end, candidates);
    }
}

fn extract_class_attributes(content: &str, candidates: &mut Vec<CandidateInput>) {
    for (pattern, quote) in [("class=\"", b'"'), ("class='", b'\'')] {
        let mut cursor = 0;
        while let Some(relative) = content[cursor..].find(pattern) {
            let start = cursor + relative;
            if start > 0 && attribute_boundary(content.as_bytes()[start - 1]) {
                cursor = start + pattern.len();
                continue;
            }
            let value_start = start + pattern.len();
            let Some(value_len) = content[value_start..].find(quote as char) else {
                break;
            };
            let value_end = value_start + value_len;
            push_static_class_attribute_candidates(content, value_start, value_end, candidates);
            cursor = value_end + 1;
        }
    }
}

fn extract_string_literals(
    content: &str,
    start: usize,
    end: usize,
    candidates: &mut Vec<CandidateInput>,
) {
    let mut cursor = start;
    while cursor < end {
        let quote = content.as_bytes()[cursor];
        if !matches!(quote, b'\'' | b'"' | b'`') {
            cursor += 1;
            continue;
        }
        let value_start = cursor + 1;
        let mut value_end = value_start;
        while value_end < end {
            if content.as_bytes()[value_end] == b'\\' {
                value_end += 2;
                continue;
            }
            if content.as_bytes()[value_end] == quote {
                break;
            }
            value_end += 1;
        }
        if value_end >= end {
            break;
        }
        push_token_candidates(content, value_start, value_end, candidates);
        cursor = value_end + 1;
    }
}

fn class_attribute_value(
    content: &str,
    start: usize,
    pattern: &str,
    quote: char,
) -> Option<(usize, usize)> {
    let value_start = start + pattern.len();
    let value_len = content.get(value_start..)?.find(quote)?;
    Some((value_start, value_start + value_len))
}

fn extract_bound_class_attributes(content: &str, candidates: &mut Vec<CandidateInput>) {
    for (pattern, quote, direct) in [
        (":class=\"", '"', true),
        (":class='", '\'', true),
        ("v-bind:class=\"", '"', false),
        ("v-bind:class='", '\'', false),
    ] {
        let mut cursor = 0;
        while let Some(relative) = content[cursor..].find(pattern) {
            let start = cursor + relative;
            if direct && start > 0 && attribute_boundary(content.as_bytes()[start - 1]) {
                cursor = start + pattern.len();
                continue;
            }
            let Some((value_start, value_end)) =
                class_attribute_value(content, start, pattern, quote)
            else {
                break;
            };
            extract_string_literals(content, value_start, value_end, candidates);
            cursor = value_end + 1;
        }
    }
}

fn extract_svelte_class_directives(content: &str, candidates: &mut Vec<CandidateInput>) {
    let mut cursor = 0;
    while let Some(relative) = content[cursor..].find("class:") {
        let start = cursor + relative;
        if start > 0 && attribute_boundary(content.as_bytes()[start - 1]) {
            cursor = start + "class:".len();
            continue;
        }
        let name_start = start + "class:".len();
        let mut name_end = name_start;
        while name_end < content.len()
            && !matches!(content.as_bytes()[name_end], b'=' | b'>' | b'/')
            && !content.as_bytes()[name_end].is_ascii_whitespace()
        {
            name_end += 1;
        }
        if name_end > name_start {
            if let Some(span) = utilitycss_span::Span::new(name_start as u32, name_end as u32) {
                candidates.push(CandidateInput::new(&content[name_start..name_end], span));
            }
        }
        cursor = name_end.max(name_start);
    }
}

fn extract_class_constants(content: &str, candidates: &mut Vec<CandidateInput>) {
    let mut cursor = 0;
    while let Some(relative) = content[cursor..].find("const ") {
        let const_start = cursor + relative + "const ".len();
        let identifier_end = content[const_start..]
            .find(|character: char| !(character.is_ascii_alphanumeric() || character == '_'))
            .map_or(content.len(), |length| const_start + length);
        let identifier = &content[const_start..identifier_end];
        cursor = identifier_end;
        if !identifier.ends_with("_CLASSES") {
            continue;
        }
        let mut position = identifier_end;
        while position < content.len() && content.as_bytes()[position].is_ascii_whitespace() {
            position += 1;
        }
        if content.as_bytes().get(position) != Some(&b'=') {
            continue;
        }
        position += 1;
        while position < content.len() && content.as_bytes()[position].is_ascii_whitespace() {
            position += 1;
        }
        let Some(&quote) = content.as_bytes().get(position) else {
            continue;
        };
        if !matches!(quote, b'\'' | b'"' | b'`') {
            continue;
        }
        let value_start = position + 1;
        let Some(value_len) = content[value_start..].find(quote as char) else {
            continue;
        };
        let value_end = value_start + value_len;
        push_token_candidates(content, value_start, value_end, candidates);
        cursor = value_end + 1;
    }
}

/// Static extraction surfaces understood by the TikTools adapter.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StaticExtractionMode {
    /// HTML-like templates: class attributes/bindings plus `_CLASSES` constants.
    ClassAttributesAndConstants,
    /// TypeScript/JavaScript modules: `_CLASSES` constants only.
    ConstantsOnly,
}

/// Extracts only statically declared utility candidates supported by TikTools.
///
/// Generic full-text scanning sees ordinary TypeScript (`foo?.bar`, SVG path
/// data, object keys) as Tailwind-like variant syntax and correctly reports it
/// as invalid input. The host-side extractor therefore narrows scanning to Vue
/// or HTML `class` attributes, static string literals in Vue class bindings,
/// plus `_CLASSES` string constants, the convention used by the sandboxed plugin
/// UI. This keeps the compiler adapter thin instead of teaching Rust compiler
/// semantics to TypeScript.
pub fn extract_static_candidates(content: &str, mode: StaticExtractionMode) -> Vec<CandidateInput> {
    let mut candidates = Vec::new();
    if mode == StaticExtractionMode::ClassAttributesAndConstants {
        extract_class_attributes(content, &mut candidates);
        extract_bound_class_attributes(content, &mut candidates);
        extract_svelte_class_directives(content, &mut candidates);
    }
    extract_class_constants(content, &mut candidates);
    candidates
}
