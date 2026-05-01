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
        value: &'a Node<'a>,
    },
    Mut {
        name: String,
        value: Option<&'a Node<'a>>,
    },
    While {
        cond: &'a Node<'a>,
        body: Vec<&'a Node<'a>>,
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
    Number(u64),
    Ident(String),
    Binary {
        op: TokenType,
        left: &'a Node<'a>,
        right: &'a Node<'a>,
    },
    Unary {
        op: TokenType,
        expr: &'a Node<'a>,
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
    NoToken,
}

fn operator_precedence(op: &str) -> u8 {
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

pub fn parse(_tokens: &Vec<Token>) -> Result<(), Vec<(ParserError, CodePlace)>> {
    Ok(())
}

fn is_nud(s: &str) -> bool {
    s == "-" || s == "("
}

fn is_right_associative(s: &str) -> bool {
    s == "**"
}

fn parse_expr_group<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
) -> Result<(&'a Node<'a>, usize), (ParserError, CodePlace)> {
    let (output, tok_prog) = parse_expr_binary(arena, tokens, 0)?;

    if tokens[tok_prog].get_str() != ")" {
        return Err((ParserError::UnexpectedToken, tokens[tok_prog].place.clone()));
    }

    Ok((output, tok_prog + 1))
}

fn parse_expr_binary<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
    min_bp: u8,
) -> Result<(&'a Node<'a>, usize), (ParserError, CodePlace)> {
    let mut i = 1;
    let mut left: &'a Node<'a> = match tokens[0].toktype {
        TokenType::Number(x) => arena.alloc(Node::Expr(Expr::Number(x))),
        TokenType::Operator(ref x) if is_nud(x) => arena.alloc(Node::Expr(Expr::Unary {
            op: tokens[0].toktype.clone(),
            expr: match tokens.get(1) {
                Some(x) => match x.toktype {
                    TokenType::Number(n) => {
                        i += 1;
                        arena.alloc(Node::Expr(Expr::Number(n)))
                    }
                    _ => return Err((ParserError::NoNumberToken, tokens[1].place.clone())),
                },
                None => return Err((ParserError::NoToken, tokens[0].place.clone())),
            },
        })),

        TokenType::LeftParanthesis => {
            let (l, tok_prog) = parse_expr_group(arena, &tokens[1..])?;
            i += tok_prog;

            l
        }
        _ => return Err((ParserError::UnexpectedToken, tokens[0].place.clone())),
    };

    while let Some(tok) = tokens.get(i) {
        let tok_str = tok.get_str();
        if tok_str == ")" {
            break;
        }

        let prec = operator_precedence(tok_str);

        if prec <= min_bp {
            break;
        }

        i += 1;

        let (right, tok_prog) = parse_expr_binary(
            arena,
            &tokens[i..],
            if is_right_associative(tok_str) {
                prec - 1
            } else {
                prec
            },
        )?;

        left = arena.alloc(Node::Expr(Expr::Binary {
            op: tok.toktype.clone(),
            left: left,
            right: right,
        }));

        i += tok_prog;
    }

    Ok((left, i))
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

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: TokenType::Operator("+".to_string()),
                left: arena.alloc(Node::Expr(Expr::Number(12))),
                right: arena.alloc(Node::Expr(Expr::Number(34))),
            }))
        );
    }

    #[test]
    fn parse_expr_binary_test2() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens: Vec<Token> = vec![
            Token {
                toktype: TokenType::Operator("-".to_string()),
                place: place.clone(),
            },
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

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: TokenType::Operator("+".to_string()),
                left: arena.alloc(Node::Expr(Expr::Unary {
                    op: TokenType::Operator("-".to_string()),
                    expr: arena.alloc(Node::Expr(Expr::Number(12)))
                })),
                right: arena.alloc(Node::Expr(Expr::Number(34))),
            }))
        );
    }

    #[test]
    fn parse_expr_binary_test3() {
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
                toktype: TokenType::Operator("-".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(34),
                place: place.clone(),
            },
        ];

        let output = parse_expr_binary(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: TokenType::Operator("+".to_string()),
                left: arena.alloc(Node::Expr(Expr::Number(12))),
                right: arena.alloc(Node::Expr(Expr::Unary {
                    op: TokenType::Operator("-".to_string()),
                    expr: arena.alloc(Node::Expr(Expr::Number(34)))
                })),
            }))
        );
    }

    #[test]
    fn parse_expr_binary_test4() {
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
            Token {
                toktype: TokenType::Operator("*".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(56),
                place: place.clone(),
            },
        ];

        let output = parse_expr_binary(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: TokenType::Operator("+".to_string()),
                left: arena.alloc(Node::Expr(Expr::Number(12))),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("*".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Number(34))),
                    right: arena.alloc(Node::Expr(Expr::Number(56))),
                })),
            }))
        );
    }

    #[test]
    fn parse_expr_binary_test5() {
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
                toktype: TokenType::Operator("*".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParanthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(34),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("+".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(56),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParanthesis,
                place: place.clone(),
            },
        ];

        let output = parse_expr_binary(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: TokenType::Operator("*".to_string()),
                left: arena.alloc(Node::Expr(Expr::Number(12))),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("+".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Number(34))),
                    right: arena.alloc(Node::Expr(Expr::Number(56))),
                })),
            }))
        );
    }

    #[test]
    fn parse_expr_binary_test6() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens: Vec<Token> = vec![
            Token {
                toktype: TokenType::LeftParanthesis,
                place: place.clone(),
            },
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
            Token {
                toktype: TokenType::RightParanthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("*".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParanthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(56),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("+".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(78),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParanthesis,
                place: place.clone(),
            },
        ];

        let output = parse_expr_binary(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: TokenType::Operator("*".to_string()),
                left: arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("+".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Number(12))),
                    right: arena.alloc(Node::Expr(Expr::Number(34))),
                })),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("+".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Number(56))),
                    right: arena.alloc(Node::Expr(Expr::Number(78))),
                })),
            }))
        );
    }

    #[test]
    fn parse_expr_binary_test7() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens: Vec<Token> = vec![
            Token {
                toktype: TokenType::Number(2),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("**".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(3),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("**".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(4),
                place: place.clone(),
            },
        ];

        let output = parse_expr_binary(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: TokenType::Operator("**".to_string()),
                left: arena.alloc(Node::Expr(Expr::Number(2))),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("**".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Number(3))),
                    right: arena.alloc(Node::Expr(Expr::Number(4))),
                }))
            }))
        );
    }
}
