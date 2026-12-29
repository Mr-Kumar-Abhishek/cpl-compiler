use cpl_compiler::{
    compile_and_run, compile_to_bytecode, compile_to_c, lex, parse,
};
use std::env;
use std::fs;
use std::process;

fn usage() -> ! {
    eprintln!("Usage: cplc <file.cpl> [--tokens] [--ast] [--emit-bc] [--emit-c] [--run]");
    process::exit(2);
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        usage();
    }

    let mut file_path: Option<String> = None;
    let mut show_tokens = false;
    let mut show_ast = false;
    let mut emit_bc = false;
    let mut emit_c = false;
    let mut run = false;

    for a in args {
        match a.as_str() {
            "--tokens" => show_tokens = true,
            "--ast" => show_ast = true,
            "--emit-bc" => emit_bc = true,
            "--emit-c" => emit_c = true,
            "--run" => run = true,
            "--help" | "-h" => usage(),
            flag if flag.starts_with('-') => {
                eprintln!("Unknown flag: {flag}");
                usage();
            }
            path => file_path = Some(path.to_string()),
        }
    }

    let path = file_path.unwrap_or_else(|| usage());
    if !show_tokens && !show_ast && !emit_bc && !emit_c && !run {
        run = true;
    }

    let source = fs::read_to_string(&path).unwrap_or_else(|e| {
        eprintln!("Failed to read '{path}': {e}");
        process::exit(1);
    });

    if show_tokens {
        match lex(&source) {
            Ok(toks) => {
                for t in toks {
                    println!("{}: {:?}", t.span, t.kind);
                }
            }
            Err(e) => {
                eprintln!("{e}");
                process::exit(1);
            }
        }
    }

    if show_ast {
        match parse(&source) {
            Ok(ast) => println!("{ast:#?}"),
            Err(e) => {
                eprintln!("{e}");
                process::exit(1);
            }
        }
    }

    if emit_bc {
        match compile_to_bytecode(&source) {
            Ok(bc) => {
                for (ip, op) in bc.code.iter().enumerate() {
                    println!("{ip:04}: {op:?}");
                }
            }
            Err(e) => {
                eprintln!("{e}");
                process::exit(1);
            }
        }
    }

    if emit_c {
        match compile_to_c(&source) {
            Ok(c_src) => println!("{c_src}"),
            Err(e) => {
                eprintln!("{e}");
                process::exit(1);
            }
        }
    }

    if run {
        match compile_and_run(&source) {
            Ok(out) => print!("{out}"),
            Err(e) => {
                eprintln!("{e}");
                process::exit(1);
            }
        }
    }
}
