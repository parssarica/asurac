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
        vartype: String,
        value: Option<&'a Node<'a>>,
    },
    Mut {
        name: String,
        vartype: String,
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

fn parse_variable<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
) -> Result<(&'a Node<'a>, usize), (ParserError, CodePlace)> {
    let is_mutable = match tokens[0].toktype {
        TokenType::Keyword(ref s) if s == "mut" => true,
        _ => false,
    };
    let mut val_provided = false;

    let varname = match (tokens
        .get(1)
        .ok_or((ParserError::NoToken, tokens[0].place.clone()))?)
    .toktype
    {
        TokenType::Ident(ref s) => s.to_string(),
        _ => return Err((ParserError::UnexpectedToken, tokens[1].place.clone())),
    };

    match (tokens
        .get(2)
        .ok_or((ParserError::NoToken, tokens[1].place.clone()))?)
    .toktype
    {
        TokenType::Colon => (),
        _ => return Err((ParserError::UnexpectedToken, tokens[2].place.clone())),
    }

    let vartype = match (tokens
        .get(3)
        .ok_or((ParserError::NoToken, tokens[2].place.clone()))?)
    .toktype
    {
        TokenType::Ident(ref s) => s.to_string(),
        _ => return Err((ParserError::UnexpectedToken, tokens[3].place.clone())),
    };

    match (tokens
        .get(4)
        .ok_or((ParserError::NoToken, tokens[3].place.clone()))?)
    .toktype
    {
        TokenType::Operator(ref s) if s == "=" => val_provided = true,
        TokenType::Semicolon => (),
        _ => return Err((ParserError::UnexpectedToken, tokens[4].place.clone())),
    }

    let mut val: Option<&'a Node> = None;
    let mut tok_prog = 5;

    if val_provided {
        let expr = parse_expr(
            arena,
            tokens
                .get(5..)
                .ok_or((ParserError::NoToken, tokens[2].place.clone()))?,
            0,
        )?;
        tok_prog += expr.1;
        val = Some(expr.0);
    }

    let final_ast = if is_mutable {
        arena.alloc(Node::Stmt(Stmt::Mut {
            name: varname,
            vartype: vartype,
            value: val,
        }))
    } else {
        arena.alloc(Node::Stmt(Stmt::Const {
            name: varname,
            vartype: vartype,
            value: val,
        }))
    };

    Ok((final_ast, tok_prog))
}

pub fn parse<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &Vec<Token>,
) -> Result<Vec<&'a Node<'a>>, Vec<(ParserError, CodePlace)>> {
    let mut asts: Vec<&'a Node> = Vec::new();
    let mut i = 0;

    while let Some(tok) = tokens.get(i) {
        let (n, tok_prog) = match tok.toktype {
            TokenType::Keyword(ref s) if s == "const" || s == "mut" => {
                parse_variable(&arena, &tokens[i..]).map_err(|x| vec![x])?
            }
            // TokenType::Keyword(ref s) if s == "while" => parse_while_loop(&tokens[i..])?,
            // TokenType::Keyword(ref s) if s == "for" => parse_for_loop(&tokens[i..])?,
            // TokenType::Keyword(ref s) if s == "foreach" => parse_foreach_loop(&tokens[i..])?,
            _ => parse_expr(&arena, &tokens[i..], 0).map_err(|x| vec![x])?,
        };

        asts.push(n);
        i += tok_prog;
    }

    Ok(asts)
}

fn is_nud(s: &str) -> bool {
    s == "-" || s == "("
}

fn is_right_associative(s: &str) -> bool {
    s == "**"
}

fn is_infix(s: &str) -> bool {
    s == "+"
        || s == "-"
        || s == "*"
        || s == "/"
        || s == "**"
        || s == "=="
        || s == "!="
        || s == "&&"
        || s == "||"
        || s == "<"
        || s == ">"
        || s == "<="
        || s == ">="
        || s == "<<"
        || s == ">>"
        || s == "&"
        || s == "|"
        || s == "~"
        || s == "**"
        || s == "^"
        || s == "%"
}

fn parse_expr_group<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
) -> Result<(&'a Node<'a>, usize), (ParserError, CodePlace)> {
    let (output, tok_prog) = parse_expr(arena, tokens, 0)?;

    if tokens[tok_prog].get_str() != ")" {
        return Err((ParserError::UnexpectedToken, tokens[tok_prog].place.clone()));
    }

    Ok((output, tok_prog + 1))
}

fn parse_expr<'a>(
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
        if !is_infix(&tok_str) {
            break;
        }

        let prec = operator_precedence(&tok_str);

        if prec <= min_bp {
            break;
        }

        i += 1;

        let (right, tok_prog) = parse_expr(
            arena,
            &tokens[i..],
            if is_right_associative(&tok_str) {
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
    fn parse_expr_test1() {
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

        let output = parse_expr(&arena, &tokens, 0);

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
    fn parse_expr_test2() {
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

        let output = parse_expr(&arena, &tokens, 0);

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
    fn parse_expr_test3() {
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

        let output = parse_expr(&arena, &tokens, 0);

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
    fn parse_expr_test4() {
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

        let output = parse_expr(&arena, &tokens, 0);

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
    fn parse_expr_test5() {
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

        let output = parse_expr(&arena, &tokens, 0);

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
    fn parse_expr_test6() {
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

        let output = parse_expr(&arena, &tokens, 0);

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
    fn parse_expr_test7() {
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

        let output = parse_expr(&arena, &tokens, 0);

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

    #[test]
    fn parse_expr_test8() {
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
                toktype: TokenType::Operator("*".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(3),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("+".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(4),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("/".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(2),
                place: place.clone(),
            },
        ];

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: TokenType::Operator("+".to_string()),
                left: arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("*".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Number(2))),
                    right: arena.alloc(Node::Expr(Expr::Number(3))),
                })),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("/".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Number(4))),
                    right: arena.alloc(Node::Expr(Expr::Number(2))),
                }))
            }))
        );
    }

    #[test]
    fn parse_variable_test1() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens: Vec<Token> = vec![
            Token {
                toktype: TokenType::Keyword("const".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("x".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Colon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("i32".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("=".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(314),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
        ];

        let output = parse_variable(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Stmt(Stmt::Const {
                name: "x".to_string(),
                vartype: "i32".to_string(),
                value: Some(arena.alloc(Node::Expr(Expr::Number(314)))),
            }))
        );
    }
}
