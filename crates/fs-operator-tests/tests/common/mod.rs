//! Helpers the test files share.
//!
//! Written with AI help (Claude Sonnet 5.5).
#![allow(dead_code)]

use fs_core_objects::{SlotRow, SlotValue};
use fs_core_operators::{Generated, Operator, Outcome};
use fs_operator_tests::{CaseInput, GenerateTestFile, SuiteInput};

pub fn slot(name: &str, value: &str) -> SlotRow {
    SlotRow {
        slot: name.to_owned(),
        kind: "text".to_owned(),
        kind_version: 1,
        value: SlotValue::Text(value.to_owned()),
    }
}

pub fn row(name: &str, inputs: &[&str], expected: &str) -> Vec<SlotRow> {
    let mut rows = vec![slot("name", name)];
    for value in inputs {
        rows.push(slot("inputs", value));
    }
    rows.push(slot("expected", expected));
    rows
}

pub fn case_slots(title: &str, crate_name: &str) -> Vec<SlotRow> {
    vec![
        slot("title", title),
        slot("crate", crate_name),
        slot("testKind", "unit"),
    ]
}

pub fn case(title: &str, crate_name: &str, rows: Vec<Vec<SlotRow>>) -> CaseInput {
    CaseInput {
        case: case_slots(title, crate_name),
        rows,
    }
}

pub fn reference_case(title: &str, rows: Vec<Vec<SlotRow>>) -> CaseInput {
    let mut slots = case_slots(title, "my-crate");
    slots.push(slot("referenceFile", "tests/by_hand.rs"));
    CaseInput { case: slots, rows }
}

/// A suite whose crate under test is the crate of its first case (a suite without a case names `my-crate`).
pub fn suite(cases: Vec<CaseInput>) -> SuiteInput {
    let under_test = cases
        .first()
        .and_then(|first| first.case.iter().find(|row| row.slot == "crate"))
        .and_then(|row| match &row.value {
            SlotValue::Text(text) => Some(text.clone()),
            _ => None,
        })
        .unwrap_or_else(|| "my-crate".to_owned());
    suite_for(&under_test, cases)
}

/// A suite whose host hands in `crate_under_test`.
pub fn suite_for(crate_under_test: &str, cases: Vec<CaseInput>) -> SuiteInput {
    SuiteInput {
        crate_under_test: crate_under_test.to_owned(),
        suite: vec![slot("title", "a suite")],
        cases,
    }
}

pub fn one_row_suite(
    title: &str,
    crate_name: &str,
    name: &str,
    inputs: &[&str],
    expected: &str,
) -> SuiteInput {
    suite(vec![case(
        title,
        crate_name,
        vec![row(name, inputs, expected)],
    )])
}

pub fn generate(input: &SuiteInput) -> Outcome<Generated> {
    GenerateTestFile.decide(input)
}

/// The generated file text; panics when the generator did not say yes.
pub fn text_of(input: &SuiteInput) -> String {
    match generate(input) {
        Outcome::Yes(generated) => String::from_utf8(generated.bytes).expect("the file is UTF-8"),
        other => panic!("expected a file, got {other:?}"),
    }
}

/// The refusal code; panics when the generator did not refuse.
pub fn refusal_of(input: &SuiteInput) -> String {
    match generate(input) {
        Outcome::No(refusal) => {
            assert_eq!(refusal.by, "generate-test-file");
            refusal.code
        }
        other => panic!("expected a refusal, got {other:?}"),
    }
}
