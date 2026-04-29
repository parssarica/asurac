use crate::lexer::{Token, TokenType};
use crate::CodePlace;
use typed_arena::Arena;

#[derive(Debug, PartialEq)]
pub enum Node<'a> {
    Expr(Expr<'a>),
    Stmt(Stmt<'a>),
}

#[derive(Debug, PartialEq)]
pub enum Stmt<'a> {
    ExprStmt(&'a Node<'a>),
    Const {
        name: String,
        value: Option<&'a Node<'a>>,
    },
    Mut {
        name: String,
        value: Option<&'a Node<'a>>,
    },
    While {
        cond: &'a Node<'a>,
        Body: Vec<&'a Node<'a>>,
    },
    For {
        init: &'a Node<'a>,
        cond: &'a Node<'a>,
        increment: &'a Node<'a>,
    },
    Foreach {
        variable: String,
        vartype: String,
        iter: &'a Node<'a>,
    },
}

#[derive(Debug, PartialEq)]
pub enum Expr<'a> {
    Number(i128),
    Ident(String),
    Binary {
        op: TokenType,
        left: Option<&'a Node<'a>>,
        right: Option<&'a Node<'a>>,
    },
    Unary {
        op: TokenType,
        expr: Option<&'a Node<'a>>,
    },
    If {
        condition: &'a Node<'a>,
        then: &'a Node<'a>,
        elsebranch: Option<&'a Node<'a>>,
    },
    Block(Vec<&'a Node<'a>>),
    Call {
        func: &'a Node<'a>,
        args: Vec<&'a Node<'a>>,
    },
}

#[derive(Debug)]
pub enum ParserError {
    UnexpectedToken,
    NoNumberToken,
    InvalidNullDenotation,
    NoToken,
}

fn operator_predence(op: &str) -> u8 {
    match op {
        "?" => 0,
        "+" => 6,
        "-" => 6,
        "*" => 7,
        "/" => 7,
        ".." => 0,
        "!" => 0,
        "=" => 0,
        "==" => 3,
        "!=" => 3,
        "&&" => 1,
        "||" => 1,
        "<" => 4,
        ">" => 4,
        "<=" => 4,
        ">=" => 4,
        "<<" => 5,
        ">>" => 5,
        "&" => 2,
        "|" => 2,
        "~" => 2,
        "(" => 0,
        ")" => 0,
        "**" => 8,
        _ => unreachable!(),
    }
}

pub fn parse(tokens: &Vec<Token>) -> Result<(), Vec<(ParserError, CodePlace)>> {
    Ok(())
}

fn parse_expr_binary<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
    min_bp: u8,
) -> Result<&'a Node<'a>, (ParserError, CodePlace)> {
    let left: &'a Node = arena.alloc(Node::Expr(match tokens[0].toktype {
        TokenType::Number(x) => Expr::Number(x as i128),
        _ => {
            return Err((
                ParserError::UnexpectedToken,
                CodePlace {
                    begincol: None,
                    ..tokens[0].place.clone()
                },
            ))
        }
    }));
    let right: &'a Node;
    let Some(op) = tokens.get(1) else {
        return Ok(left);
    };

    right = parse_expr_binary(arena, &tokens[2..], min_bp)?;

    Ok(arena.alloc(Node::Expr(Expr::Binary {
        op: op.toktype.clone(),
        left: Some(left),
        right: Some(right),
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_expr_binary_test1() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens: Vec<Token> = vec![
            Token {
                toktype: TokenType::Number(12),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("+".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(34),
                place: place.clone(),
            },
        ];

        let output = parse_expr_binary(&arena, &tokens, 0);

        assert!(output.is_ok(), "Function failed for no reason.");
        assert_eq!(
            output.unwrap(),
            arena.alloc(Node::Expr(Expr::Binary {
                op: TokenType::Operator("+".to_string()),
                left: Some(arena.alloc(Node::Expr(Expr::Number(12)))),
                right: Some(arena.alloc(Node::Expr(Expr::Number(34)))),
            }))
        );
    }
}
