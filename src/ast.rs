use crate::error::Span;

/// Top-level CPL program.
#[derive(Debug, Clone, PartialEq)]
pub struct Program {
    pub stmts: Vec<Stmt>,
}

/// CPL declaration (`let`, `let rec`, `rt`).
#[derive(Debug, Clone, PartialEq)]
pub enum Decl {
    Let {
        name: String,
        params: Option<Vec<String>>,
        body: Expr,
        is_rec: bool,
        span: Span,
    },
    Routine {
        name: String,
        params: Vec<String>,
        body: Box<Stmt>,
        span: Span,
    },
}

/// CPL statement / command.
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Decl(Decl),
    Assign {
        name: String,
        value: Expr,
        span: Span,
    },
    Block {
        stmts: Vec<Stmt>,
        span: Span,
    },
    If {
        cond: Expr,
        then_branch: Box<Stmt>,
        span: Span,
    },
    Unless {
        cond: Expr,
        then_branch: Box<Stmt>,
        span: Span,
    },
    Test {
        cond: Expr,
        then_branch: Box<Stmt>,
        or_branch: Box<Stmt>,
        span: Span,
    },
    While {
        cond: Expr,
        body: Box<Stmt>,
        span: Span,
    },
    Until {
        cond: Expr,
        body: Box<Stmt>,
        span: Span,
    },
    For {
        var: String,
        start: Expr,
        step: Option<Expr>,
        end: Expr,
        body: Box<Stmt>,
        span: Span,
    },
    ResultIs {
        value: Expr,
        span: Span,
    },
    Call {
        callee: String,
        args: Vec<Expr>,
        span: Span,
    },
    Write {
        value: Expr,
        span: Span,
    },
    WriteS {
        value: Expr,
        span: Span,
    },
    Newline {
        span: Span,
    },
    Where {
        stmt: Box<Stmt>,
        decls: Vec<Decl>,
        span: Span,
    },
}

/// Unary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum UnOp {
    Neg,
    Not,
}

/// Binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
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
    And,
    Or,
}

/// CPL expression.
#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    Int(i64, Span),
    Real(f64, Span),
    Bool(bool, Span),
    Str(String, Span),
    Ident(String, Span),
    Unary {
        op: UnOp,
        expr: Box<Expr>,
        span: Span,
    },
    Binary {
        op: BinOp,
        left: Box<Expr>,
        right: Box<Expr>,
        span: Span,
    },
    Cond {
        cond: Box<Expr>,
        then_expr: Box<Expr>,
        else_expr: Box<Expr>,
        span: Span,
    },
    Call {
        callee: String,
        args: Vec<Expr>,
        span: Span,
    },
    Valof {
        stmts: Vec<Stmt>,
        span: Span,
    },
    Where {
        expr: Box<Expr>,
        decls: Vec<Decl>,
        span: Span,
    },
}

impl Expr {
    pub fn span(&self) -> Span {
        match self {
            Expr::Int(_, s)
            | Expr::Real(_, s)
            | Expr::Bool(_, s)
            | Expr::Str(_, s)
            | Expr::Ident(_, s) => *s,
            Expr::Unary { span, .. }
            | Expr::Binary { span, .. }
            | Expr::Cond { span, .. }
            | Expr::Call { span, .. }
            | Expr::Valof { span, .. }
            | Expr::Where { span, .. } => *span,
        }
    }
}
