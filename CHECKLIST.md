# fs-operator-tests checklist

What is left to complete this repo (English; public, no internal notes).

1. The value syntax `s:`, `i:` and `b:` is a stand-in until value objects exist; then the typed literal writer reads the value object's type instead of a tag.
2. The function under test is `<crate>::<title as snake_case>` until the case sheet has a `function` field; then the field replaces the title.
3. The leaf kind name `text` version 1 follows the sheet's `basic` words; follow the sheet if they change.
4. The finding type is a generic parameter of `CheckTestFile` until the finding object kind is released.
5. The patch file `.fs/ci-patch.toml` goes with the releases of the neighbour crates; then the registry versions are used.
6. The generated file is written by the host; this crate writes no file.
7. A second consumer of the generator kind (a samples writer, a capnp writer) may share the header format.
8. `testKind` of a case is read and checked as text but decides nothing in the generator yet (a registry of test kinds is not built): when it does, the generator refuses a kind it has no shape for.
9. Before a land: no `.fs/ci-patch.toml` (the operators head with the Generate kind needs its rows and a release first; the objects crate is named by the slug `fs-core-objects` meanwhile).
10. The slot `subject` of a case (method rows) must be added to the case kind of fs-module-tests (commands.toml) before a host stores such a case; a value check of a returned value (`Type::method(..).unwrap().field == literal`) and methods on a value (`value.method()`) are the next row forms.
