//! Injection rows: no database text may become code. Every field that reaches the file is attacked.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod common;

use common::{case, generate, one_row_suite, refusal_of, row, suite, text_of};
use fs_core_operators::Outcome;
use fs_operator_tests::SuiteInput;

const ATTACKS: [&str; 10] = [
    "x\"); evil(); (\"",
    "a\nfn evil() {}",
    "}\n#[test] fn evil() {",
    "println!(\"x\")",
    "x(); //",
    "*/ evil(); /*",
    "\\u{22}",
    "a\0b",
    "\u{202E}abc",
    "a\r\nb",
];

fn known_shape(line: &str) -> bool {
    line.is_empty()
        || ["//", "#[test]", "fn ", "    assert_eq!(", "}"]
            .iter()
            .any(|start| line.starts_with(start))
}

fn assert_only_known_shapes(text: &str, rows: usize) {
    assert!(text.is_ascii(), "the file must be printable ASCII");
    assert!(
        text.chars().all(|c| c == '\n' || !c.is_control()),
        "no control character besides the line end"
    );
    for line in text.lines() {
        assert!(known_shape(line), "unknown line shape: {line:?}");
    }
    assert_eq!(
        text.lines().filter(|line| line.starts_with("fn ")).count(),
        rows
    );
    assert_eq!(
        text.lines()
            .filter(|line| line.starts_with("#[test]"))
            .count(),
        rows
    );
    assert_eq!(
        text.lines()
            .filter(|line| line.starts_with("    assert_eq!("))
            .count(),
        rows
    );
}

#[test]
fn case_title_is_refused() {
    for attack in ATTACKS {
        let input = one_row_suite(attack, "c", "r", &[], "b:true");
        assert!(matches!(generate(&input), Outcome::No(_)), "{attack:?}");
        assert!(refusal_of(&input).starts_with("ident."));
    }
}

#[test]
fn crate_name_is_refused() {
    for attack in ATTACKS {
        let input = one_row_suite("f", attack, "r", &[], "b:true");
        assert!(refusal_of(&input).starts_with("ident."), "{attack:?}");
    }
}

#[test]
fn row_name_is_refused() {
    for attack in ATTACKS {
        let input = one_row_suite("f", "c", attack, &[], "b:true");
        assert!(refusal_of(&input).starts_with("ident."), "{attack:?}");
    }
}

#[test]
fn input_values_are_escaped_or_refused() {
    for attack in ATTACKS {
        let tagged = format!("s:{attack}");
        let input = one_row_suite("f", "c", "r", &[&tagged], "b:true");
        assert_only_known_shapes(&text_of(&input), 1);
        for tag in ["i:", "b:", ""] {
            let bad = format!("{tag}{attack}");
            let input = one_row_suite("f", "c", "r", &[&bad], "b:true");
            assert!(refusal_of(&input).starts_with("literal."), "{bad:?}");
        }
    }
}

#[test]
fn expected_value_is_escaped_or_refused() {
    for attack in ATTACKS {
        let tagged = format!("s:{attack}");
        let input = one_row_suite("f", "c", "r", &["b:true"], &tagged);
        assert_only_known_shapes(&text_of(&input), 1);
        let untagged = one_row_suite("f", "c", "r", &["b:true"], attack);
        assert!(refusal_of(&untagged).starts_with("literal."), "{attack:?}");
    }
}

#[test]
fn escaped_forms_appear_exactly() {
    let quote = one_row_suite("f", "c", "r", &["s:x\"); evil(); (\""], "b:true");
    assert!(text_of(&quote).contains(r#"c::f("x\"); evil(); (\"")"#));
    let newline = one_row_suite("f", "c", "r", &["s:a\nfn evil() {}"], "b:true");
    assert!(text_of(&newline).contains(r#"c::f("a\nfn evil() {}")"#));
    let unicode_text = one_row_suite("f", "c", "r", &["s:\\u{22}"], "b:true");
    assert!(text_of(&unicode_text).contains(r#"c::f("\\u{22}")"#));
    let nul = one_row_suite("f", "c", "r", &["s:a\0b"], "b:true");
    assert!(text_of(&nul).contains(r#"c::f("a\0b")"#));
    let override_mark = one_row_suite("f", "c", "r", &["s:\u{202E}abc"], "b:true");
    assert!(text_of(&override_mark).contains(r#"c::f("\u{202E}abc")"#));
}

#[test]
fn very_long_value_is_refused() {
    let long = format!("s:{}", "a".repeat(100_000));
    let input = one_row_suite("f", "c", "r", &[&long], "b:true");
    assert_eq!(refusal_of(&input), "literal.too-long");
    let expected = one_row_suite("f", "c", "r", &[], &long);
    assert_eq!(refusal_of(&expected), "literal.too-long");
}

#[test]
fn many_rows_keep_the_shapes() {
    let rows: Vec<_> = ["one", "two", "three"]
        .iter()
        .map(|name| row(name, &["s:a\"b", "i:1"], "s:\n"))
        .collect();
    let input: SuiteInput = suite(vec![case("check it", "my-crate", rows)]);
    assert_only_known_shapes(&text_of(&input), 3);
}

#[test]
fn non_ascii_names_are_refused() {
    for name in ["größe", "名前", "a\u{200b}b"] {
        let input = one_row_suite(name, "c", "r", &[], "b:true");
        assert_eq!(refusal_of(&input), "ident.char");
    }
}

#[test]
fn a_case_that_names_another_crate_than_the_one_under_test_is_refused() {
    for foreign in ["std", "core", "other-crate", "my_crate2"] {
        let input = common::suite_for(
            "my-crate",
            vec![common::case(
                "add",
                foreign,
                vec![common::row("one", &["i:1"], "i:2")],
            )],
        );
        match common::generate(&input) {
            fs_core_operators::Outcome::No(refusal) => {
                assert_eq!(refusal.code, "case.crate-foreign", "crate {foreign}");
            }
            other => panic!("a foreign crate {foreign} must be refused, got {other:?}"),
        }
    }
}

#[test]
fn a_row_with_too_many_inputs_or_a_long_name_is_refused() {
    let many: Vec<&str> = vec!["i:1"; 65];
    let input = common::one_row_suite("add", "my-crate", "one", &many, "i:2");
    assert!(matches!(
        common::generate(&input),
        fs_core_operators::Outcome::No(_)
    ));
    let long = "a".repeat(129);
    let input = common::one_row_suite("add", "my-crate", &long, &["i:1"], "i:2");
    assert!(matches!(
        common::generate(&input),
        fs_core_operators::Outcome::No(_)
    ));
}

#[test]
fn a_body_over_the_total_ceiling_is_refused() {
    let long = format!("s:{}", "a".repeat(4000));
    let inputs: Vec<&str> = vec![long.as_str(); 64];
    let rows: Vec<_> = (0..20)
        .map(|n| common::row(&format!("row {n}"), &inputs, "i:1"))
        .collect();
    let input = common::suite(vec![common::case("add", "my-crate", rows)]);
    match common::generate(&input) {
        fs_core_operators::Outcome::No(refusal) => assert_eq!(refusal.code, "generate.too-big"),
        other => panic!("a huge body must be refused, got {other:?}"),
    }
}
