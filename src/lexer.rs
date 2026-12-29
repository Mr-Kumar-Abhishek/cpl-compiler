use crate::error::{CplError, Span};
use micro_parser_combinators_rust::{
    mpc_int, mpc_ident, mpc_oneof, mpc_or, mpc_parse, mpc_real, mpc_string, mpc_string_lit,
    MpcParser, MpcResult,
};

/// CPL lexical token kinds.
#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    // Literals & identifiers
    Int(i64),
    Real(f64),
    Str(String),
    Ident(String),

    // Keywords
    Let,
    Where,
    Rec,
    Rt,
    Be,
    Valof,
    Result,
    Is,
    ResultIs,
    If,
    Unless,
    Test,
    Then,
    Or,
    Else,
    While,
    Until,
    Do,
    For,
    Step,
    To,
    True,
    False,
    And,
    Not,
    Mod,
    Write,
    WriteS,
    Newline,

    // Operators & punctuation
    Assign,   // :=
    Arrow,    // ->
    Eq,       // =
    Ne,       // ~= or <>
    Le,       // <=
    Ge,       // >=
    Lt,       // <
    Gt,       // >
    Plus,     // +
    Minus,    // -
    Star,     // *
    Slash,    // /
    LParen,   // (
    RParen,   // )
    Comma,    // ,
    Semi,     // ;
    LBlock,   // § (opening), $(, {
    RBlock,   // § (closing), $), }
    Eof,
}

/// Token with source span.
#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

fn keyword_or_ident(s: &str) -> TokenKind {
    match s {
        "let" => TokenKind::Let,
        "where" => TokenKind::Where,
        "rec" => TokenKind::Rec,
        "rt" => TokenKind::Rt,
        "be" => TokenKind::Be,
        "valof" => TokenKind::Valof,
        "result" => TokenKind::Result,
        "is" => TokenKind::Is,
        "resultis" => TokenKind::ResultIs,
        "if" => TokenKind::If,
        "unless" => TokenKind::Unless,
        "test" => TokenKind::Test,
        "then" => TokenKind::Then,
        "or" => TokenKind::Or,
        "else" => TokenKind::Else,
        "while" => TokenKind::While,
        "until" => TokenKind::Until,
        "do" => TokenKind::Do,
        "for" => TokenKind::For,
        "step" => TokenKind::Step,
        "to" => TokenKind::To,
        "true" => TokenKind::True,
        "false" => TokenKind::False,
        "and" => TokenKind::And,
        "not" => TokenKind::Not,
        "mod" => TokenKind::Mod,
        "Write" => TokenKind::Write,
        "WriteS" => TokenKind::WriteS,
        "Newline" => TokenKind::Newline,
        _ => TokenKind::Ident(s.to_string()),
    }
}

struct MpcLexers {
    real_p: MpcParser,
    int_p: MpcParser,
    str_p: MpcParser,
    ident_p: MpcParser,
    multi_op_p: MpcParser,
    single_op_p: MpcParser,
}

impl MpcLexers {
    fn new() -> Self {
        Self {
            real_p: mpc_real(),
            int_p: mpc_int(),
            str_p: mpc_string_lit(),
            ident_p: mpc_ident(),
            multi_op_p: mpc_or(vec![
                mpc_string(":="),
                mpc_string("->"),
                mpc_string("<="),
                mpc_string(">="),
                mpc_string("~="),
                mpc_string("<>"),
                mpc_string("$("),
                mpc_string("$)"),
            ]),
            single_op_p: mpc_oneof("=<>+-*/(),;{}"),
        }
    }
}

fn try_mpc_prefix(filename: &str, rest: &str, parser: &MpcParser) -> Option<String> {
    match mpc_parse(filename, rest, parser) {
        MpcResult::Ok(val) => val.downcast_ref::<String>().cloned(),
        MpcResult::Err(_) => None,
    }
}

fn unescape_string(raw: &str) -> String {
    let inner = &raw[1..raw.len() - 1];
    let mut out = String::with_capacity(inner.len());
    let mut chars = inner.chars();
    while let Some(c) = chars.next() {
        if c == '\\' {
            match chars.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some('"') => out.push('"'),
                Some('\\') => out.push('\\'),
                Some(other) => {
                    out.push('\\');
                    out.push(other);
                }
                None => out.push('\\'),
            }
        } else {
            out.push(c);
        }
    }
    out
}

/// Tokenize CPL source using `micro-parser-combinators-rust` (`mpc-rs`) parsers.
pub fn lex(source: &str) -> Result<Vec<Token>, CplError> {
    let lexers = MpcLexers::new();
    let mut tokens = Vec::new();
    let mut idx = 0usize;
    let mut line = 1usize;
    let mut col = 1usize;
    let mut section_open = false;

    while idx < source.len() {
        let rest = &source[idx..];
        let ch = rest.chars().next().unwrap();

        // Whitespace
        if ch.is_whitespace() {
            if ch == '\n' {
                line += 1;
                col = 1;
            } else {
                col += 1;
            }
            idx += ch.len_utf8();
            continue;
        }

        // Line comments: || ... or ! ...
        if rest.starts_with("||") || ch == '!' {
            while idx < source.len() {
                let c = source[idx..].chars().next().unwrap();
                if c == '\n' {
                    break;
                }
                idx += c.len_utf8();
            }
            continue;
        }

        let span = Span { line, col };

        // Unicode section sign § (U+00A7) toggles LBlock / RBlock
        if ch == '§' {
            let kind = if section_open {
                section_open = false;
                TokenKind::RBlock
            } else {
                section_open = true;
                TokenKind::LBlock
            };
            tokens.push(Token { kind, span });
            idx += ch.len_utf8();
            col += 1;
            continue;
        }

        // String literal via mpc_string_lit()
        if ch == '"' {
            if let Some(matched) = try_mpc_prefix("<cpl>", rest, &lexers.str_p) {
                let advance_chars = matched.chars().count();
                if matched.contains('\n') {
                    return Err(CplError::Lex {
                        span,
                        msg: "newline inside string literal".to_string(),
                    });
                }
                tokens.push(Token {
                    kind: TokenKind::Str(unescape_string(&matched)),
                    span,
                });
                idx += matched.len();
                col += advance_chars;
                continue;
            }
            return Err(CplError::Lex {
                span,
                msg: "unterminated string literal".to_string(),
            });
        }

        // Numeric literal: try mpc_real() when '.' follows digits, else mpc_int()
        if ch.is_ascii_digit() {
            if let Some(matched) = try_mpc_prefix("<cpl>", rest, &lexers.real_p) {
                if matched.contains('.') || matched.contains('e') || matched.contains('E') {
                    let val = matched.parse::<f64>().map_err(|e| CplError::Lex {
                        span,
                        msg: format!("invalid real literal '{matched}': {e}"),
                    })?;
                    tokens.push(Token {
                        kind: TokenKind::Real(val),
                        span,
                    });
                    idx += matched.len();
                    col += matched.chars().count();
                    continue;
                }
            }
            if let Some(matched) = try_mpc_prefix("<cpl>", rest, &lexers.int_p) {
                let val = matched.parse::<i64>().map_err(|e| CplError::Lex {
                    span,
                    msg: format!("invalid integer literal '{matched}': {e}"),
                })?;
                tokens.push(Token {
                    kind: TokenKind::Int(val),
                    span,
                });
                idx += matched.len();
                col += matched.chars().count();
                continue;
            }
        }

        // Identifier or keyword via mpc_ident()
        if ch.is_ascii_alphabetic() || ch == '_' {
            if let Some(matched) = try_mpc_prefix("<cpl>", rest, &lexers.ident_p) {
                tokens.push(Token {
                    kind: keyword_or_ident(&matched),
                    span,
                });
                idx += matched.len();
                col += matched.chars().count();
                continue;
            }
        }

        // Multi-character operators & block delimiters via mpc_or + mpc_string
        if let Some(matched) = try_mpc_prefix("<cpl>", rest, &lexers.multi_op_p) {
            let kind = match matched.as_str() {
                ":=" => TokenKind::Assign,
                "->" => TokenKind::Arrow,
                "<=" => TokenKind::Le,
                ">=" => TokenKind::Ge,
                "~=" | "<>" => TokenKind::Ne,
                "$(" => TokenKind::LBlock,
                "$)" => TokenKind::RBlock,
                _ => unreachable!(),
            };
            tokens.push(Token { kind, span });
            idx += matched.len();
            col += matched.chars().count();
            continue;
        }

        // Single-character operators & punctuation via mpc_oneof
        if let Some(matched) = try_mpc_prefix("<cpl>", rest, &lexers.single_op_p) {
            let kind = match matched.as_str() {
                "=" => TokenKind::Eq,
                "<" => TokenKind::Lt,
                ">" => TokenKind::Gt,
                "+" => TokenKind::Plus,
                "-" => TokenKind::Minus,
                "*" => TokenKind::Star,
                "/" => TokenKind::Slash,
                "(" => TokenKind::LParen,
                ")" => TokenKind::RParen,
                "," => TokenKind::Comma,
                ";" => TokenKind::Semi,
                "{" => TokenKind::LBlock,
                "}" => TokenKind::RBlock,
                _ => unreachable!(),
            };
            tokens.push(Token { kind, span });
            idx += matched.len();
            col += 1;
            continue;
        }

        return Err(CplError::Lex {
            span,
            msg: format!("unexpected character '{ch}'"),
        });
    }

    tokens.push(Token {
        kind: TokenKind::Eof,
        span: Span { line, col },
    });
    Ok(tokens)
}
