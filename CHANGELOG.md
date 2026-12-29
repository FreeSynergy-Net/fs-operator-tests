# Changelog

## 0.1.0

Working version, only lightly tested, may change.

- First head: the two operators of the tests module. `GenerateTestFile` turns a suite (`SuiteInput`: the slot rows of a suite, of its cases and of their rows) into a marked Rust test file with a content digest and a body digest; `CheckTestFile` finds a missing header, a differing digest or an edited body. Names pass a strict identifier filter and every value passes the typed literal writer (`s:`, `i:`, `b:`), so database text never reaches the generated code as raw Rust.

- Fix head: a ceiling of 4 MiB on the generated body (`generate.too-big`); the check compares the body with the body digest the generator gives NOW (`CheckInput::expected_body_digest`, `CheckInput::from_generated`), not with the line of the same file; the host passes the crate under test in `SuiteInput::crate_under_test` and a case naming another crate is refused (`case.crate-foreign`); ceilings on cases (1000), rows (1000), inputs (64) and name length (128); a non-text value in the digest input is refused; `.fs/release.toml` names the required workflow.
