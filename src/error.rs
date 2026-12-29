use std::fmt;

/// 1-based source location.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Span {
    pub line: usize,
    pub col: usize,
}

impl fmt::Display for Span {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}:{}", self.line, self.col)
    }
}

/// Unified compiler and runtime error type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CplError {
    Lex { span: Span, msg: String },
    Parse { span: Span, msg: String },
    Semantic { span: Span, msg: String },
    Runtime { msg: String },
}

impl fmt::Display for CplError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            CplError::Lex { span, msg } => write!(f, "{span}: lexical error: {msg}"),
            CplError::Parse { span, msg } => write!(f, "{span}: syntax error: {msg}"),
            CplError::Semantic { span, msg } => write!(f, "{span}: semantic error: {msg}"),
            CplError::Runtime { msg } => write!(f, "runtime error: {msg}"),
        }
    }
}

impl std::error::Error for CplError {}
