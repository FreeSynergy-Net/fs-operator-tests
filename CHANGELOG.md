# Changelog

## Unreleased

- First head: the two operators of the tests module. `GenerateTestFile` turns a suite (`SuiteInput`: the slot rows of a suite, of its cases and of their rows) into a marked Rust test file with a content digest and a body digest; `CheckTestFile` finds a missing header, a differing digest or an edited body. Names pass a strict identifier filter and every value passes the typed literal writer (`s:`, `i:`, `b:`), so database text never reaches the generated code as raw Rust.
