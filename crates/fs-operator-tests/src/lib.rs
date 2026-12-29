//! Operators of the tests module: the generator of a marked test file from a suite, and the check that finds a differing or hand-edited file.
//!
//! The generator reads a suite (a title and its cases, each with owned rows) from generic slot rows through its own typed reader. Text
//! from the database never reaches the generated Rust code as raw text: names pass a strict identifier filter and values pass the typed
//! literal writer, which writes only printable ASCII. Both operators are pure; the host writes the file.
//!
//! Written with AI help (Claude Sonnet 5.5).

mod check_file;
mod format;
mod generate_file;
mod ident;
mod input;
mod literal;
mod reader;

pub use check_file::{CheckInput, CheckTestFile, Problem};
pub use generate_file::GenerateTestFile;
pub use input::{CaseInput, SuiteInput};
