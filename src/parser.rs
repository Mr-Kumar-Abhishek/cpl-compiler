use crate::ast::{BinOp, Decl, Expr, Program, Stmt, UnOp};
use crate::error::{CplError, Span};
use crate::lexer::{Token, TokenKind};

/// Recursive-descent parser for CPL.
pub struct Parser {
    tokens: Vec<Token>,
    pos: usize,
}

impl Parser {
    pub fn new(tokens: Vec<Token>) -> Self {
        Self { tokens, pos: 0 }
    }

    pub fn parse_program(&mut self) -> Result<Program, CplError> {
        let mut stmts = Vec::new();
        while !self.at_eof() {
            while self.eat(&TokenKind::Semi) {}
            if self.at_eof() {
                break;
            }
            stmts.push(self.parse_stmt()?);
            while self.eat(&TokenKind::Semi) {}
        }
        Ok(Program { stmts })
    }

    fn peek(&self) -> &Token {
        self.tokens.get(self.pos).unwrap_or_else(|| self.tokens.last().unwrap())
    }

    fn peek_next(&self) -> Option<&Token> {
        self.tokens.get(self.pos + 1)
    }

    fn at_eof(&self) -> bool {
        matches!(self.peek().kind, TokenKind::Eof)
    }

    fn advance(&mut self) -> Token {
        let tok = self.peek().clone();
        if !self.at_eof() {
            self.pos += 1;
        }
        tok
    }

    fn eat(&mut self, kind: &TokenKind) -> bool {
        if &self.peek().kind == kind {
            self.advance();
            true
        } else {
            false
        }
    }

    fn expect(&mut self, kind: &TokenKind, expected_msg: &str) -> Result<Token, CplError> {
        if &self.peek().kind == kind {
            Ok(self.advance())
        } else {
            Err(CplError::Parse {
                span: self.peek().span,
                msg: format!("expected {expected_msg}, found {:?}", self.peek().kind),
            })
        }
    }

    fn expect_ident(&mut self) -> Result<(String, Span), CplError> {
        match self.peek().kind.clone() {
            TokenKind::Ident(name) => {
                let span = self.advance().span;
                Ok((name, span))
            }
            _ => Err(CplError::Parse {
                span: self.peek().span,
                msg: format!("expected identifier, found {:?}", self.peek().kind),
            }),
        }
    }

    fn parse_stmt(&mut self) -> Result<Stmt, CplError> {
        let mut stmt = self.parse_stmt_core()?;
        while self.eat(&TokenKind::Where) {
            let span = stmt_span(&stmt);
            let decls = self.parse_where_decls()?;
            stmt = Stmt::Where {
                stmt: Box::new(stmt),
                decls,
                span,
            };
        }
        Ok(stmt)
    }

    fn parse_stmt_core(&mut self) -> Result<Stmt, CplError> {
        let span = self.peek().span;
        match self.peek().kind.clone() {
            TokenKind::Let | TokenKind::Rt => Ok(Stmt::Decl(self.parse_decl()?)),
            TokenKind::LBlock => self.parse_block(),
            TokenKind::Result => {
                self.advance();
                self.expect(&TokenKind::Is, "'is' after 'result'")?;
                let value = self.parse_expr()?;
                Ok(Stmt::ResultIs { value, span })
            }
            TokenKind::ResultIs => {
                self.advance();
                let value = self.parse_expr()?;
                Ok(Stmt::ResultIs { value, span })
            }
            TokenKind::If => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(&TokenKind::Then, "'then' after if condition")?;
                let then_branch = Box::new(self.parse_stmt()?);
                Ok(Stmt::If {
                    cond,
                    then_branch,
                    span,
                })
            }
            TokenKind::Unless => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(&TokenKind::Then, "'then' after unless condition")?;
                let then_branch = Box::new(self.parse_stmt()?);
                Ok(Stmt::Unless {
                    cond,
                    then_branch,
                    span,
                })
            }
            TokenKind::Test => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(&TokenKind::Then, "'then' after test condition")?;
                let then_branch = Box::new(self.parse_stmt()?);
                if !self.eat(&TokenKind::Or) && !self.eat(&TokenKind::Else) {
                    return Err(CplError::Parse {
                        span: self.peek().span,
                        msg: "expected 'or' (or 'else') in test command".to_string(),
                    });
                }
                let or_branch = Box::new(self.parse_stmt()?);
                Ok(Stmt::Test {
                    cond,
                    then_branch,
                    or_branch,
                    span,
                })
            }
            TokenKind::While => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(&TokenKind::Do, "'do' after while condition")?;
                let body = Box::new(self.parse_stmt()?);
                Ok(Stmt::While { cond, body, span })
            }
            TokenKind::Until => {
                self.advance();
                let cond = self.parse_expr()?;
                self.expect(&TokenKind::Do, "'do' after until condition")?;
                let body = Box::new(self.parse_stmt()?);
                Ok(Stmt::Until { cond, body, span })
            }
            TokenKind::For => {
                self.advance();
                let (var, _) = self.expect_ident()?;
                self.expect(&TokenKind::Eq, "'=' after for variable")?;
                let start = self.parse_expr()?;
                let step = if self.eat(&TokenKind::Step) {
                    Some(self.parse_expr()?)
                } else {
                    None
                };
                self.expect(&TokenKind::To, "'to' in for loop")?;
                let end = self.parse_expr()?;
                self.expect(&TokenKind::Do, "'do' in for loop")?;
                let body = Box::new(self.parse_stmt()?);
                Ok(Stmt::For {
                    var,
                    start,
                    step,
                    end,
                    body,
                    span,
                })
            }
            TokenKind::Write => {
                self.advance();
                self.expect(&TokenKind::LParen, "'(' after Write")?;
                let value = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "')' after Write argument")?;
                Ok(Stmt::Write { value, span })
            }
            TokenKind::WriteS => {
                self.advance();
                self.expect(&TokenKind::LParen, "'(' after WriteS")?;
                let value = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "')' after WriteS argument")?;
                Ok(Stmt::WriteS { value, span })
            }
            TokenKind::Newline => {
                self.advance();
                if self.eat(&TokenKind::LParen) {
                    self.expect(&TokenKind::RParen, "')' after Newline(")?;
                }
                Ok(Stmt::Newline { span })
            }
            TokenKind::Ident(name) => {
                self.advance();
                if self.eat(&TokenKind::Assign) {
                    let value = self.parse_expr()?;
                    Ok(Stmt::Assign { name, value, span })
                } else if self.eat(&TokenKind::LParen) {
                    let args = self.parse_arg_list()?;
                    Ok(Stmt::Call {
                        callee: name,
                        args,
                        span,
                    })
                } else {
                    Ok(Stmt::Call {
                        callee: name,
                        args: Vec::new(),
                        span,
                    })
                }
            }
            other => Err(CplError::Parse {
                span,
                msg: format!("unexpected token {other:?} at start of statement"),
            }),
        }
    }

    fn parse_block(&mut self) -> Result<Stmt, CplError> {
        let span = self.expect(&TokenKind::LBlock, "block opener")?.span;
        let mut stmts = Vec::new();
        while !matches!(self.peek().kind, TokenKind::RBlock | TokenKind::Eof) {
            while self.eat(&TokenKind::Semi) {}
            if matches!(self.peek().kind, TokenKind::RBlock | TokenKind::Eof) {
                break;
            }
            stmts.push(self.parse_stmt()?);
            while self.eat(&TokenKind::Semi) {}
        }
        self.expect(&TokenKind::RBlock, "closing block delimiter")?;
        Ok(Stmt::Block { stmts, span })
    }

    fn parse_decl(&mut self) -> Result<Decl, CplError> {
        let span = self.peek().span;
        if self.eat(&TokenKind::Let) {
            let is_rec = self.eat(&TokenKind::Rec);
            let (name, _) = self.expect_ident()?;
            let params = if self.eat(&TokenKind::LParen) {
                Some(self.parse_param_list()?)
            } else {
                None
            };
            self.expect(&TokenKind::Eq, "'=' in let binding")?;
            let body = self.parse_expr()?;
            Ok(Decl::Let {
                name,
                params,
                body,
                is_rec,
                span,
            })
        } else if self.eat(&TokenKind::Rt) {
            let (name, _) = self.expect_ident()?;
            let params = if self.eat(&TokenKind::LParen) {
                self.parse_param_list()?
            } else {
                Vec::new()
            };
            self.expect(&TokenKind::Be, "'be' in routine declaration")?;
            let body = Box::new(self.parse_stmt()?);
            Ok(Decl::Routine {
                name,
                params,
                body,
                span,
            })
        } else {
            Err(CplError::Parse {
                span,
                msg: "expected 'let' or 'rt' declaration".to_string(),
            })
        }
    }

    fn parse_where_decls(&mut self) -> Result<Vec<Decl>, CplError> {
        let mut decls = Vec::new();
        loop {
            let span = self.peek().span;
            if matches!(self.peek().kind, TokenKind::Let | TokenKind::Rt) {
                decls.push(self.parse_decl()?);
            } else {
                // CPL allows `where x = 5` shorthand without repeating `let`
                let is_rec = self.eat(&TokenKind::Rec);
                let (name, _) = self.expect_ident()?;
                let params = if self.eat(&TokenKind::LParen) {
                    Some(self.parse_param_list()?)
                } else {
                    None
                };
                self.expect(&TokenKind::Eq, "'=' in where binding")?;
                let body = self.parse_expr()?;
                decls.push(Decl::Let {
                    name,
                    params,
                    body,
                    is_rec,
                    span,
                });
            }
            if !self.eat(&TokenKind::Comma) && !self.eat(&TokenKind::And) {
                break;
            }
        }
        Ok(decls)
    }

    fn parse_param_list(&mut self) -> Result<Vec<String>, CplError> {
        let mut params = Vec::new();
        if !matches!(self.peek().kind, TokenKind::RParen) {
            loop {
                let (name, _) = self.expect_ident()?;
                params.push(name);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(&TokenKind::RParen, "')' after parameter list")?;
        Ok(params)
    }

    fn parse_arg_list(&mut self) -> Result<Vec<Expr>, CplError> {
        let mut args = Vec::new();
        if !matches!(self.peek().kind, TokenKind::RParen) {
            loop {
                args.push(self.parse_expr()?);
                if !self.eat(&TokenKind::Comma) {
                    break;
                }
            }
        }
        self.expect(&TokenKind::RParen, "')' after argument list")?;
        Ok(args)
    }

    pub fn parse_expr(&mut self) -> Result<Expr, CplError> {
        let mut expr = self.parse_cond_expr()?;
        while self.eat(&TokenKind::Where) {
            let span = expr.span();
            let decls = self.parse_where_decls()?;
            expr = Expr::Where {
                expr: Box::new(expr),
                decls,
                span,
            };
        }
        Ok(expr)
    }

    fn parse_cond_expr(&mut self) -> Result<Expr, CplError> {
        let cond = self.parse_or_expr()?;
        if self.eat(&TokenKind::Arrow) {
            let span = cond.span();
            let then_expr = Box::new(self.parse_expr()?);
            self.expect(&TokenKind::Comma, "',' in McCarthy conditional '->'")?;
            let else_expr = Box::new(self.parse_cond_expr()?);
            Ok(Expr::Cond {
                cond: Box::new(cond),
                then_expr,
                else_expr,
                span,
            })
        } else {
            Ok(cond)
        }
    }

    fn parse_or_expr(&mut self) -> Result<Expr, CplError> {
        let mut left = self.parse_and_expr()?;
        while matches!(self.peek().kind, TokenKind::Or) {
            // Note: `or` inside `test ... then ... or ...` terminates `parse_stmt` branch,
            // so `or` here is safe inside expressions.
            if self.peek_next().is_some() {
                self.advance();
                let right = self.parse_and_expr()?;
                let span = left.span();
                left = Expr::Binary {
                    op: BinOp::Or,
                    left: Box::new(left),
                    right: Box::new(right),
                    span,
                };
            } else {
                break;
            }
        }
        Ok(left)
    }

    fn parse_and_expr(&mut self) -> Result<Expr, CplError> {
        let mut left = self.parse_rel_expr()?;
        while self.eat(&TokenKind::And) {
            let right = self.parse_rel_expr()?;
            let span = left.span();
            left = Expr::Binary {
                op: BinOp::And,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Ok(left)
    }

    fn parse_rel_expr(&mut self) -> Result<Expr, CplError> {
        let mut left = self.parse_add_expr()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Eq => BinOp::Eq,
                TokenKind::Ne => BinOp::Ne,
                TokenKind::Lt => BinOp::Lt,
                TokenKind::Le => BinOp::Le,
                TokenKind::Gt => BinOp::Gt,
                TokenKind::Ge => BinOp::Ge,
                _ => break,
            };
            self.advance();
            let right = self.parse_add_expr()?;
            let span = left.span();
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Ok(left)
    }

    fn parse_add_expr(&mut self) -> Result<Expr, CplError> {
        let mut left = self.parse_mul_expr()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Plus => BinOp::Add,
                TokenKind::Minus => BinOp::Sub,
                _ => break,
            };
            self.advance();
            let right = self.parse_mul_expr()?;
            let span = left.span();
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Ok(left)
    }

    fn parse_mul_expr(&mut self) -> Result<Expr, CplError> {
        let mut left = self.parse_unary_expr()?;
        loop {
            let op = match self.peek().kind {
                TokenKind::Star => BinOp::Mul,
                TokenKind::Slash => BinOp::Div,
                TokenKind::Mod => BinOp::Mod,
                _ => break,
            };
            self.advance();
            let right = self.parse_unary_expr()?;
            let span = left.span();
            left = Expr::Binary {
                op,
                left: Box::new(left),
                right: Box::new(right),
                span,
            };
        }
        Ok(left)
    }

    fn parse_unary_expr(&mut self) -> Result<Expr, CplError> {
        let span = self.peek().span;
        if self.eat(&TokenKind::Minus) {
            let expr = Box::new(self.parse_unary_expr()?);
            Ok(Expr::Unary {
                op: UnOp::Neg,
                expr,
                span,
            })
        } else if self.eat(&TokenKind::Not) {
            let expr = Box::new(self.parse_unary_expr()?);
            Ok(Expr::Unary {
                op: UnOp::Not,
                expr,
                span,
            })
        } else {
            self.parse_primary()
        }
    }

    fn parse_primary(&mut self) -> Result<Expr, CplError> {
        let tok = self.advance();
        match tok.kind {
            TokenKind::Int(v) => Ok(Expr::Int(v, tok.span)),
            TokenKind::Real(v) => Ok(Expr::Real(v, tok.span)),
            TokenKind::True => Ok(Expr::Bool(true, tok.span)),
            TokenKind::False => Ok(Expr::Bool(false, tok.span)),
            TokenKind::Str(s) => Ok(Expr::Str(s, tok.span)),
            TokenKind::Ident(name) => {
                if self.eat(&TokenKind::LParen) {
                    let args = self.parse_arg_list()?;
                    Ok(Expr::Call {
                        callee: name,
                        args,
                        span: tok.span,
                    })
                } else {
                    Ok(Expr::Ident(name, tok.span))
                }
            }
            TokenKind::Valof => {
                let block = self.parse_block()?;
                match block {
                    Stmt::Block { stmts, .. } => Ok(Expr::Valof {
                        stmts,
                        span: tok.span,
                    }),
                    _ => unreachable!(),
                }
            }
            TokenKind::LParen => {
                let expr = self.parse_expr()?;
                self.expect(&TokenKind::RParen, "')' after parenthesized expression")?;
                Ok(expr)
            }
            other => Err(CplError::Parse {
                span: tok.span,
                msg: format!("unexpected token {other:?} in expression"),
            }),
        }
    }
}

fn stmt_span(stmt: &Stmt) -> Span {
    match stmt {
        Stmt::Decl(Decl::Let { span, .. }) | Stmt::Decl(Decl::Routine { span, .. }) => *span,
        Stmt::Assign { span, .. }
        | Stmt::Block { span, .. }
        | Stmt::If { span, .. }
        | Stmt::Unless { span, .. }
        | Stmt::Test { span, .. }
        | Stmt::While { span, .. }
        | Stmt::Until { span, .. }
        | Stmt::For { span, .. }
        | Stmt::ResultIs { span, .. }
        | Stmt::Call { span, .. }
        | Stmt::Write { span, .. }
        | Stmt::WriteS { span, .. }
        | Stmt::Newline { span }
        | Stmt::Where { span, .. } => *span,
    }
}

pub fn parse(tokens: Vec<Token>) -> Result<Program, CplError> {
    Parser::new(tokens).parse_program()
}
