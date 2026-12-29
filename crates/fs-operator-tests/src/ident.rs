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

/// The longest type name of a subject.
const TYPE_MOST: usize = 64;

/// A type name as a path segment: an uppercase ASCII letter first, then ASCII letters and digits only (no separator, no keyword).
fn type_ident(text: &str) -> Result<&str, &'static str> {
    let mut characters = text.chars();
    let first = characters.next().ok_or("subject.empty")?;
    let fine = first.is_ascii_uppercase()
        && characters.all(|character| character.is_ascii_alphanumeric())
        && text.len() <= TYPE_MOST;
    if !fine || KEYWORDS.contains(&text) {
        return Err("subject.type");
    }
    Ok(text)
}

/// A method name as a path segment, exactly as written: lowercase ASCII letters, digits and `_`, no digit first, no keyword.
fn method_ident(text: &str) -> Result<&str, &'static str> {
    let fine = !text.is_empty()
        && text.len() <= TYPE_MOST
        && !text.starts_with(|first: char| first.is_ascii_digit())
        && text.chars().all(|character| {
            character.is_ascii_lowercase() || character.is_ascii_digit() || character == '_'
        });
    if !fine || KEYWORDS.contains(&text) {
        return Err("subject.method");
    }
    Ok(text)
}

/// The subject `Type::method` of a case: exactly one `::`, a checked type name and a checked method name, returned as the path text.
pub(crate) fn subject_path(text: &str) -> Result<String, &'static str> {
    let (type_name, method) = text.split_once("::").ok_or("subject.shape")?;
    Ok(format!(
        "{}::{}",
        type_ident(type_name)?,
        method_ident(method)?
    ))
}
