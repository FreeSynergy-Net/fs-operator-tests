//! The check: does a test file on disk still match what the generator wrote?
//!
//! Pattern: Check (an operator kind: bytes in, a list of findings out; a finding is data).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_operators::{Check, Operator, Outcome};

use crate::format::{parse_header, sha256_hex};

/// A generated file and the digest the generator reports for the current suite.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CheckInput {
    /// The bytes of the file on disk.
    pub file: Vec<u8>,
    /// The digest the generator gives now, `sha256:<hex>`.
    pub expected_digest: String,
}

/// What the check can find wrong with a file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Problem {
    /// The three header lines are missing or not in the exact format.
    HeaderMissing,
    /// The file was generated from a different suite than the current one.
    DigestDiffers,
    /// The body was changed after it was generated.
    BodyEdited,
}

impl Problem {
    /// A stable word for the problem.
    #[must_use]
    pub const fn word(&self) -> &'static str {
        match self {
            Self::HeaderMissing => "header-missing",
            Self::DigestDiffers => "digest-differs",
            Self::BodyEdited => "body-edited",
        }
    }
}

/// Checks a generated test file; the finding type is made from a [`Problem`].
pub struct CheckTestFile<F> {
    make: fn(Problem) -> F,
}

impl<F> CheckTestFile<F> {
    /// A check that turns every problem into a finding with `make`.
    #[must_use]
    pub const fn new(make: fn(Problem) -> F) -> Self {
        Self { make }
    }
}

impl<F> Operator for CheckTestFile<F> {
    type Input = CheckInput;
    type Yes = Vec<F>;

    fn name(&self) -> &'static str {
        "check-test-file"
    }

    fn version(&self) -> u32 {
        1
    }

    fn decide(&self, input: &CheckInput) -> Outcome<Vec<F>> {
        let Some(header) = std::str::from_utf8(&input.file).ok().and_then(parse_header) else {
            return Outcome::Yes(vec![(self.make)(Problem::HeaderMissing)]);
        };
        let mut found = Vec::new();
        if format!("sha256:{}", header.content) != input.expected_digest {
            found.push((self.make)(Problem::DigestDiffers));
        }
        if sha256_hex(header.body.as_bytes()) != header.body_digest {
            found.push((self.make)(Problem::BodyEdited));
        }
        Outcome::Yes(found)
    }
}

impl<F> Check<F> for CheckTestFile<F> {}
