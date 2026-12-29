//! The typed literal writer, seen through the generator.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{generate, one_row_suite};
use fs_core_operators::Outcome;

/// The literal written for one input value, or the refusal code.
fn literal_of(value: &str) -> Result<String, String> {
    let input = one_row_suite("f", "c", "r", &[value], "b:true");
    match generate(&input) {
        Outcome::Yes(generated) => {
            let text = String::from_utf8(generated.bytes).unwrap();
            let line = text
                .lines()
                .find(|line| line.starts_with("    assert_eq!("))
                .expect("an assert line")
                .to_owned();
            let inner = line
                .strip_prefix("    assert_eq!(c::f(")
                .and_then(|rest| rest.strip_suffix("), true);"))
                .expect("the known shape");
            Ok(inner.to_owned())
        }
        Outcome::No(refusal) => Err(refusal.code),
        other => panic!("unexpected {other:?}"),
    }
}

#[test]
fn table() {
    let table: &[(&str, Result<&str, &str>)] = &[
        ("s:", Ok("\"\"")),
        ("s:abc", Ok("\"abc\"")),
        ("s:a\"b", Ok("\"a\\\"b\"")),
        ("s:a\\b", Ok("\"a\\\\b\"")),
        ("s:a\nb\r\t", Ok("\"a\\nb\\r\\t\"")),
        ("s:\0", Ok("\"\\0\"")),
        ("s:\u{1}", Ok("\"\\u{1}\"")),
        ("s:\u{7f}", Ok("\"\\u{7F}\"")),
        ("s:é", Ok("\"\\u{E9}\"")),
        ("s:\u{1F600}", Ok("\"\\u{1F600}\"")),
        ("i:5", Ok("5_i64")),
        ("i:-5", Ok("-5_i64")),
        ("i:007", Ok("7_i64")),
        ("b:true", Ok("true")),
        ("b:false", Ok("false")),
        ("i:+5", Err("literal.number")),
        ("i:0x10", Err("literal.number")),
        ("i:99999999999999999999", Err("literal.number")),
        ("i:", Err("literal.number")),
        ("b:", Err("literal.untyped")),
        ("b:maybe", Err("literal.untyped")),
    ];
    for &(value, want) in table {
        let want = want.map(str::to_owned).map_err(str::to_owned);
        assert_eq!(literal_of(value), want, "value {value:?}");
    }
}

#[test]
fn untyped_values_are_refused() {
    for value in ["", "abc", "x:abc", "S:abc", "5", "true", "s"] {
        assert_eq!(
            literal_of(value),
            Err("literal.untyped".to_owned()),
            "value {value:?}"
        );
    }
}

#[test]
fn length_ceiling() {
    let ok = format!("s:{}", "a".repeat(4094));
    assert!(literal_of(&ok).is_ok());
    let long = format!("s:{}", "a".repeat(4095));
    assert_eq!(literal_of(&long), Err("literal.too-long".to_owned()));
}

#[test]
fn number_is_written_from_the_parsed_value() {
    assert_eq!(literal_of("i:-0"), Ok("0_i64".to_owned()));
    assert_eq!(
        literal_of("i:9223372036854775807"),
        Ok("9223372036854775807_i64".to_owned())
    );
    assert_eq!(
        literal_of("i:9223372036854775808"),
        Err("literal.number".to_owned())
    );
}
