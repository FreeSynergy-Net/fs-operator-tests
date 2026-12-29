# fs-operator-tests

Operators of the tests module: a generator that writes a marked Rust test file from a suite of cases and rows, and a check that finds a file that differs from the suite or was edited by hand. Text from the database reaches the generated code only through a strict identifier filter and a typed literal writer. Both operators are pure; the host writes the file.

Parts of this project are written with the help of an AI (Claude); see the FreeSynergy organization for the rules.
