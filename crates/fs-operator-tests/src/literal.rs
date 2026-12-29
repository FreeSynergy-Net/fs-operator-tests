//! The typed literal writer: the only way a database value reaches the generated code.
//!
//! A value is a tagged text: `s:<text>` is a string, `i:<digits>` a whole number, `b:true` or `b:false` a flag. The output is built from
//! the parsed value, never spliced from the original text, and contains only printable ASCII.
//!
//! Pattern: Smart constructor (a literal is built from the parsed value, never from the original text).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::fmt::Write;

/// The longest value text accepted, in bytes.
const CEILING: usize = 4096;

/// The Rust literal for a tagged value, or the code of the refusal.
pub(crate) fn write_literal(value: &str) -> Result<String, &'static str> {
    if value.len() > CEILING {
        return Err("literal.too-long");
    }
    if let Some(text) = value.strip_prefix("s:") {
        return Ok(string_literal(text));
    }
    if let Some(digits) = value.strip_prefix("i:") {
        return number_literal(digits);
    }
    match value.strip_prefix("b:") {
        Some("true") => Ok("true".to_owned()),
        Some("false") => Ok("false".to_owned()),
        _ => Err("literal.untyped"),
    }
}

fn number_literal(text: &str) -> Result<String, &'static str> {
    let digits = text.strip_prefix('-').unwrap_or(text);
    if digits.is_empty() || !digits.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err("literal.number");
    }
    let number: i64 = text.parse().map_err(|_| "literal.number")?;
    Ok(format!("{number}_i64"))
}

fn string_literal(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for character in text.chars() {
        match character {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            ' '..='~' => out.push(character),
            other => {
                let _ = write!(out, "\\u{{{:X}}}", u32::from(other));
            }
        }
    }
    out.push('"');
    out
}
