//! The input of the generator: the generic slot rows of a suite and of its cases.
//!
//! Pattern: Value Object (the rows of a suite as the store hands them).
//!
//! Written with AI help (Claude Sonnet 5.5).

use fs_core_objects::SlotRow;

/// A suite as stored: its own slot rows and its cases in order.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SuiteInput {
    /// The crate under test, handed in by the host: every generating case must name this crate, a case that names another one is refused.
    pub crate_under_test: String,
    /// The slot rows of the suite object.
    pub suite: Vec<SlotRow>,
    /// The cases of the suite, in order.
    pub cases: Vec<CaseInput>,
}

/// A case as stored: its own slot rows and the slot rows of each row object it owns.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CaseInput {
    /// The slot rows of the case object.
    pub case: Vec<SlotRow>,
    /// The slot rows of every owned row object, in order.
    pub rows: Vec<Vec<SlotRow>>,
}
