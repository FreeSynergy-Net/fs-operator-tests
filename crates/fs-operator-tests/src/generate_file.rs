//! The generator: a suite in, the text of a marked test file out.
//!
//! The function under test is the path `<crate>::<title as snake_case>`. Every name passes the identifier filter and every value the typed
//! literal writer, so the file is made of a fixed set of line shapes.
//!
//! Pattern: Builder (a suite in, the text of a marked file out, from fixed line shapes).
//!
//! Written with AI help (Claude Sonnet 5.5).

use std::collections::HashSet;
use std::fmt::Write;

use fs_core_objects::{SlotRow, SlotValue};
use fs_core_operators::{Generate, Generated, Operator, Outcome};

use crate::format::{BODY_PREFIX, CONTENT_PREFIX, FIRST_LINE, sha256_hex};
use crate::ident::{crate_ident, snake_ident};
use crate::input::SuiteInput;
use crate::literal::write_literal;
use crate::reader::{Suite, read_suite};

/// The most bytes of the generated body: the ceilings of the single fields still allow a huge file together.
const MAX_BODY: usize = 4 * 1024 * 1024;

/// The name the operator gives itself in a refusal.
const NAME: &str = "generate-test-file";

/// Generates the marked test file of a suite.
#[derive(Clone, Copy, Debug, Default)]
pub struct GenerateTestFile;

impl GenerateTestFile {
    /// A generator.
    #[must_use]
    pub const fn new() -> Self {
        Self
    }
}

fn push_rows(out: &mut Vec<u8>, rows: &[SlotRow]) -> Result<(), &'static str> {
    out.extend_from_slice(&u32::try_from(rows.len()).unwrap_or(u32::MAX).to_be_bytes());
    for row in rows {
        for part in [row.slot.as_str(), row.kind.as_str()] {
            push_bytes(out, part.as_bytes());
        }
        out.extend_from_slice(&row.kind_version.to_be_bytes());
        match &row.value {
            SlotValue::Text(text) => {
                out.push(0);
                push_bytes(out, text.as_bytes());
            }
            _ => return Err("row.value-not-text"),
        }
    }
    Ok(())
}

fn push_bytes(out: &mut Vec<u8>, bytes: &[u8]) {
    out.extend_from_slice(&u32::try_from(bytes.len()).unwrap_or(u32::MAX).to_be_bytes());
    out.extend_from_slice(bytes);
}

/// The canonical bytes of the whole input; a marker byte starts every group.
fn canonical(input: &SuiteInput) -> Result<Vec<u8>, &'static str> {
    let mut out = vec![b'S'];
    push_bytes(&mut out, input.crate_under_test.as_bytes());
    push_rows(&mut out, &input.suite)?;
    for case in &input.cases {
        out.push(b'C');
        push_rows(&mut out, &case.case)?;
        for row in &case.rows {
            out.push(b'R');
            push_rows(&mut out, row)?;
        }
    }
    Ok(out)
}

fn body_of(suite: &Suite, crate_under_test: &str) -> Result<String, &'static str> {
    let under_test = crate_ident(crate_under_test)?;
    let mut body = String::new();
    let mut seen: HashSet<String> = HashSet::new();
    for case in suite.cases.iter().filter(|case| !case.is_reference()) {
        let case_snake = snake_ident(&case.title)?;
        let crate_name = crate_ident(&case.crate_name)?;
        if crate_name != under_test {
            return Err("case.crate-foreign");
        }
        for row in &case.rows {
            let row_snake = snake_ident(&row.name)?;
            let function = format!("{case_snake}_{row_snake}");
            if !seen.insert(function.clone()) {
                return Err("ident.collision");
            }
            let mut arguments = Vec::with_capacity(row.inputs.len());
            for value in &row.inputs {
                arguments.push(write_literal(value)?);
            }
            let expected = write_literal(row.expected.as_deref().unwrap_or_default())?;
            if body.len() > MAX_BODY {
                return Err("generate.too-big");
            }
            let _ = write!(
                body,
                "#[test]\nfn {function}() {{\n    assert_eq!({crate_name}::{case_snake}({}), {expected});\n}}\n\n",
                arguments.join(", ")
            );
        }
    }
    Ok(body)
}

impl Operator for GenerateTestFile {
    type Input = SuiteInput;
    type Yes = Generated;

    fn name(&self) -> &str {
        NAME
    }

    fn version(&self) -> u32 {
        1
    }

    fn decide(&self, input: &SuiteInput) -> Outcome<Generated> {
        let suite = match read_suite(input) {
            Ok(suite) => suite,
            Err(code) => return Outcome::no(NAME, code),
        };
        let body = match body_of(&suite, &input.crate_under_test) {
            Ok(body) => body,
            Err(code) => return Outcome::no(NAME, code),
        };
        if body.is_empty() {
            return Outcome::Nothing;
        }
        let canonical = match canonical(input) {
            Ok(bytes) => bytes,
            Err(code) => return Outcome::no(NAME, code),
        };
        let content = format!("sha256:{}", sha256_hex(&canonical));
        let text = format!(
            "{FIRST_LINE}\n{CONTENT_PREFIX}{}\n{BODY_PREFIX}{}\n{body}",
            &content["sha256:".len()..],
            sha256_hex(body.as_bytes())
        );
        Outcome::Yes(Generated::new(text.into_bytes(), content, "text/x-rust"))
    }
}

impl Generate for GenerateTestFile {}
