//! The shadow of the first real suite: the accept and refuse rows of `fs-object-commit-id` (its `tests/rows.rs`) as method rows of the case
//! `CommitId::parse`. The hand-written file stays where it is; this proves that the generator can say what that crate says.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{case_slots, row, slot, suite_for, text_of};
use fs_operator_tests::CaseInput;

const SHA1: &str = "0123456789abcdef0123456789abcdef01234567";
const SHA256: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

fn parse_row(name: &str, raw: &str, verdict: &str) -> Vec<fs_core_objects::SlotRow> {
    row(name, &[&format!("s:{raw}")], verdict)
}

fn suite_rows() -> Vec<Vec<fs_core_objects::SlotRow>> {
    let mut rows = vec![
        parse_row("sha1 plain", SHA1, "r:ok"),
        parse_row("sha1 with prefix", &format!("sha1:{SHA1}"), "r:ok"),
        parse_row("sha256 with prefix", &format!("sha256:{SHA256}"), "r:ok"),
        parse_row("sha1 upper case", &SHA1.to_uppercase(), "r:ok"),
        parse_row("sha256 without prefix", SHA256, "r:err"),
        parse_row(
            "sha1 prefix on 64 digits",
            &format!("sha1:{SHA256}"),
            "r:err",
        ),
        parse_row(
            "sha256 prefix on 40 digits",
            &format!("sha256:{SHA1}"),
            "r:err",
        ),
        parse_row("empty", "", "r:err"),
        parse_row("not hex", "HEAD", "r:err"),
        parse_row("leading space", &format!(" {SHA1}"), "r:err"),
        parse_row("unknown prefix", &format!("md5:{SHA1}"), "r:err"),
        parse_row("prefix in capitals", &format!("SHA256:{SHA256}"), "r:err"),
    ];
    for length in [1_usize, 7, 39, 41, 63, 65] {
        rows.push(parse_row(
            &format!("length {length}"),
            &"a".repeat(length),
            "r:err",
        ));
    }
    rows
}

fn commit_id_suite() -> fs_operator_tests::SuiteInput {
    let mut slots = case_slots("commit id", "fs-object-commit-id");
    slots.push(slot("subject", "CommitId::parse"));
    suite_for(
        "fs-object-commit-id",
        vec![CaseInput {
            case: slots,
            rows: suite_rows(),
        }],
    )
}

#[test]
fn the_accept_and_refuse_rows_of_the_commit_id_become_one_test_each() {
    let text = text_of(&commit_id_suite());
    assert_eq!(
        text.matches("#[test]").count(),
        suite_rows().len(),
        "one test per row: {text}"
    );
    assert!(
        text.contains(&format!(
            "assert!(fs_object_commit_id::CommitId::parse(\"{SHA1}\").is_ok(), \"sha1 plain\");"
        )),
        "{text}"
    );
    assert!(
        text.contains("fn commit_id_length_65() {"),
        "the function name is the case and the row: {text}"
    );
}

#[test]
fn the_shadow_file_is_reproducible() {
    assert_eq!(text_of(&commit_id_suite()), text_of(&commit_id_suite()));
}
