use crate::ast::{Decl, Expr, Program, Stmt};
use crate::error::{CplError, Span};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SymbolKind {
    Var,
    Fn(usize),
}

/// Lexical scope, arity, and `valof`/`result is` validator.
pub struct SemanticAnalyzer {
    scopes: Vec<HashMap<String, SymbolKind>>,
    valof_depth: usize,
}

impl SemanticAnalyzer {
    pub fn new() -> Self {
        Self {
            scopes: vec![HashMap::new()],
            valof_depth: 0,
        }
    }

    fn push_scope(&mut self) {
        self.scopes.push(HashMap::new());
    }

    fn pop_scope(&mut self) {
        self.scopes.pop();
    }

    fn define(&mut self, name: &str, kind: SymbolKind) {
        if let Some(top) = self.scopes.last_mut() {
            top.insert(name.to_string(), kind);
        }
    }

    fn lookup(&self, name: &str) -> Option<SymbolKind> {
        for scope in self.scopes.iter().rev() {
            if let Some(k) = scope.get(name) {
                return Some(*k);
            }
        }
        None
    }

    pub fn analyze(&mut self, program: &Program) -> Result<(), CplError> {
        for stmt in &program.stmts {
            self.check_stmt(stmt)?;
        }
        Ok(())
    }

    fn check_decl(&mut self, decl: &Decl) -> Result<(), CplError> {
        match decl {
            Decl::Let {
                name,
                params,
                body,
                is_rec,
                ..
            } => {
                let kind = match params {
                    Some(p) => SymbolKind::Fn(p.len()),
                    None => SymbolKind::Var,
                };
                if *is_rec || params.is_some() {
                    self.define(name, kind);
                }
                if let Some(p) = params {
                    self.push_scope();
                    for param in p {
                        self.define(param, SymbolKind::Var);
                    }
                    self.check_expr(body)?;
                    self.pop_scope();
                } else {
                    self.check_expr(body)?;
                    self.define(name, kind);
                }
                Ok(())
            }
            Decl::Routine {
                name, params, body, ..
            } => {
                self.define(name, SymbolKind::Fn(params.len()));
                self.push_scope();
                for p in params {
                    self.define(p, SymbolKind::Var);
                }
                self.check_stmt(body)?;
                self.pop_scope();
                Ok(())
            }
        }
    }

    fn check_stmt(&mut self, stmt: &Stmt) -> Result<(), CplError> {
        match stmt {
            Stmt::Decl(d) => self.check_decl(d),
            Stmt::Assign { name, value, span } => {
                self.check_expr(value)?;
                match self.lookup(name) {
                    Some(SymbolKind::Var) => Ok(()),
                    Some(SymbolKind::Fn(_)) => Err(CplError::Semantic {
                        span: *span,
                        msg: format!("cannot assign to function/routine '{name}'"),
                    }),
                    None => Err(CplError::Semantic {
                        span: *span,
                        msg: format!("undefined variable '{name}'"),
                    }),
                }
            }
            Stmt::Block { stmts, .. } => {
                self.push_scope();
                for s in stmts {
                    self.check_stmt(s)?;
                }
                self.pop_scope();
                Ok(())
            }
            Stmt::If {
                cond, then_branch, ..
            }
            | Stmt::Unless {
                cond, then_branch, ..
            } => {
                self.check_expr(cond)?;
                self.check_stmt(then_branch)
            }
            Stmt::Test {
                cond,
                then_branch,
                or_branch,
                ..
            } => {
                self.check_expr(cond)?;
                self.check_stmt(then_branch)?;
                self.check_stmt(or_branch)
            }
            Stmt::While { cond, body, .. } | Stmt::Until { cond, body, .. } => {
                self.check_expr(cond)?;
                self.check_stmt(body)
            }
            Stmt::For {
                var,
                start,
                step,
                end,
                body,
                ..
            } => {
                self.check_expr(start)?;
                if let Some(s) = step {
                    self.check_expr(s)?;
                }
                self.check_expr(end)?;
                self.push_scope();
                self.define(var, SymbolKind::Var);
                self.check_stmt(body)?;
                self.pop_scope();
                Ok(())
            }
            Stmt::ResultIs { value, span } => {
                if self.valof_depth == 0 {
                    return Err(CplError::Semantic {
                        span: *span,
                        msg: "'result is' used outside of a 'valof' block".to_string(),
                    });
                }
                self.check_expr(value)
            }
            Stmt::Call { callee, args, span } => self.check_call(callee, args, *span),
            Stmt::Write { value, .. } | Stmt::WriteS { value, .. } => self.check_expr(value),
            Stmt::Newline { .. } => Ok(()),
            Stmt::Where { stmt, decls, .. } => {
                self.push_scope();
                for d in decls {
                    self.check_decl(d)?;
                }
                self.check_stmt(stmt)?;
                self.pop_scope();
                Ok(())
            }
        }
    }

    fn check_call(&mut self, callee: &str, args: &[Expr], span: Span) -> Result<(), CplError> {
        for a in args {
            self.check_expr(a)?;
        }
        match self.lookup(callee) {
            Some(SymbolKind::Fn(arity)) => {
                if args.len() != arity {
                    Err(CplError::Semantic {
                        span,
                        msg: format!(
                            "function '{callee}' expects {arity} argument(s), got {}",
                            args.len()
                        ),
                    })
                } else {
                    Ok(())
                }
            }
            Some(SymbolKind::Var) => Err(CplError::Semantic {
                span,
                msg: format!("'{callee}' is a variable, not callable"),
            }),
            None => Err(CplError::Semantic {
                span,
                msg: format!("undefined function or routine '{callee}'"),
            }),
        }
    }

    fn check_expr(&mut self, expr: &Expr) -> Result<(), CplError> {
        match expr {
            Expr::Int(_, _) | Expr::Real(_, _) | Expr::Bool(_, _) | Expr::Str(_, _) => Ok(()),
            Expr::Ident(name, span) => match self.lookup(name) {
                Some(_) => Ok(()),
                None => Err(CplError::Semantic {
                    span: *span,
                    msg: format!("undefined identifier '{name}'"),
                }),
            },
            Expr::Unary { expr, .. } => self.check_expr(expr),
            Expr::Binary { left, right, .. } => {
                self.check_expr(left)?;
                self.check_expr(right)
            }
            Expr::Cond {
                cond,
                then_expr,
                else_expr,
                ..
            } => {
                self.check_expr(cond)?;
                self.check_expr(then_expr)?;
                self.check_expr(else_expr)
            }
            Expr::Call { callee, args, span } => self.check_call(callee, args, *span),
            Expr::Valof { stmts, .. } => {
                self.push_scope();
                self.valof_depth += 1;
                let res = (|| {
                    for s in stmts {
                        self.check_stmt(s)?;
                    }
                    Ok(())
                })();
                self.valof_depth -= 1;
                self.pop_scope();
                res
            }
            Expr::Where { expr, decls, .. } => {
                self.push_scope();
                for d in decls {
                    self.check_decl(d)?;
                }
                self.check_expr(expr)?;
                self.pop_scope();
                Ok(())
            }
        }
    }
}

pub fn analyze(program: &Program) -> Result<(), CplError> {
    SemanticAnalyzer::new().analyze(program)
}
