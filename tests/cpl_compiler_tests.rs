use cpl_compiler::ast::{Expr, Stmt};
use cpl_compiler::error::CplError;
use cpl_compiler::lexer::TokenKind;
use cpl_compiler::{analyze, compile_and_run, compile_to_bytecode, compile_to_c, lex, parse};
use std::process::Command;

#[test]
fn lexer_handles_comments_section_blocks_and_operators() {
    let src = r#"
! Strachey CPL comment
|| Another comment
let y = valof §
    let x := 10
    result is (x <= 10) -> 3.5, 0
§
"#;
    let toks = lex(src).expect("lex should succeed");
    assert!(toks.iter().any(|t| t.kind == TokenKind::Valof));
    assert!(toks.iter().any(|t| t.kind == TokenKind::LBlock));
    assert!(toks.iter().any(|t| t.kind == TokenKind::RBlock));
    assert!(toks.iter().any(|t| t.kind == TokenKind::Assign));
    assert!(toks.iter().any(|t| t.kind == TokenKind::Arrow));
    assert!(toks.iter().any(|t| t.kind == TokenKind::Real(3.5)));
}

#[test]
fn lexer_reports_invalid_char_and_unterminated_string() {
    let err1 = lex("let x = @").unwrap_err();
    assert!(matches!(err1, CplError::Lex { .. }));

    let err2 = lex("WriteS(\"unterminated)").unwrap_err();
    assert!(matches!(err2, CplError::Lex { .. }));
}

#[test]
fn parser_builds_valof_where_and_mccarthy_cond() {
    let src = "let y = valof $( let t = x * 2; result is t + 1 $) where x = 5";
    let prog = parse(src).expect("parse should succeed");
    assert_eq!(prog.stmts.len(), 1);
    match &prog.stmts[0] {
        Stmt::Decl(cpl_compiler::ast::Decl::Let { name, body, .. }) => {
            assert_eq!(name, "y");
            assert!(matches!(body, Expr::Where { .. }));
        }
        other => panic!("unexpected stmt: {other:?}"),
    }
}

#[test]
fn sema_rejects_undefined_var_wrong_arity_and_stray_result_is() {
    let err_undef = analyze("Write(missing_var)").unwrap_err();
    assert!(matches!(err_undef, CplError::Semantic { .. }));

    let err_arity = analyze("let f(a, b) = a + b\nWrite(f(1))").unwrap_err();
    assert!(matches!(err_arity, CplError::Semantic { .. }));

    let err_result = analyze("result is 42").unwrap_err();
    assert!(matches!(err_result, CplError::Semantic { .. }));
}

#[test]
fn vm_executes_recursive_factorial_and_mccarthy_cond() {
    let src = include_str!("../examples/factorial.cpl");
    let out = compile_and_run(src).expect("VM run should succeed");
    assert_eq!(
        out,
        "fact(1) = 1\nfact(2) = 2\nfact(3) = 6\nfact(4) = 24\nfact(5) = 120\nfact(6) = 720\n"
    );
}

#[test]
fn vm_executes_valof_and_where_clauses() {
    let src = include_str!("../examples/valof_where.cpl");
    let out = compile_and_run(src).expect("VM run should succeed");
    assert_eq!(out, "y = 11\nz = 42\n");
}

#[test]
fn vm_executes_for_step_to_fizzbuzz() {
    let src = include_str!("../examples/fizzbuzz.cpl");
    let out = compile_and_run(src).expect("VM run should succeed");
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines.len(), 15);
    assert_eq!(lines[0], "1");
    assert_eq!(lines[2], "Fizz");
    assert_eq!(lines[4], "Buzz");
    assert_eq!(lines[14], "FizzBuzz");
}

#[test]
fn vm_executes_while_until_unless_and_routines() {
    let src = r#"
rt greet(n) be {
    let i = 0
    while i < n do {
        unless i = 1 then {
            Write(i)
            WriteS(" ")
        }
        i := i + 1
    }
    Newline
}
greet(4)
"#;
    let out = compile_and_run(src).expect("VM run should succeed");
    assert_eq!(out, "0 2 3 \n");
}

#[test]
fn bytecode_emits_and_c_backend_generates_valid_c99() {
    let src = include_str!("../examples/valof_where.cpl");
    let bc = compile_to_bytecode(src).expect("bytecode compile should succeed");
    assert!(!bc.code.is_empty());

    let c_src = compile_to_c(src).expect("C99 emit should succeed");
    assert!(c_src.contains("int main(void)"));
    assert!(c_src.contains("__cpl_where_"));

    // If a system C compiler is installed, compile and verify output matches VM
    if let Ok(status) = Command::new("cc").arg("--version").output() {
        if status.status.success() {
            let tmp_dir = std::env::temp_dir();
            let c_path = tmp_dir.join("cpl_test_valof.c");
            let bin_path = tmp_dir.join("cpl_test_valof");
            std::fs::write(&c_path, &c_src).unwrap();
            let cc = Command::new("cc")
                .args(["-std=c99", "-O2", c_path.to_str().unwrap(), "-o", bin_path.to_str().unwrap()])
                .output()
                .unwrap();
            assert!(cc.status.success(), "cc failed: {}", String::from_utf8_lossy(&cc.stderr));
            let run = Command::new(&bin_path).output().unwrap();
            assert_eq!(String::from_utf8_lossy(&run.stdout), "y = 11\nz = 42\n");
            let _ = std::fs::remove_file(&c_path);
            let _ = std::fs::remove_file(&bin_path);
        }
    }
}
