# Software Requirements Specification (IEEE 830) — CPL Compiler

## 1. Introduction
`cpl-compiler` (`cplc`) is a standalone compiler and virtual machine for the **Combined Programming Language (CPL, 1963)** designed by Christopher Strachey, David Barron, et al. It uses `micro-parser-combinators-rust` (`mpc-rs`) for lexical analysis and provides both a stack bytecode VM and a C99 code generator.

## 2. Functional Requirements

| ID | Requirement | Sprint |
|----|-------------|--------|
| **FR-01** | Lex CPL source via `mpc-rs` combinators into `Token { kind, span }` with 1-based line/column tracking. | Sprint 1 |
| **FR-02** | Support CPL comments (`\|\| ...` and `! ...`) and block delimiters (`§ ... §`, `$( ... $)`, `{ ... }`). | Sprint 1 |
| **FR-03** | Lex integer, real (`3.14`), string (`"..."`), boolean (`true`/`false`), identifier, and operator tokens (`:=`, `=`, `->`, `<=`, `>=`, `~=`, `<>`). | Sprint 1 |
| **FR-04** | Report precise lexical errors (`line:col: error: ...`) on invalid characters or unterminated strings. | Sprint 1 |
| **FR-05** | Parse top-level and local `let` bindings (`let x = e`, `let f(a, b) = e`, `let rec f(n) = e`). | Sprint 2 |
| **FR-06** | Parse routine definitions (`rt name(params) be cmd`). | Sprint 2 |
| **FR-07** | Parse `valof <block>` expressions and `result is <expr>` (and `resultis <expr>`) commands. | Sprint 2 |
| **FR-08** | Parse postfix `where` clauses on both expressions (`e where d`) and commands (`cmd where d`). | Sprint 2 |
| **FR-09** | Parse McCarthy conditional expressions (`cond -> then_expr, else_expr`). | Sprint 2 |
| **FR-10** | Parse control-flow commands: `test c then a or b`, `if c then a`, `unless c then a`, `while c do a`, `until c do a`, `for i = s step inc to e do a`. | Sprint 2 |
| **FR-11** | Parse assignments (`x := e`), compound blocks, and built-in I/O (`Write(e)`, `WriteS(e)`, `Newline`). | Sprint 2 |
| **FR-12** | Enforce operator precedence: unary (`not`, `-`) > `* / mod` > `+ -` > relational > `and` > `or` > `-> ,` > `where`. | Sprint 2 |
| **FR-13** | Perform semantic analysis: lexical scope resolution, undefined symbol detection, and function/routine arity checking. | Sprint 3 |
| **FR-14** | Reject `result is` statements that appear outside a `valof` block during semantic analysis. | Sprint 3 |
| **FR-15** | Compile validated AST to stack-based bytecode (`Op` IR) with lexical scope frames and call/return linkage. | Sprint 4 |
| **FR-16** | Execute bytecode in a deterministic stack VM capturing stdout lines for CLI and test assertions. | Sprint 4 |
| **FR-17** | Transpile validated AST to standalone C99 source (`--emit-c`) with runtime helpers. | Sprint 4 |
| **FR-18** | Provide CLI `cplc <file.cpl> [--tokens] [--ast] [--emit-bc] [--emit-c] [--run]`. | Sprint 4 |

## 3. Non-Functional Requirements

| ID | Requirement |
|----|-------------|
| **NFR-01** | Zero external crates beyond `micro-parser-combinators-rust` (`../mpc-rs`) and Rust `std`. |
| **NFR-02** | Deterministic execution with bounded call-stack / step guards against runaway recursion in tests. |
| **NFR-03** | Full UTF-8 source compatibility (including Unicode section sign `§` U+00A7). |
| **NFR-04** | Clean modular Rust separation (`lexer`, `ast`, `parser`, `sema`, `bytecode`, `vm`, `c_backend`). |
| **NFR-05** | 100% passing `cargo test` suite with unit and end-to-end integration tests. |
| **NFR-06** | Generated C99 compiles cleanly with `cc -std=c99` when a C compiler is available. |
| **NFR-07** | Human-readable diagnostics with line and column numbers. |
| **NFR-08** | Complete SDLC, SRS, SDD, TDD, and Agile Sprint traceability documentation. |

## 4. CPL Subset EBNF Grammar

```ebnf
program     ::= stmt* EOF
stmt        ::= decl | cmd
decl        ::= "let" ["rec"] ident ["(" params ")"] "=" expr
              | "rt" ident ["(" params ")"] "be" cmd
cmd         ::= block
              | "result" "is" expr
              | "resultis" expr
              | "test" expr "then" cmd "or" cmd
              | "if" expr "then" cmd
              | "unless" expr "then" cmd
              | "while" expr "do" cmd
              | "until" expr "do" cmd
              | "for" ident "=" expr ["step" expr] "to" expr "do" cmd
              | "Write" "(" expr ")"
              | "WriteS" "(" expr ")"
              | "Newline"
              | ident ":=" expr
              | ident "(" args ")"
              | cmd "where" decl_list
block       ::= ("§" | "$(" | "{") (stmt [";"])* ("§" | "$)" | "}")
expr        ::= cond_expr ["where" decl_list]
cond_expr   ::= or_expr ["->" expr "," cond_expr]
```

## 5. Requirements Traceability Matrix

| SRS ID | Module | Test Case(s) |
|--------|--------|--------------|
| FR-01..FR-04 | `src/lexer.rs` | `lexer_*` in `tests/cpl_compiler_tests.rs` |
| FR-05..FR-12 | `src/ast.rs`, `src/parser.rs` | `parser_*` in `tests/cpl_compiler_tests.rs` |
| FR-13..FR-14 | `src/sema.rs` | `sema_*` in `tests/cpl_compiler_tests.rs` |
| FR-15..FR-16 | `src/bytecode.rs`, `src/vm.rs` | `vm_*` in `tests/cpl_compiler_tests.rs` |
| FR-17..FR-18 | `src/c_backend.rs`, `src/main.rs` | `c_backend_*` in `tests/cpl_compiler_tests.rs` |
