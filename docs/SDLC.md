# Software Development Life Cycle (SDLC) — CPL Compiler (`cpl-compiler`)

## 1. Purpose
This document defines the 6-phase Software Development Life Cycle (SDLC) governing the design, implementation, verification, and release of `cpl-compiler` (`cplc`), a compiler for the **1963 Combined Programming Language (CPL)** built in Rust on top of `micro-parser-combinators-rust` (`mpc-rs`).

## 2. SDLC Phases

### Phase 1: Requirements & Domain Analysis
- **Artifacts**: [`SRS.md`](SRS.md), [`AGILE-SPRINTS.md`](AGILE-SPRINTS.md)
- Establish the 1963 Cambridge/London CPL language subset: expression-oriented `valof`/`result is` blocks, `let`/`rec`/`where` local bindings, McCarthy conditionals (`b -> e1, e2`), `test ... then ... or`, `if`/`unless`, `while`/`until`/`for ... step ... to ... do`, routines (`rt ... be ...`), and `Write`/`WriteS`/`Newline` I/O.
- Define functional requirements (`FR-01`–`FR-18`) and non-functional requirements (`NFR-01`–`NFR-08`).

### Phase 2: System & Software Design
- **Artifacts**: [`SDD.md`](SDD.md)
- Architect the 5-stage compiler pipeline:
  1. `mpc-rs` Combinator Lexer (`src/lexer.rs`)
  2. Recursive-Descent Parser & AST (`src/ast.rs`, `src/parser.rs`)
  3. Semantic & Scope Analyzer (`src/sema.rs`)
  4. Stack Bytecode Compiler & Deterministic VM (`src/bytecode.rs`, `src/vm.rs`)
  5. Standalone C99 Transpiler Backend (`src/c_backend.rs`)

### Phase 3: Iterative Agile Implementation (Sprints 1–4)
- **Artifacts**: [`AGILE-SPRINTS.md`](AGILE-SPRINTS.md)
- Execute 4 time-boxed sprints with TDD Red-Green-Refactor cycles:
  - Sprint 1: `mpc-rs` Lexer & Token Span Diagnostics
  - Sprint 2: CPL AST & Recursive-Descent Parser
  - Sprint 3: Semantic & Scope Analyzer
  - Sprint 4: Bytecode VM, C99 Backend, CLI (`cplc`) & Examples

### Phase 4: Testing & Quality Assurance (TDD)
- **Artifacts**: [`TDD.md`](TDD.md), `tests/cpl_compiler_tests.rs`
- All features are verified with unit and integration tests covering happy paths, operator precedence, recursion, `valof`/`where` scoping, semantic error rejection, VM execution, and C99 compilation equivalence.

### Phase 5: Release & Packaging
- Verify `cargo test` passes 100% in both `../mpc-rs` and `cpl-compiler`.
- Validate CLI execution on `examples/factorial.cpl`, `examples/valof_where.cpl`, and `examples/fizzbuzz.cpl`.

### Phase 6: Maintenance & Evolution
- Track defects and future CPL extensions (arrays, pattern matching, native AArch64 ELF emission) against the SRS traceability matrix.
