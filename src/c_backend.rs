use crate::ast::{BinOp, Decl, Expr, Program, Stmt, UnOp};
use std::fmt::Write as _;

/// Standalone C99 code generator for validated CPL programs.
pub struct CBackend {
    helpers: String,
    main_body: String,
    valof_counter: usize,
}

impl CBackend {
    pub fn new() -> Self {
        Self {
            helpers: String::new(),
            main_body: String::new(),
            valof_counter: 0,
        }
    }

    pub fn emit(mut self, program: &Program) -> String {
        for stmt in &program.stmts {
            self.emit_stmt_into(stmt, true);
        }

        let mut out = String::new();
        out.push_str("#include <stdio.h>\n#include <stdint.h>\n#include <stdbool.h>\n\n");
        out.push_str(
            "typedef int64_t cpl_int_t;\n\
             static void cpl_write_int(cpl_int_t v) { printf(\"%lld\", (long long)v); }\n\
             static void cpl_write_str(const char *s) { printf(\"%s\", s); }\n\
             static void cpl_newline(void) { putchar('\\n'); }\n\n",
        );
        out.push_str(&self.helpers);
        out.push_str("int main(void) {\n");
        out.push_str(&self.main_body);
        out.push_str("    return 0;\n}\n");
        out
    }

    fn emit_stmt_into(&mut self, stmt: &Stmt, in_main: bool) {
        let mut buf = String::new();
        self.write_stmt(stmt, &mut buf, 1);
        if in_main {
            self.main_body.push_str(&buf);
        }
    }

    fn write_decl(&mut self, decl: &Decl, out: &mut String, indent: usize) {
        let pad = "    ".repeat(indent);
        match decl {
            Decl::Let {
                name,
                params: None,
                body,
                ..
            } => {
                let expr_c = self.emit_expr(body);
                let _ = writeln!(out, "{pad}cpl_int_t {name} = {expr_c};");
            }
            Decl::Let {
                name,
                params: Some(params),
                body,
                ..
            } => {
                let sig_params = if params.is_empty() {
                    "void".to_string()
                } else {
                    params
                        .iter()
                        .map(|p| format!("cpl_int_t {p}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let body_c = self.emit_expr(body);
                let _ = writeln!(
                    self.helpers,
                    "static cpl_int_t {name}({sig_params}) {{\n    return {body_c};\n}}\n"
                );
            }
            Decl::Routine {
                name, params, body, ..
            } => {
                let sig_params = if params.is_empty() {
                    "void".to_string()
                } else {
                    params
                        .iter()
                        .map(|p| format!("cpl_int_t {p}"))
                        .collect::<Vec<_>>()
                        .join(", ")
                };
                let mut r_body = String::new();
                self.write_stmt(body, &mut r_body, 1);
                let _ = writeln!(
                    self.helpers,
                    "static void {name}({sig_params}) {{\n{r_body}}}\n"
                );
            }
        }
    }

    fn write_stmt(&mut self, stmt: &Stmt, out: &mut String, indent: usize) {
        let pad = "    ".repeat(indent);
        match stmt {
            Stmt::Decl(d) => self.write_decl(d, out, indent),
            Stmt::Assign { name, value, .. } => {
                let v = self.emit_expr(value);
                let _ = writeln!(out, "{pad}{name} = {v};");
            }
            Stmt::Block { stmts, .. } => {
                let _ = writeln!(out, "{pad}{{");
                for s in stmts {
                    self.write_stmt(s, out, indent + 1);
                }
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::If {
                cond, then_branch, ..
            } => {
                let c = self.emit_expr(cond);
                let _ = writeln!(out, "{pad}if ({c}) {{");
                self.write_stmt(then_branch, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::Unless {
                cond, then_branch, ..
            } => {
                let c = self.emit_expr(cond);
                let _ = writeln!(out, "{pad}if (!({c})) {{");
                self.write_stmt(then_branch, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::Test {
                cond,
                then_branch,
                or_branch,
                ..
            } => {
                let c = self.emit_expr(cond);
                let _ = writeln!(out, "{pad}if ({c}) {{");
                self.write_stmt(then_branch, out, indent + 1);
                let _ = writeln!(out, "{pad}}} else {{");
                self.write_stmt(or_branch, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::While { cond, body, .. } => {
                let c = self.emit_expr(cond);
                let _ = writeln!(out, "{pad}while ({c}) {{");
                self.write_stmt(body, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::Until { cond, body, .. } => {
                let c = self.emit_expr(cond);
                let _ = writeln!(out, "{pad}while (!({c})) {{");
                self.write_stmt(body, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::For {
                var,
                start,
                step,
                end,
                body,
                ..
            } => {
                let s = self.emit_expr(start);
                let st = step
                    .as_ref()
                    .map(|e| self.emit_expr(e))
                    .unwrap_or_else(|| "1".to_string());
                let en = self.emit_expr(end);
                let _ = writeln!(
                    out,
                    "{pad}for (cpl_int_t {var} = {s}, __step = {st}, __end = {en}; (__step >= 0 ? {var} <= __end : {var} >= __end); {var} += __step) {{"
                );
                self.write_stmt(body, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
            Stmt::ResultIs { value, .. } => {
                let v = self.emit_expr(value);
                let _ = writeln!(out, "{pad}return {v};");
            }
            Stmt::Call { callee, args, .. } => {
                let arg_s = args
                    .iter()
                    .map(|a| self.emit_expr(a))
                    .collect::<Vec<_>>()
                    .join(", ");
                let _ = writeln!(out, "{pad}{callee}({arg_s});");
            }
            Stmt::Write { value, .. } => {
                if let Expr::Str(s, _) = value {
                    let _ = writeln!(out, "{pad}cpl_write_str(\"{}\");", escape_c_str(s));
                } else {
                    let v = self.emit_expr(value);
                    let _ = writeln!(out, "{pad}cpl_write_int({v});");
                }
            }
            Stmt::WriteS { value, .. } => {
                if let Expr::Str(s, _) = value {
                    let _ = writeln!(out, "{pad}cpl_write_str(\"{}\");", escape_c_str(s));
                } else {
                    let v = self.emit_expr(value);
                    let _ = writeln!(out, "{pad}cpl_write_int({v});");
                }
            }
            Stmt::Newline { .. } => {
                let _ = writeln!(out, "{pad}cpl_newline();");
            }
            Stmt::Where { stmt, decls, .. } => {
                let _ = writeln!(out, "{pad}{{");
                for d in decls {
                    self.write_decl(d, out, indent + 1);
                }
                self.write_stmt(stmt, out, indent + 1);
                let _ = writeln!(out, "{pad}}}");
            }
        }
    }

    fn emit_expr(&mut self, expr: &Expr) -> String {
        match expr {
            Expr::Int(v, _) => format!("{v}LL"),
            Expr::Real(v, _) => format!("{v}"),
            Expr::Bool(b, _) => if *b { "1" } else { "0" }.to_string(),
            Expr::Str(s, _) => format!("\"{}\"", escape_c_str(s)),
            Expr::Ident(n, _) => n.clone(),
            Expr::Unary { op, expr, .. } => {
                let inner = self.emit_expr(expr);
                match op {
                    UnOp::Neg => format!("(-({inner}))"),
                    UnOp::Not => format!("(!({inner}))"),
                }
            }
            Expr::Binary {
                op, left, right, ..
            } => {
                let l = self.emit_expr(left);
                let r = self.emit_expr(right);
                let sym = match op {
                    BinOp::Add => "+",
                    BinOp::Sub => "-",
                    BinOp::Mul => "*",
                    BinOp::Div => "/",
                    BinOp::Mod => "%",
                    BinOp::Eq => "==",
                    BinOp::Ne => "!=",
                    BinOp::Lt => "<",
                    BinOp::Le => "<=",
                    BinOp::Gt => ">",
                    BinOp::Ge => ">=",
                    BinOp::And => "&&",
                    BinOp::Or => "||",
                };
                format!("({l} {sym} {r})")
            }
            Expr::Cond {
                cond,
                then_expr,
                else_expr,
                ..
            } => {
                let c = self.emit_expr(cond);
                let t = self.emit_expr(then_expr);
                let e = self.emit_expr(else_expr);
                format!("(({c}) ? ({t}) : ({e}))")
            }
            Expr::Call { callee, args, .. } => {
                let arg_s = args
                    .iter()
                    .map(|a| self.emit_expr(a))
                    .collect::<Vec<_>>()
                    .join(", ");
                format!("{callee}({arg_s})")
            }
            Expr::Valof { stmts, .. } => {
                self.valof_counter += 1;
                let fname = format!("__cpl_valof_{}", self.valof_counter);
                let mut body = String::new();
                for s in stmts {
                    self.write_stmt(s, &mut body, 1);
                }
                let _ = writeln!(
                    self.helpers,
                    "static cpl_int_t {fname}(void) {{\n{body}    return 0;\n}}\n"
                );
                format!("{fname}()")
            }
            Expr::Where { expr, decls, .. } => {
                self.valof_counter += 1;
                let fname = format!("__cpl_where_{}", self.valof_counter);
                let mut body = String::new();
                for d in decls {
                    self.write_decl(d, &mut body, 1);
                }
                if let Expr::Valof { stmts, .. } = expr.as_ref() {
                    for s in stmts {
                        self.write_stmt(s, &mut body, 1);
                    }
                    let _ = writeln!(body, "    return 0;");
                } else {
                    let inner = self.emit_expr(expr);
                    let _ = writeln!(body, "    return {inner};");
                }
                let _ = writeln!(
                    self.helpers,
                    "static cpl_int_t {fname}(void) {{\n{body}}}\n"
                );
                format!("{fname}()")
            }
        }
    }
}

fn escape_c_str(s: &str) -> String {
    s.replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\t', "\\t")
}

pub fn emit_c(program: &Program) -> String {
    CBackend::new().emit(program)
}
