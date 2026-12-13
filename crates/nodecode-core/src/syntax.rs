#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
    Plain,
    Keyword,
    Type,
    StringLit,
    Number,
    Comment,
    Function,
    Operator,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum LineState {
    #[default]
    Normal,
    InBlockComment,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub start: usize,
    pub end: usize,
    pub kind: TokenKind,
}

const RUST_KEYWORDS: &[&str] = &[
    "fn", "let", "mut", "const", "static", "pub", "use", "mod", "struct", "enum",
    "impl", "trait", "for", "in", "while", "loop", "if", "else", "match", "return",
    "break", "continue", "as", "ref", "move", "async", "await", "where", "type",
    "unsafe", "extern", "crate", "self", "super",
];

const CPP_KEYWORDS: &[&str] = &[
    "auto", "break", "case", "class", "const", "constexpr", "continue", "default",
    "delete", "do", "else", "enum", "explicit", "extern", "for", "friend", "goto",
    "if", "inline", "namespace", "new", "nullptr", "operator", "private", "protected",
    "public", "return", "sizeof", "static", "struct", "switch", "template", "this",
    "throw", "try", "catch", "typedef", "typename", "union", "using", "virtual", "while",
];

const BUILTIN_TYPES: &[&str] = &[
    "u8", "u16", "u32", "u64", "u128", "usize",
    "i8", "i16", "i32", "i64", "i128", "isize",
    "f32", "f64", "bool", "char", "str", "String", "Vec", "Option", "Result",
    "int", "long", "short", "float", "double", "void", "size_t", "uint64_t",
];

/// Highlights a single line and returns (spans, ending_line_state)
pub fn highlight_line(line: &str, mut state: LineState, ext: &str) -> (Vec<Span>, LineState) {
    let mut spans = Vec::new();
    let bytes = line.as_bytes();
    let len = bytes.len();
    let mut i = 0;

    let keywords = match ext {
        "c" | "cpp" | "cc" | "cxx" | "h" | "hpp" => CPP_KEYWORDS,
        _ => RUST_KEYWORDS,
    };

    while i < len {
        // 1. Inside multi-line block comment /* ... */
        if state == LineState::InBlockComment {
            let start = i;
            while i < len {
                if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    state = LineState::Normal;
                    break;
                }
                i += 1;
            }
            spans.push(Span { start, end: i, kind: TokenKind::Comment });
            continue;
        }

        // 2. Single-line comment //
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'/' {
            spans.push(Span { start: i, end: len, kind: TokenKind::Comment });
            break;
        }

        // 3. Start of block comment /*
        if i + 1 < len && bytes[i] == b'/' && bytes[i + 1] == b'*' {
            let start = i;
            i += 2;
            state = LineState::InBlockComment;
            while i < len {
                if i + 1 < len && bytes[i] == b'*' && bytes[i + 1] == b'/' {
                    i += 2;
                    state = LineState::Normal;
                    break;
                }
                i += 1;
            }
            spans.push(Span { start, end: i, kind: TokenKind::Comment });
            continue;
        }

        // 4. String literals "..."
        if bytes[i] == b'"' {
            let start = i;
            i += 1;
            while i < len {
                if bytes[i] == b'\\' && i + 1 < len {
                    i += 2;
                    continue;
                }
                if bytes[i] == b'"' {
                    i += 1;
                    break;
                }
                i += 1;
            }
            spans.push(Span { start, end: i, kind: TokenKind::StringLit });
            continue;
        }

        // 5. Numbers (0-9)
        if bytes[i].is_ascii_digit() {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_' || bytes[i] == b'.') {
                i += 1;
            }
            spans.push(Span { start, end: i, kind: TokenKind::Number });
            continue;
        }

        // 6. Identifiers, Keywords, Types, and Function calls
        if bytes[i].is_ascii_alphabetic() || bytes[i] == b'_' {
            let start = i;
            while i < len && (bytes[i].is_ascii_alphanumeric() || bytes[i] == b'_') {
                i += 1;
            }
            let word = &line[start..i];
            let next_non_ws = bytes[i..].iter().find(|b| !b.is_ascii_whitespace());

            let kind = if keywords.contains(&word) {
                TokenKind::Keyword
            } else if BUILTIN_TYPES.contains(&word) || word.starts_with(|c: char| c.is_ascii_uppercase()) {
                TokenKind::Type
            } else if next_non_ws == Some(&b'(') {
                TokenKind::Function
            } else {
                TokenKind::Plain
            };
            spans.push(Span { start, end: i, kind });
            continue;
        }

        // 7. Operators & punctuation
        if !bytes[i].is_ascii_whitespace() {
            spans.push(Span { start: i, end: i + 1, kind: TokenKind::Operator });
            i += 1;
            continue;
        }

        // 8. Whitespace
        let start = i;
        while i < len && bytes[i].is_ascii_whitespace() {
            i += 1;
        }
        spans.push(Span { start, end: i, kind: TokenKind::Plain });
    }

    (spans, state)
}
