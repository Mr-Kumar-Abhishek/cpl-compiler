# Developer Guide — CPL Compiler (`cpl-compiler` / `cplc`)

This guide explains the repository layout, compiler pipeline, CLI usage, and how to extend the **1963 Combined Programming Language (CPL)** compiler.

## 1. Prerequisites & Layout

- **Rust**: `rustc` / `cargo` (`edition = "2021"`, MSRV `1.70+`)
- **Path Dependency**: [`../mpc-rs`](../mpc-rs) (`micro-parser-combinators-rust`)
- **Optional C99 Compiler**: `cc` (`gcc` or `clang`) for compiling `--emit-c` output with `-std=c99`

```text
cpl-compiler/
├── Cargo.toml                  # Path dependency on ../mpc-rs (zero external crates)
├── docs/                       # SDLC, SRS (IEEE 830), SDD (IEEE 1016), TDD, Agile, Dev Guide
├── examples/                   # factorial.cpl, valof_where.cpl, fizzbuzz.cpl
├── src/
│   ├── error.rs                # Span (1-based line:col) & CplError
│   ├── lexer.rs                # mpc-rs combinator lexer (§, $(, {, ||, !, keywords, ops)
│   ├── ast.rs                  # Program, Decl, Stmt, Expr, UnOp, BinOp
│   ├── parser.rs               # Recursive-descent parser (valof, where, ->, test/or, for)
│   ├── sema.rs                 # Lexical scope, arity & valof/result-is depth checker
│   ├── bytecode.rs             # Stack bytecode compiler (Op IR & FunctionMeta)
│   ├── vm.rs                   # Deterministic stack VM with step guard
│   ├── c_backend.rs            # Standalone C99 transpiler (--emit-c)
│   ├── lib.rs                  # Public library API
│   └── main.rs                 # cplc CLI entrypoint
└── tests/cpl_compiler_tests.rs # Unit + end-to-end VM & C99 tests
```

## 2. CLI Reference (`cplc`)

```bash
cplc <file.cpl> [--tokens] [--ast] [--emit-bc] [--emit-c] [--run]
```

- `--tokens`: Print `mpc-rs` lexed tokens with `line:col` spans.
- `--ast`: Dump the parsed Rust AST (`Program`).
- `--emit-bc`: Disassemble compiled stack bytecode instructions (`Op`).
- `--emit-c`: Emit standalone C99 source code.
- `--run`: Execute on the deterministic stack VM (default if no flag is given).

### Compiling Emitted C99 Natively
```bash
cargo run --quiet -- examples/factorial.cpl --emit-c > /tmp/factorial.c
cc -std=c99 -O2 /tmp/factorial.c -o /tmp/factorial && /tmp/factorial
```

## 3. Adding a New CPL Construct (SDLC / TDD Workflow)
1. **Specify**: Add a functional requirement (`FR-*`) and EBNF rule in [`docs/SRS.md`](SRS.md) and update [`docs/AGILE-SPRINTS.md`](AGILE-SPRINTS.md).
2. **Test First (Red)**: Add a failing lexer/parser/sema/VM/C99 test in [`tests/cpl_compiler_tests.rs`](../tests/cpl_compiler_tests.rs).
3. **Implement (Green)**:
   - Token in `src/lexer.rs` (using `mpc-rs` combinators)
   - AST node in `src/ast.rs` & rule in `src/parser.rs`
   - Scope/semantic validation in `src/sema.rs`
   - Bytecode lowering in `src/bytecode.rs` + execution in `src/vm.rs`
   - C99 emission in `src/c_backend.rs`
4. **Verify**: Run `cargo test` and `cargo doc --no-deps`.

## 4. Man Page (`cplc.1`) & `mpc-rs` Integration Notes
- **Install Local Man Page**:
  ```bash
  cp docs/cplc.1 /usr/local/share/man/man1/cplc.1 && chmod 644 /usr/local/share/man/man1/cplc.1
  man cplc
  ```
- `src/lexer.rs` currently uses `mpc_parse` with `mpc_real`, `mpc_int`, `mpc_string_lit`, `mpc_ident`, `mpc_or`, `mpc_string`, and `mpc_oneof`. With `mpc-rs` enhancements `#1`–`#13` now implemented in `../mpc-rs`, future refactors can directly leverage `mpc_parse_prefix`, `mpc_parse_input`, `mpc_trivia`, `mpc_new`/`mpc_define`, `mpca_lang`, and `PrattParser<T>`.
