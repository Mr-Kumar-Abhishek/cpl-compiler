//! Pure-Rust Compiler & VM for the 1963 Combined Programming Language (CPL),
//! powered by `micro-parser-combinators-rust` (`mpc-rs`).

pub mod ast;
pub mod bytecode;
pub mod c_backend;
pub mod error;
pub mod lexer;
pub mod parser;
pub mod sema;
pub mod vm;

use ast::Program;
use bytecode::BytecodeModule;
use error::CplError;
use lexer::Token;

/// Lex CPL source into tokens via `mpc-rs`.
pub fn lex(source: &str) -> Result<Vec<Token>, CplError> {
    lexer::lex(source)
}

/// Lex and parse CPL source into an AST.
pub fn parse(source: &str) -> Result<Program, CplError> {
    let tokens = lexer::lex(source)?;
    parser::parse(tokens)
}

/// Lex, parse, and semantically validate CPL source.
pub fn analyze(source: &str) -> Result<Program, CplError> {
    let program = parse(source)?;
    sema::analyze(&program)?;
    Ok(program)
}

/// Compile validated CPL source to stack-VM bytecode.
pub fn compile_to_bytecode(source: &str) -> Result<BytecodeModule, CplError> {
    let program = analyze(source)?;
    bytecode::compile(&program)
}

/// Compile and execute CPL source on the stack VM, returning captured stdout.
pub fn compile_and_run(source: &str) -> Result<String, CplError> {
    let module = compile_to_bytecode(source)?;
    vm::execute(&module)
}

/// Compile validated CPL source to standalone C99 source.
pub fn compile_to_c(source: &str) -> Result<String, CplError> {
    let program = analyze(source)?;
    Ok(c_backend::emit_c(&program))
}
