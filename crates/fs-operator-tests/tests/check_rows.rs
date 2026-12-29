//! Rows of the check: a clean file, and every way a file can differ from what the generator wrote.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{case, generate, row, suite};
use fs_core_operators::kit::{row_names_itself, row_pure};
use fs_core_operators::{Operator, Outcome};
use fs_operator_tests::{CheckInput, CheckTestFile, Problem};

fn checker() -> CheckTestFile<Problem> {
    CheckTestFile::new(|problem| problem)
}

fn found(file: Vec<u8>, expected_digest: &str) -> Vec<Problem> {
    let input = CheckInput {
        file,
        expected_digest: expected_digest.to_owned(),
        expected_body_digest: expected_body_digest(),
    };
    match checker().decide(&input) {
        Outcome::Yes(list) => list,
        other => panic!("a check always answers yes with a list, got {other:?}"),
    }
}

/// The body digest of what the generator gives now for the suite of `generated`.
fn expected_body_digest() -> String {
    match generate(&sample_suite()) {
        Outcome::Yes(file) => {
            CheckInput::from_generated(Vec::new(), &file)
                .expect("the generator's own file has a header")
                .expected_body_digest
        }
        other => panic!("expected a file, got {other:?}"),
    }
}

fn sample_suite() -> fs_operator_tests::SuiteInput {
    suite(vec![case(
        "add",
        "my-crate",
        vec![row("one", &["i:1"], "i:2"), row("two", &["i:2"], "i:3")],
    )])
}

fn generated() -> (Vec<u8>, String) {
    match generate(&sample_suite()) {
        Outcome::Yes(file) => (file.bytes, file.digest),
        other => panic!("expected a file, got {other:?}"),
    }
}

#[test]
fn clean_file_has_no_finding() {
    let (file, digest) = generated();
    assert!(
        found(file, &digest).is_empty(),
        "a clean file has no finding"
    );
}

#[test]
fn header_missing() {
    let (file, digest) = generated();
    let text = String::from_utf8(file).unwrap();
    let body_only = text.splitn(4, '\n').nth(3).unwrap().as_bytes().to_vec();
    assert_eq!(found(body_only, &digest), vec![Problem::HeaderMissing]);
}

#[test]
fn digest_differs() {
    let (file, digest) = generated();
    let other = format!("sha256:{}", "0".repeat(64));
    assert_ne!(digest, other);
    assert_eq!(found(file, &other), vec![Problem::DigestDiffers]);
}

#[test]
fn body_edited_by_one_byte() {
    let (mut file, digest) = generated();
    let last = file.len() - 3;
    file[last] = b'x';
    assert_eq!(found(file, &digest), vec![Problem::BodyEdited]);
}

#[test]
fn header_edited() {
    let (file, digest) = generated();
    let text = String::from_utf8(file).unwrap();
    let first = text.replacen("do not edit", "please edit", 1);
    assert_eq!(
        found(first.into_bytes(), &digest),
        vec![Problem::HeaderMissing]
    );
    let upper = text.replacen("sha256:", "sha256:A", 1);
    assert_eq!(
        found(upper.into_bytes(), &digest),
        vec![Problem::HeaderMissing]
    );
    let short = text.replacen("// body-digest: sha256:", "// body-digest: sha512:", 1);
    assert_eq!(
        found(short.into_bytes(), &digest),
        vec![Problem::HeaderMissing]
    );
}

#[test]
fn edited_content_line() {
    let (file, digest) = generated();
    let text = String::from_utf8(file).unwrap();
    let line = format!("// content-digest: {digest}");
    let rest = &digest[8..];
    let broken = text.replacen(&line, &format!("// content-digest: sha256:z{rest}"), 1);
    assert_eq!(
        found(broken.into_bytes(), &digest),
        vec![Problem::HeaderMissing]
    );
    let flip = if digest.as_bytes()[7] == b'0' {
        '1'
    } else {
        '0'
    };
    let swapped = text.replacen(&line, &format!("// content-digest: sha256:{flip}{rest}"), 1);
    assert_eq!(
        found(swapped.into_bytes(), &digest),
        vec![Problem::DigestDiffers]
    );
}

#[test]
fn empty_and_odd_files() {
    let (_, digest) = generated();
    assert_eq!(found(Vec::new(), &digest), vec![Problem::HeaderMissing]);
    assert_eq!(
        found(vec![0xff, 0xfe, 0x00], &digest),
        vec![Problem::HeaderMissing]
    );
    assert_eq!(
        found(b"\n\n\n".to_vec(), &digest),
        vec![Problem::HeaderMissing]
    );
}

#[test]
fn non_utf8_body_is_a_finding() {
    let (mut file, digest) = generated();
    file.push(0xff);
    assert_eq!(found(file, &digest), vec![Problem::HeaderMissing]);
}

#[test]
fn words_are_stable() {
    assert_eq!(Problem::HeaderMissing.word(), "header-missing");
    assert_eq!(Problem::DigestDiffers.word(), "digest-differs");
    assert_eq!(Problem::BodyEdited.word(), "body-edited");
}

#[test]
fn kit_rows() {
    let (file, digest) = generated();
    let input = CheckInput {
        file,
        expected_digest: digest,
        expected_body_digest: expected_body_digest(),
    };
    let operator = checker();
    assert_eq!(operator.name(), "check-test-file");
    assert_eq!(operator.version(), 1);
    row_pure(&operator, &input);
    row_names_itself(&operator, &input);
}

#[test]
fn an_edited_body_with_a_recomputed_digest_line_is_still_found() {
    let (file, digest) = generated();
    let text = String::from_utf8(file).unwrap();
    let (head, body) = text.split_at(text.match_indices('\n').nth(2).unwrap().0 + 1);
    let edited = body.replace("i:", "x:").replace("2_i64", "9_i64");
    assert_ne!(edited, body, "the body really changed");
    let lines: Vec<&str> = head.lines().collect();
    let line = format!("// body-digest: sha256:{}", sha_hex(edited.as_bytes()));
    let forged = format!("{}\n{}\n{line}\n{edited}", lines[0], lines[1]);
    assert_eq!(
        found(forged.into_bytes(), &digest),
        vec![Problem::BodyEdited]
    );
}

fn sha_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    use std::fmt::Write;
    let mut out = String::new();
    for byte in &Sha256::digest(bytes) {
        write!(out, "{byte:02x}").expect("a string takes text");
    }
    out
}
