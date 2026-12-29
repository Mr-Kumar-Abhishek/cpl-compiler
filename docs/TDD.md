# Test-Driven Development (TDD) Specification — CPL Compiler

## 1. Red-Green-Refactor Discipline
Every compiler stage is developed test-first:
1. **Red**: Write a failing test in `tests/cpl_compiler_tests.rs` for the target CPL construct or error case.
2. **Green**: Implement the minimal clean logic in `src/lexer.rs`, `src/parser.rs`, `src/sema.rs`, `src/bytecode.rs`, `src/vm.rs`, or `src/c_backend.rs`.
3. **Refactor**: Consolidate helpers and eliminate duplication while keeping `cargo test` green.

## 2. Test Matrix

| Category | Test Focus | Expected Outcome |
|----------|------------|------------------|
| **Lexer (`mpc-rs`)** | Comments (`\|\|`, `!`), `§` / `$(` / `{` blocks, reals, ints, strings, `:=`, `->`, `~=` | Exact `TokenKind` sequence + accurate 1-based line/col spans |
| **Lexer Errors** | Unterminated string, unrecognized `@` character | `Err(CplError::Lex)` with line/col |
| **Parser** | `valof`/`result is`, `let rec`, `where`, `b -> e1, e2`, `test`/`then`/`or`, `for`/`step`/`to` | Valid AST matching operator precedence |
| **Sema** | Undefined variable, wrong function arity, `result is` outside `valof` | `Err(CplError::Semantic)` |
| **VM Execution** | Recursive factorial, Fibonacci, `valof` + `where`, `while`/`until`/`for` FizzBuzz, `Write`/`WriteS`/`Newline` | Exact stdout vector match |
| **C99 Backend** | Transpile `factorial.cpl` & `valof_where.cpl` | Valid C99 output; compiles & matches VM stdout when `cc` is present |

## 3. Running Tests
```bash
cargo test
cargo run -- examples/factorial.cpl --run
cargo run -- examples/valof_where.cpl --run
cargo run -- examples/fizzbuzz.cpl --run
```
