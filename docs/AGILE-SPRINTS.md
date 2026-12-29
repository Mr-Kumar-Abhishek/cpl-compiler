# Agile Sprint Plan & Product Backlog — CPL Compiler

## 1. Product Backlog

| Epic | Story ID | User Story | Points | Sprint |
|------|----------|------------|--------|--------|
| Lexing | **US-01** | As a compiler, I tokenize CPL source with `mpc-rs` combinators and track line/col spans. | 5 | Sprint 1 |
| Lexing | **US-02** | As a developer, I can use `§`, `$(`, or `{` blocks and `\|\|` / `!` comments interchangeably. | 3 | Sprint 1 |
| Parsing | **US-03** | As a developer, I can write `let`, `let rec`, `where`, and `rt ... be` definitions. | 5 | Sprint 2 |
| Parsing | **US-04** | As a developer, I can use `valof`/`result is`, `b -> e1, e2`, `test`/`then`/`or`, and `for`/`while`/`until`. | 8 | Sprint 2 |
| Sema | **US-05** | As a developer, I get clear semantic errors for undefined symbols, arity mismatches, and stray `result is`. | 5 | Sprint 3 |
| Backend | **US-06** | As a user, I can execute CPL programs on a deterministic stack bytecode VM (`--run`). | 8 | Sprint 4 |
| Backend | **US-07** | As a user, I can transpile CPL programs to standalone C99 (`--emit-c`) via `cplc`. | 5 | Sprint 4 |

## 2. Sprint Roadmap

- **Sprint 1 — `mpc-rs` Lexer & Token Diagnostics (8 pts)**
  - Integrate `micro-parser-combinators-rust` path dependency.
  - Implement `src/lexer.rs` + unit tests.
- **Sprint 2 — CPL AST & Recursive-Descent Parser (13 pts)**
  - Implement `src/ast.rs` and `src/parser.rs` with full precedence and `where`/`valof` grammar.
- **Sprint 3 — Semantic & Scope Analyzer (5 pts)**
  - Implement `src/sema.rs` scope/arity/`valof` validation.
- **Sprint 4 — Bytecode VM, C99 Backend, CLI & Examples (13 pts)**
  - Implement `src/bytecode.rs`, `src/vm.rs`, `src/c_backend.rs`, `src/main.rs`, and `examples/*.cpl`.

## 3. Definition of Done (DoD)
- Code compiles with zero warnings under `cargo build` and `cargo test`.
- All SRS requirements (`FR-01`–`FR-18`) traced to passing tests in `tests/cpl_compiler_tests.rs`.
- CLI flags (`--tokens`, `--ast`, `--emit-bc`, `--emit-c`, `--run`) verified on all example `.cpl` programs.
