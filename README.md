# CPL Compiler (`cplc`)

A pure-Rust compiler and deterministic stack VM for the **1963 Combined Programming Language (CPL)** (Christopher Strachey, David Barron, et al.), powered by [`micro-parser-combinators-rust`](../mpc-rs) (`mpc-rs`) with zero external third-party crates.

## Features
- **`mpc-rs` Combinator Lexer**: Tokenizes CPL using `mpc_real`, `mpc_int`, `mpc_string_lit`, `mpc_ident`, `mpc_or`, `mpc_string`, and `mpc_oneof`.
- **Classic 1963 CPL Syntax**:
  - `valof § ... result is e §` (also supports `$( ... $)` and `{ ... }`, plus `resultis`)
  - `let`, `let rec`, `rt ... be`, and postfix `where` clauses
  - McCarthy conditional expressions `cond -> e1, e2`
  - `test ... then ... or`, `if ... then`, `unless ... then`, `while ... do`, `until ... do`, `for i = s step inc to e do`
  - `||` and `!` line comments, `Write`, `WriteS`, `Newline`
- **Dual Backends**:
  - Deterministic stack bytecode compiler & VM (`--emit-bc`, `--run`)
  - Standalone C99 transpiler (`--emit-c`)

## Build, Test & Run

```bash
cargo test
cargo run -- examples/factorial.cpl --run
cargo run -- examples/valof_where.cpl --run
cargo run -- examples/fizzbuzz.cpl --run
cargo run -- examples/factorial.cpl --emit-c
```

## Engineering Documentation
- [Developer Guide](docs/DEVELOPER-GUIDE.md) · [Man Page (`cplc.1`)](docs/cplc.1)
- [Software Development Life Cycle (SDLC)](docs/SDLC.md)
- [Software Requirements Specification (IEEE 830 SRS)](docs/SRS.md)
- [Software Design Document (IEEE 1016 SDD)](docs/SDD.md)
- [Test-Driven Development Guide (TDD)](docs/TDD.md)
- [Agile Sprint Plan & Backlog](docs/AGILE-SPRINTS.md)
