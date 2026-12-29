use crate::ast::{BinOp, Decl, Expr, Program, Stmt, UnOp};
use crate::error::CplError;
use std::collections::HashMap;

/// Bytecode instruction set for the CPL stack VM.
#[derive(Debug, Clone, PartialEq)]
pub enum Op {
    PushInt(i64),
    PushReal(f64),
    PushBool(bool),
    PushStr(String),
    Load(String),
    Define(String),
    Store(String),
    EnterScope,
    ExitScope,
    Neg,
    Not,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    Jump(usize),
    JumpIfFalse(usize),
    Call { name: String, argc: usize },
    Return,
    ValofEnter,
    ValofReturn,
    Write,
    WriteS,
    Newline,
    Pop,
    Halt,
}

#[derive(Debug, Clone, PartialEq)]
pub struct FunctionMeta {
    pub name: String,
    pub params: Vec<String>,
    pub entry_ip: usize,
    pub is_routine: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct BytecodeModule {
    pub code: Vec<Op>,
    pub functions: HashMap<String, FunctionMeta>,
    pub main_ip: usize,
}

struct Compiler {
    code: Vec<Op>,
    functions: HashMap<String, FunctionMeta>,
}

impl Compiler {
    fn new() -> Self {
        Self {
            code: Vec::new(),
            functions: HashMap::new(),
        }
    }

    fn emit(&mut self, op: Op) -> usize {
        let idx = self.code.len();
        self.code.push(op);
        idx
    }

    fn patch_jump(&mut self, idx: usize, target: usize) {
        match &mut self.code[idx] {
            Op::Jump(t) | Op::JumpIfFalse(t) => *t = target,
            _ => unreachable!("attempted to patch non-jump op"),
        }
    }

    fn compile_program(mut self, program: &Program) -> Result<BytecodeModule, CplError> {
        // Reserve a jump to main entry so function bodies can live cleanly before or after.
        let jump_to_main = self.emit(Op::Jump(0));

        // First collect and compile top-level functions & routines; also allow nested ones.
        let main_ip = self.code.len();
        self.patch_jump(jump_to_main, main_ip);

        for stmt in &program.stmts {
            self.compile_stmt(stmt)?;
        }
        self.emit(Op::Halt);

        Ok(BytecodeModule {
            code: self.code,
            functions: self.functions,
            main_ip,
        })
    }

    fn compile_decl(&mut self, decl: &Decl) -> Result<(), CplError> {
        match decl {
            Decl::Let {
                name,
                params: None,
                body,
                ..
            } => {
                self.compile_expr(body)?;
                self.emit(Op::Define(name.clone()));
                Ok(())
            }
            Decl::Let {
                name,
                params: Some(params),
                body,
                ..
            } => {
                let skip_fn = self.emit(Op::Jump(0));
                let entry_ip = self.code.len();
                self.functions.insert(
                    name.clone(),
                    FunctionMeta {
                        name: name.clone(),
                        params: params.clone(),
                        entry_ip,
                        is_routine: false,
                    },
                );
                self.compile_expr(body)?;
                self.emit(Op::Return);
                let after = self.code.len();
                self.patch_jump(skip_fn, after);
                Ok(())
            }
            Decl::Routine {
                name, params, body, ..
            } => {
                let skip_rt = self.emit(Op::Jump(0));
                let entry_ip = self.code.len();
                self.functions.insert(
                    name.clone(),
                    FunctionMeta {
                        name: name.clone(),
                        params: params.clone(),
                        entry_ip,
                        is_routine: true,
                    },
                );
                self.compile_stmt(body)?;
                self.emit(Op::PushInt(0));
                self.emit(Op::Return);
                let after = self.code.len();
                self.patch_jump(skip_rt, after);
                Ok(())
            }
        }
    }

    fn compile_stmt(&mut self, stmt: &Stmt) -> Result<(), CplError> {
        match stmt {
            Stmt::Decl(d) => self.compile_decl(d),
            Stmt::Assign { name, value, .. } => {
                self.compile_expr(value)?;
                self.emit(Op::Store(name.clone()));
                Ok(())
            }
            Stmt::Block { stmts, .. } => {
                self.emit(Op::EnterScope);
                for s in stmts {
                    self.compile_stmt(s)?;
                }
                self.emit(Op::ExitScope);
                Ok(())
            }
            Stmt::If {
                cond, then_branch, ..
            } => {
                self.compile_expr(cond)?;
                let jf = self.emit(Op::JumpIfFalse(0));
                self.compile_stmt(then_branch)?;
                let end = self.code.len();
                self.patch_jump(jf, end);
                Ok(())
            }
            Stmt::Unless {
                cond, then_branch, ..
            } => {
                self.compile_expr(cond)?;
                self.emit(Op::Not);
                let jf = self.emit(Op::JumpIfFalse(0));
                self.compile_stmt(then_branch)?;
                let end = self.code.len();
                self.patch_jump(jf, end);
                Ok(())
            }
            Stmt::Test {
                cond,
                then_branch,
                or_branch,
                ..
            } => {
                self.compile_expr(cond)?;
                let jf = self.emit(Op::JumpIfFalse(0));
                self.compile_stmt(then_branch)?;
                let j_end = self.emit(Op::Jump(0));
                let else_ip = self.code.len();
                self.patch_jump(jf, else_ip);
                self.compile_stmt(or_branch)?;
                let end = self.code.len();
                self.patch_jump(j_end, end);
                Ok(())
            }
            Stmt::While { cond, body, .. } => {
                let loop_start = self.code.len();
                self.compile_expr(cond)?;
                let jf = self.emit(Op::JumpIfFalse(0));
                self.compile_stmt(body)?;
                self.emit(Op::Jump(loop_start));
                let end = self.code.len();
                self.patch_jump(jf, end);
                Ok(())
            }
            Stmt::Until { cond, body, .. } => {
                let loop_start = self.code.len();
                self.compile_expr(cond)?;
                self.emit(Op::Not);
                let jf = self.emit(Op::JumpIfFalse(0));
                self.compile_stmt(body)?;
                self.emit(Op::Jump(loop_start));
                let end = self.code.len();
                self.patch_jump(jf, end);
                Ok(())
            }
            Stmt::For {
                var,
                start,
                step,
                end,
                body,
                ..
            } => {
                let step_var = format!("__step_{var}_{}", self.code.len());
                let end_var = format!("__end_{var}_{}", self.code.len());
                self.emit(Op::EnterScope);
                self.compile_expr(start)?;
                self.emit(Op::Define(var.clone()));
                if let Some(s) = step {
                    self.compile_expr(s)?;
                } else {
                    self.emit(Op::PushInt(1));
                }
                self.emit(Op::Define(step_var.clone()));
                self.compile_expr(end)?;
                self.emit(Op::Define(end_var.clone()));

                let loop_start = self.code.len();
                // Check (step >= 0 and var <= end) or (step < 0 and var >= end)
                // Simplified: if step >= 0 -> var <= end; else var >= end
                self.emit(Op::Load(step_var.clone()));
                self.emit(Op::PushInt(0));
                self.emit(Op::Ge);
                let jf_neg = self.emit(Op::JumpIfFalse(0));
                self.emit(Op::Load(var.clone()));
                self.emit(Op::Load(end_var.clone()));
                self.emit(Op::Le);
                let j_cond_done = self.emit(Op::Jump(0));
                let neg_check = self.code.len();
                self.patch_jump(jf_neg, neg_check);
                self.emit(Op::Load(var.clone()));
                self.emit(Op::Load(end_var));
                self.emit(Op::Ge);
                let cond_done = self.code.len();
                self.patch_jump(j_cond_done, cond_done);

                let jf_exit = self.emit(Op::JumpIfFalse(0));
                self.compile_stmt(body)?;
                self.emit(Op::Load(var.clone()));
                self.emit(Op::Load(step_var));
                self.emit(Op::Add);
                self.emit(Op::Store(var.clone()));
                self.emit(Op::Jump(loop_start));

                let exit_ip = self.code.len();
                self.patch_jump(jf_exit, exit_ip);
                self.emit(Op::ExitScope);
                Ok(())
            }
            Stmt::ResultIs { value, .. } => {
                self.compile_expr(value)?;
                self.emit(Op::ValofReturn);
                Ok(())
            }
            Stmt::Call { callee, args, .. } => {
                for a in args {
                    self.compile_expr(a)?;
                }
                self.emit(Op::Call {
                    name: callee.clone(),
                    argc: args.len(),
                });
                self.emit(Op::Pop);
                Ok(())
            }
            Stmt::Write { value, .. } => {
                self.compile_expr(value)?;
                self.emit(Op::Write);
                Ok(())
            }
            Stmt::WriteS { value, .. } => {
                self.compile_expr(value)?;
                self.emit(Op::WriteS);
                Ok(())
            }
            Stmt::Newline { .. } => {
                self.emit(Op::Newline);
                Ok(())
            }
            Stmt::Where { stmt, decls, .. } => {
                self.emit(Op::EnterScope);
                for d in decls {
                    self.compile_decl(d)?;
                }
                self.compile_stmt(stmt)?;
                self.emit(Op::ExitScope);
                Ok(())
            }
        }
    }

    fn compile_expr(&mut self, expr: &Expr) -> Result<(), CplError> {
        match expr {
            Expr::Int(v, _) => {
                self.emit(Op::PushInt(*v));
            }
            Expr::Real(v, _) => {
                self.emit(Op::PushReal(*v));
            }
            Expr::Bool(v, _) => {
                self.emit(Op::PushBool(*v));
            }
            Expr::Str(s, _) => {
                self.emit(Op::PushStr(s.clone()));
            }
            Expr::Ident(name, _) => {
                self.emit(Op::Load(name.clone()));
            }
            Expr::Unary { op, expr, .. } => {
                self.compile_expr(expr)?;
                match op {
                    UnOp::Neg => {
                        self.emit(Op::Neg);
                    }
                    UnOp::Not => {
                        self.emit(Op::Not);
                    }
                }
            }
            Expr::Binary {
                op, left, right, ..
            } => {
                match op {
                    BinOp::And => {
                        self.compile_expr(left)?;
                        let jf = self.emit(Op::JumpIfFalse(0));
                        self.compile_expr(right)?;
                        let j_end = self.emit(Op::Jump(0));
                        let f_ip = self.code.len();
                        self.patch_jump(jf, f_ip);
                        self.emit(Op::PushBool(false));
                        let end = self.code.len();
                        self.patch_jump(j_end, end);
                    }
                    BinOp::Or => {
                        self.compile_expr(left)?;
                        let jf = self.emit(Op::JumpIfFalse(0));
                        self.emit(Op::PushBool(true));
                        let j_end = self.emit(Op::Jump(0));
                        let r_ip = self.code.len();
                        self.patch_jump(jf, r_ip);
                        self.compile_expr(right)?;
                        let end = self.code.len();
                        self.patch_jump(j_end, end);
                    }
                    _ => {
                        self.compile_expr(left)?;
                        self.compile_expr(right)?;
                        let op_code = match op {
                            BinOp::Add => Op::Add,
                            BinOp::Sub => Op::Sub,
                            BinOp::Mul => Op::Mul,
                            BinOp::Div => Op::Div,
                            BinOp::Mod => Op::Mod,
                            BinOp::Eq => Op::Eq,
                            BinOp::Ne => Op::Ne,
                            BinOp::Lt => Op::Lt,
                            BinOp::Le => Op::Le,
                            BinOp::Gt => Op::Gt,
                            BinOp::Ge => Op::Ge,
                            BinOp::And | BinOp::Or => unreachable!(),
                        };
                        self.emit(op_code);
                    }
                }
            }
            Expr::Cond {
                cond,
                then_expr,
                else_expr,
                ..
            } => {
                self.compile_expr(cond)?;
                let jf = self.emit(Op::JumpIfFalse(0));
                self.compile_expr(then_expr)?;
                let j_end = self.emit(Op::Jump(0));
                let else_ip = self.code.len();
                self.patch_jump(jf, else_ip);
                self.compile_expr(else_expr)?;
                let end = self.code.len();
                self.patch_jump(j_end, end);
            }
            Expr::Call { callee, args, .. } => {
                for a in args {
                    self.compile_expr(a)?;
                }
                self.emit(Op::Call {
                    name: callee.clone(),
                    argc: args.len(),
                });
            }
            Expr::Valof { stmts, .. } => {
                self.emit(Op::ValofEnter);
                for s in stmts {
                    self.compile_stmt(s)?;
                }
                // Fallback if control falls through without `result is`
                self.emit(Op::PushInt(0));
                self.emit(Op::ValofReturn);
            }
            Expr::Where { expr, decls, .. } => {
                self.emit(Op::EnterScope);
                for d in decls {
                    self.compile_decl(d)?;
                }
                self.compile_expr(expr)?;
                self.emit(Op::ExitScope);
            }
        }
        Ok(())
    }
}

pub fn compile(program: &Program) -> Result<BytecodeModule, CplError> {
    Compiler::new().compile_program(program)
}
