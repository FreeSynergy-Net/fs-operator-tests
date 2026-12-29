//! Rows of the method cases: a constructor or a method judged by its verdict (`r:ok`, `r:err`, `r:some`, `r:none`), and the refusals of a
//! subject or a verdict that could carry code.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{case_slots, generate, refusal_of, row, slot, suite_for, text_of};
use fs_operator_tests::{CaseInput, SuiteInput};

fn method_case(title: &str, subject: &str, rows: Vec<Vec<fs_core_objects::SlotRow>>) -> CaseInput {
    let mut slots = case_slots(title, "my-crate");
    slots.push(slot("subject", subject));
    CaseInput { case: slots, rows }
}

fn one(subject: &str, expected: &str) -> SuiteInput {
    suite_for(
        "my-crate",
        vec![method_case(
            "parse",
            subject,
            vec![row("a row", &["s:x"], expected)],
        )],
    )
}

#[test]
fn a_result_row_is_judged_by_its_verdict() {
    let input = suite_for(
        "my-crate",
        vec![method_case(
            "commit id",
            "CommitId::parse",
            vec![
                row("forty digits", &["s:0123"], "r:ok"),
                row("too short", &["s:01"], "r:err"),
            ],
        )],
    );
    let text = text_of(&input);
    let body = "#[test]\nfn commit_id_forty_digits() {\n    assert!(my_crate::CommitId::parse(\"0123\").is_ok(), \"forty digits\");\n}\n\n#[test]\nfn commit_id_too_short() {\n    assert!(my_crate::CommitId::parse(\"01\").is_err(), \"too short\");\n}\n\n";
    assert!(
        text.ends_with(body),
        "the body of the method rows is the fixed line shapes: {text}"
    );
}

#[test]
fn an_option_row_is_judged_by_its_verdict() {
    let text = text_of(&one("Name::new", "r:some"));
    assert!(
        text.contains("assert!(my_crate::Name::new(\"x\").is_some(), \"a row\");"),
        "{text}"
    );
    let text = text_of(&one("Name::new", "r:none"));
    assert!(
        text.contains("assert!(my_crate::Name::new(\"x\").is_none(), \"a row\");"),
        "{text}"
    );
}

#[test]
fn a_method_row_may_take_numbers_and_flags() {
    let input = suite_for(
        "my-crate",
        vec![method_case(
            "range",
            "Range::new",
            vec![row("both", &["i:1", "i:5", "b:true"], "r:ok")],
        )],
    );
    let text = text_of(&input);
    assert!(
        text.contains("my_crate::Range::new(1_i64, 5_i64, true).is_ok()"),
        "{text}"
    );
}

#[test]
fn the_subject_is_part_of_the_digest() {
    let first = generate(&one("Name::new", "r:ok"));
    let second = generate(&one("Name::parse", "r:ok"));
    assert_ne!(first, second, "another subject is another file");
}

#[test]
fn a_hostile_row_name_stays_a_string_literal() {
    let input = suite_for(
        "my-crate",
        vec![method_case(
            "parse",
            "Name::new",
            vec![row("a row", &["s:\"); evil(\""], "r:ok")],
        )],
    );
    let text = text_of(&input);
    assert!(
        text.contains("Name::new(\"\\\"); evil(\\\"\").is_ok()"),
        "the argument is escaped: {text}"
    );
}

#[test]
fn a_subject_that_is_not_one_type_and_one_method_is_refused() {
    for (subject, code) in [
        ("parse", "subject.shape"),
        ("", "subject.shape"),
        ("Name::", "subject.method"),
        ("::new", "subject.empty"),
        ("name::new", "subject.type"),
        ("Name::New", "subject.method"),
        ("Na-me::new", "subject.type"),
        ("Name::new()", "subject.method"),
        ("Name::new; evil", "subject.method"),
        ("Name::a::b", "subject.method"),
        ("Name::fn", "subject.method"),
        ("Self::new", "subject.type"),
        ("Name::1new", "subject.method"),
        ("crate::new", "subject.type"),
        ("Name ::new", "subject.type"),
    ] {
        assert_eq!(
            refusal_of(&one(subject, "r:ok")),
            code,
            "the subject {subject:?}"
        );
    }
}

#[test]
fn a_method_row_needs_a_verdict_and_a_function_row_a_literal() {
    for expected in ["s:ok", "i:1", "b:true", "r:fine", "r:ok ", ""] {
        assert_eq!(
            refusal_of(&one("Name::new", expected)),
            "row.expected-not-verdict",
            "the expected value {expected:?}"
        );
    }
    let function = suite_for(
        "my-crate",
        vec![common::case(
            "parse",
            "my-crate",
            vec![row("a row", &["s:x"], "r:ok")],
        )],
    );
    assert_eq!(refusal_of(&function), "literal.untyped");
}

#[test]
fn a_second_subject_slot_is_refused() {
    let mut slots = case_slots("parse", "my-crate");
    slots.push(slot("subject", "Name::new"));
    slots.push(slot("subject", "Name::parse"));
    let input = suite_for(
        "my-crate",
        vec![CaseInput {
            case: slots,
            rows: vec![row("a row", &["s:x"], "r:ok")],
        }],
    );
    assert_eq!(refusal_of(&input), "case.slot-duplicate");
}
