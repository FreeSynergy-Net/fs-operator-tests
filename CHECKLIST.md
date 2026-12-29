# fs-operator-tests checklist

What is left to complete this repo (English; public, no internal notes).

1. The value syntax `s:`, `i:` and `b:` is a stand-in until value objects exist; then the typed literal writer reads the value object's type instead of a tag.
2. The function under test is `<crate>::<title as snake_case>` until the case sheet has a `function` field; then the field replaces the title.
3. The leaf kind name `text` version 1 follows the sheet's `basic` words; follow the sheet if they change.
4. The finding type is a generic parameter of `CheckTestFile` until the finding object kind is released.
5. The patch file `.fs/ci-patch.toml` goes with the releases of the neighbour crates; then the registry versions are used.
6. The generated file is written by the host; this crate writes no file.
7. A second consumer of the generator kind (a samples writer, a capnp writer) may share the header format.
