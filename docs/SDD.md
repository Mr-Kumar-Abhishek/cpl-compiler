# Software Design Document (IEEE 1016) — CPL Compiler

## 1. System Architecture

```mermaid
flowchart LR
    SRC["CPL Source (.cpl)"] --> LEX["1. mpc-rs Lexer (src/lexer.rs)"]
    LEX --> PARSE["2. Recursive-Descent Parser (src/parser.rs)"]
    PARSE --> AST["Typed AST (src/ast.rs)"]
    AST --> SEMA["3. Semantic Analyzer (src/sema.rs)"]
    SEMA --> BC["4a. Bytecode Compiler (src/bytecode.rs)"]
    BC --> VM["Stack VM (src/vm.rs)"]
    SEMA --> C99["4b. C99 Backend (src/c_backend.rs)"]
```

## 2. `mpc-rs` Combinator Lexer (`src/lexer.rs`)
The lexer builds reusable `micro_parser_combinators_rust` (`mpc-rs`) parsers:
- `mpc_real()` and `mpc_int()` for numeric literals (`Value::Real`, `Value::Int`).
- `mpc_string_lit()` for double-quoted strings.
- `mpc_ident()` for identifiers and keywords (`let`, `where`, `rec`, `valof`, `result`, `is`, `resultis`, `test`, `then`, `or`, `if`, `unless`, `while`, `until`, `do`, `for`, `step`, `to`, `rt`, `be`, `and`, `not`, `mod`, `true`, `false`, `Write`, `WriteS`, `Newline`).
- `mpc_or(...)` + `mpc_string(...)` for multi-character operators (`:=`, `->`, `<=`, `>=`, `~=`, `<>`, `$(`, `$)`), and `mpc_oneof(...)` for single-character operators/delimiters.
- Unicode `§` (`U+00A7`), `$(` / `$)`, and `{` / `}` normalize to `TokenKind::LBlock` / `TokenKind::RBlock` (with parity tracking for `§` toggles).

## 3. AST & Precedence (`src/ast.rs`, `src/parser.rs`)
- `Program { stmts: Vec<Stmt> }`
- `Decl`: `Let { name, params, body, is_rec }`, `Routine { name, params, body }`
- `Stmt`: `Decl`, `Assign`, `Block`, `If`, `Unless`, `Test`, `While`, `Until`, `For`, `ResultIs`, `Call`, `Write`, `WriteS`, `Newline`, `Where { stmt, decls }`
- `Expr`: `Int`, `Real`, `Bool`, `Str`, `Ident`, `Unary`, `Binary`, `Cond` (`b -> e1, e2`), `Call`, `Valof(Vec<Stmt>)`, `Where { expr, decls }`

## 4. Semantic Analysis (`src/sema.rs`)
- Maintains a stack of lexical scopes (`Vec<HashMap<String, SymbolKind>>`) recording variables and callable arity.
- Tracks `valof_depth: usize`; any `result is` / `resultis` encountered at `valof_depth == 0` emits a `CplError::Semantic`.

## 5. Bytecode ISA & Stack VM (`src/bytecode.rs`, `src/vm.rs`)
- Instructions: `PushInt`, `PushReal`, `PushBool`, `PushStr`, `Load`, `Store`, `Define`, `EnterScope`, `ExitScope`, `Neg`, `Not`, `Add`, `Sub`, `Mul`, `Div`, `Mod`, `Eq`, `Ne`, `Lt`, `Le`, `Gt`, `Ge`, `Jump`, `JumpIfFalse`, `Call`, `Return`, `ValofEnter`, `ValofReturn`, `Write`, `WriteS`, `Newline`, `Halt`.
- Functions are compiled to indexed `Chunk`s (`FunctionInfo { name, arity, entry_ip }`) and invoked via call frames saving return IP and lexical scope depth.

## 6. C99 Transpiler (`src/c_backend.rs`)
- Emits portable C99 with a minimal `CplVal` tagged union (`CPL_INT`, `CPL_REAL`, `CPL_BOOL`, `CPL_STR`) and runtime helpers (`cpl_add`, `cpl_write`, `cpl_writes`, `cpl_newline`), hoisting `valof` blocks into static helper functions or C99 block scopes so generated code compiles under `cc -std=c99 -Wall`.
