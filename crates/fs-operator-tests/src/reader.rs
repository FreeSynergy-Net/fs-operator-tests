//! The operator's own typed reader: generic slot rows in, checked private structs or a refusal code out.
//!
//! Pattern: Parser (the typed reader of the generic slot rows: the expected kind, version and slots, or a refusal).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_objects::{SlotRow, SlotValue};

use crate::input::{CaseInput, SuiteInput};

/// A read suite.
pub(crate) struct Suite {
    /// The suite title.
    #[allow(dead_code, reason = "read and checked, not written into the file")]
    pub(crate) title: String,
    /// The cases in order.
    pub(crate) cases: Vec<Case>,
}

/// A read case.
#[allow(
    dead_code,
    reason = "read and checked, not all fields are written into the file"
)]
pub(crate) struct Case {
    /// The case title; the function under test is its snake form.
    pub(crate) title: String,
    /// The crate holding the function.
    pub(crate) crate_name: String,
    /// The kind of test.
    pub(crate) test_kind: String,
    /// The program the case belongs to.
    pub(crate) program: Option<String>,
    /// The file the case describes.
    pub(crate) file: Option<String>,
    /// The path `Type::method` inside the crate, when the case tests a method or a constructor and not a free function.
    pub(crate) subject: Option<String>,
    /// A hand-written reference file; present and non-empty means nothing is generated.
    pub(crate) reference: Option<String>,
    /// The file the generated text is written to.
    pub(crate) generated_file: Option<String>,
    /// The rows in order.
    pub(crate) rows: Vec<Row>,
}

impl Case {
    /// Whether the case is a hand-written reference that generates nothing.
    pub(crate) fn is_reference(&self) -> bool {
        self.reference
            .as_deref()
            .is_some_and(|name| !name.is_empty())
    }
}

/// A read row.
pub(crate) struct Row {
    /// The row name.
    pub(crate) name: String,
    /// The input values in order.
    pub(crate) inputs: Vec<String>,
    /// The expected value.
    pub(crate) expected: Option<String>,
}

/// The most cases of a suite.
const MAX_CASES: usize = 1000;
/// The most rows of a case.
const MAX_ROWS: usize = 1000;
/// The most input values of a row.
const MAX_INPUTS: usize = 64;
/// The longest title or row name, in bytes.
const MAX_NAME: usize = 128;

/// The slot and text pairs of some rows, every row checked to be a text leaf of version 1 with an allowed slot.
fn pairs<'a>(
    rows: &'a [SlotRow],
    allowed: &[&str],
    extra: &'static str,
) -> Result<Vec<(&'a str, &'a str)>, &'static str> {
    let mut out = Vec::with_capacity(rows.len());
    for row in rows {
        if row.kind != "text" || row.kind_version != 1 {
            return Err("row.kind-unexpected");
        }
        let SlotValue::Text(text) = &row.value else {
            return Err("row.value-not-text");
        };
        if !allowed.contains(&row.slot.as_str()) {
            return Err(extra);
        }
        out.push((row.slot.as_str(), text.as_str()));
    }
    Ok(out)
}

fn values<'a>(found: &[(&str, &'a str)], slot: &str) -> Vec<&'a str> {
    found
        .iter()
        .filter(|(name, _)| *name == slot)
        .map(|(_, text)| *text)
        .collect()
}

fn one(found: &[(&str, &str)], slot: &str, prefix: &str) -> Result<String, &'static str> {
    match values(found, slot).as_slice() {
        [single] => Ok((*single).to_owned()),
        [] => Err(code(prefix, "slot-missing")),
        _ => Err(code(prefix, "slot-duplicate")),
    }
}

fn at_most_one(
    found: &[(&str, &str)],
    slot: &str,
    prefix: &str,
) -> Result<Option<String>, &'static str> {
    match values(found, slot).as_slice() {
        [single] => Ok(Some((*single).to_owned())),
        [] => Ok(None),
        _ => Err(code(prefix, "slot-duplicate")),
    }
}

/// The stable code for a prefix and a kind of fault.
fn code(prefix: &str, fault: &str) -> &'static str {
    match (prefix, fault) {
        ("suite", "slot-missing") => "suite.slot-missing",
        ("suite", "slot-duplicate") => "suite.slot-duplicate",
        ("case", "slot-missing") => "case.slot-missing",
        ("case", "slot-duplicate") => "case.slot-duplicate",
        ("row", "slot-missing") => "row.slot-missing",
        _ => "row.slot-duplicate",
    }
}

fn read_row(rows: &[SlotRow], generates: bool) -> Result<Row, &'static str> {
    let found = pairs(rows, &["name", "inputs", "expected"], "row.slot-extra")?;
    let expected = if generates {
        Some(one(&found, "expected", "row")?)
    } else {
        at_most_one(&found, "expected", "row")?
    };
    let name = one(&found, "name", "row")?;
    let inputs: Vec<String> = values(&found, "inputs")
        .into_iter()
        .map(str::to_owned)
        .collect();
    if name.len() > MAX_NAME || inputs.len() > MAX_INPUTS {
        return Err("row.too-big");
    }
    Ok(Row {
        name,
        inputs,
        expected,
    })
}

fn read_case(input: &CaseInput) -> Result<Case, &'static str> {
    let found = pairs(
        &input.case,
        &[
            "title",
            "crate",
            "testKind",
            "program",
            "file",
            "subject",
            "referenceFile",
            "generatedFile",
        ],
        "case.slot-extra",
    )?;
    let mut case = Case {
        title: one(&found, "title", "case")?,
        crate_name: one(&found, "crate", "case")?,
        test_kind: one(&found, "testKind", "case")?,
        program: at_most_one(&found, "program", "case")?,
        file: at_most_one(&found, "file", "case")?,
        subject: at_most_one(&found, "subject", "case")?,
        reference: at_most_one(&found, "referenceFile", "case")?,
        generated_file: at_most_one(&found, "generatedFile", "case")?,
        rows: Vec::new(),
    };
    if case.title.len() > MAX_NAME || input.rows.len() > MAX_ROWS {
        return Err("case.too-big");
    }
    let generates = !case.is_reference();
    for row in &input.rows {
        case.rows.push(read_row(row, generates)?);
    }
    Ok(case)
}

/// Reads a whole suite, or names what is wrong.
pub(crate) fn read_suite(input: &SuiteInput) -> Result<Suite, &'static str> {
    let found = pairs(&input.suite, &["title"], "suite.slot-extra")?;
    let title = one(&found, "title", "suite")?;
    if input.cases.len() > MAX_CASES {
        return Err("suite.too-big");
    }
    let mut cases = Vec::with_capacity(input.cases.len());
    for stored in &input.cases {
        cases.push(read_case(stored)?);
    }
    Ok(Suite { title, cases })
}
