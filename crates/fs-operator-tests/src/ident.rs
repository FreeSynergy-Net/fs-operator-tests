//! The identifier filter: the only way a name from the database becomes part of a Rust path.
//!
//! Pattern: Guard (a name passes a closed filter or it is refused).
//!
//! Written with AI help (Claude Sonnet 5.5).

/// Words that may never be an identifier.
const KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "typeof", "unsized", "virtual", "yield", "try", "gen",
];

/// What a filter accepts besides lowercase letters, digits and the separators `-` and `_`.
#[derive(Clone, Copy)]
struct Accept {
    /// Whether a space is a separator.
    space: bool,
    /// Whether uppercase ASCII letters pass.
    upper: bool,
}

fn filter(text: &str, accept: Accept) -> Result<String, &'static str> {
    let mut out = String::new();
    let mut pending = false;
    for character in text.chars() {
        if character == '_' || character == '-' || (character == ' ' && accept.space) {
            pending = !out.is_empty();
        } else if character.is_ascii_lowercase()
            || character.is_ascii_digit()
            || (accept.upper && character.is_ascii_uppercase())
        {
            if pending {
                out.push('_');
                pending = false;
            }
            out.push(character);
        } else {
            return Err("ident.char");
        }
    }
    if out.is_empty() {
        return Err("ident.empty");
    }
    if out.starts_with(|first: char| first.is_ascii_digit()) {
        return Err("ident.digit-first");
    }
    if KEYWORDS.contains(&out.as_str()) {
        return Err("ident.keyword");
    }
    Ok(out)
}

/// A name as a snake-case identifier: lowercase letters and digits, with space, `-` and `_` as one separator.
pub(crate) fn snake_ident(text: &str) -> Result<String, &'static str> {
    filter(
        text,
        Accept {
            space: true,
            upper: false,
        },
    )
}

/// A crate name as a path segment: ASCII letters, digits, `-` and `_`; `-` becomes `_`.
pub(crate) fn crate_ident(text: &str) -> Result<String, &'static str> {
    filter(
        text,
        Accept {
            space: false,
            upper: true,
        },
    )
}
