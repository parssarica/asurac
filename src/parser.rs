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
        body: &'a Node<'a>,
    },
    For {
        init: Option<&'a Node<'a>>,
        cond: Option<&'a Node<'a>>,
        update: Option<&'a Node<'a>>,
        body: &'a Node<'a>,
    },
    Foreach {
        variable: String,
        vartype: String,
        iter: &'a Node<'a>,
        body: &'a Node<'a>,
    },
    FunctionDefinition {
        name: String,
        arguments: Vec<(String, String)>,
        returntype: Option<String>,
        body: &'a Node<'a>,
    },
}

#[derive(Debug, PartialEq)]
pub enum Expr<'a> {
    Number(u64),
    Ident(String),
    StrLiteral(Vec<u8>),
    Tuple(Vec<&'a Node<'a>>),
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
    NoToken,
    UnclosedParenthesis,
}

fn operator_precedence(op: &str) -> u8 {
    match op {
        "?" | ".." | "!" | "~" | "(" | ")" => 0,
        "=" | "+=" | "-=" | "*=" | "/=" | "&=" | "|=" | "<<=" | ">>=" | "%=" | "~=" | "^=" => 1,
        "||" => 2,
        "&&" => 3,
        "|" => 4,
        "^" => 5,
        "&" => 6,
        "==" | "!=" => 7,
        "<" | ">" | "<=" | ">=" => 8,
        "<<" | ">>" => 9,
        "+" | "-" => 10,
        "*" | "/" => 11,
        "**" => 12,
        "PREFIX" => 13,
        _ => unreachable!(),
    }
}

fn parse_function<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
) -> Result<(&'a Node<'a>, usize), Vec<(ParserError, CodePlace)>> {
    let mut tokprog = 3;
    let funcname = match tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place.clone())])?
        .toktype
    {
        TokenType::Ident(ref s) => s.to_string(),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[1].place.clone(),
            )])
        }
    };
    let mut arguments: Vec<(String, String)> = Vec::new();
    let mut return_type_given = true;

    match tokens
        .get(2)
        .ok_or(vec![(ParserError::NoToken, tokens[1].place.clone())])?
        .toktype
    {
        TokenType::LeftParenthesis => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[2].place.clone(),
            )])
        }
    }

    while !matches!(
        tokens
            .get(tokprog)
            .ok_or(vec![(
                ParserError::UnclosedParenthesis,
                tokens[tokprog - 1].place.clone()
            )])?
            .toktype,
        TokenType::RightParenthesis
    ) {
        let argname = match tokens[tokprog].toktype {
            TokenType::Ident(ref s) => s.to_string(),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog - 1].place.clone(),
                )])
            }
        };

        match tokens
            .get(tokprog + 1)
            .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place.clone())])?
            .toktype
        {
            TokenType::Semicolon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog + 1].place.clone(),
                )])
            }
        }

        let argtype = match tokens
            .get(tokprog + 2)
            .ok_or(vec![(
                ParserError::NoToken,
                tokens[tokprog + 1].place.clone(),
            )])?
            .toktype
        {
            TokenType::Ident(ref s) => s.to_string(),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog + 2].place.clone(),
                )])
            }
        };

        arguments.push((argname, argtype));
        tokprog += 3;
    }

    match tokens
        .get(tokprog + 1)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place.clone())])?
        .toktype
    {
        TokenType::Arrow => (),
        _ => {
            tokprog -= 1;
            return_type_given = false;
        }
    }

    let returntype = match tokens
        .get(tokprog + 2)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog + 1].place.clone(),
        )])?
        .toktype
    {
        TokenType::Ident(ref s) => Some(s.to_string()),
        _ if !return_type_given => {
            tokprog -= 1;
            None
        }
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog + 2].place.clone(),
            )])
        }
    };

    let (body, tokprog2) = match tokens
        .get(tokprog + 3)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog + 2].place.clone(),
        )])?
        .toktype
    {
        TokenType::LeftCurlyBracket => {
            tokprog += 3;
            parse_stmt_group(
                arena,
                tokens
                    .get(tokprog..)
                    .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place.clone())])?,
            )?
        }
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog].place.clone(),
            )])
        }
    };

    tokprog += tokprog2;

    let finalast = arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
        name: funcname,
        arguments: arguments,
        returntype: returntype,
        body: body,
    }));

    Ok((finalast, tokprog))
}

fn parse_variable<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
) -> Result<(&'a Node<'a>, usize), Vec<(ParserError, CodePlace)>> {
    let is_mutable = match tokens[0].toktype {
        TokenType::Keyword(ref s) if s == "mut" => true,
        _ => false,
    };
    let mut val_provided = false;

    let varname = match (tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place.clone())])?)
    .toktype
    {
        TokenType::Ident(ref s) => s.to_string(),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[1].place.clone(),
            )])
        }
    };

    match (tokens
        .get(2)
        .ok_or(vec![(ParserError::NoToken, tokens[1].place.clone())])?)
    .toktype
    {
        TokenType::Colon => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[2].place.clone(),
            )])
        }
    }

    let vartype = match (tokens
        .get(3)
        .ok_or(vec![(ParserError::NoToken, tokens[2].place.clone())])?)
    .toktype
    {
        TokenType::Ident(ref s) => s.to_string(),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[3].place.clone(),
            )])
        }
    };

    match (tokens
        .get(4)
        .ok_or(vec![(ParserError::NoToken, tokens[3].place.clone())])?)
    .toktype
    {
        TokenType::Operator(ref s) if s == "=" => val_provided = true,
        TokenType::Semicolon => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[4].place.clone(),
            )])
        }
    }

    let mut val: Option<&'a Node> = None;
    let mut tok_prog = 5;

    if val_provided {
        let expr = parse_expr(
            arena,
            tokens
                .get(5..)
                .ok_or(vec![(ParserError::NoToken, tokens[2].place.clone())])?,
            0,
        )?;
        tok_prog += expr.1;
        val = Some(expr.0);

        match tokens
            .get(tok_prog)
            .ok_or(vec![(
                ParserError::NoToken,
                tokens[tok_prog - 1].place.clone(),
            )])?
            .toktype
        {
            TokenType::Semicolon => tok_prog += 1,
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tok_prog].place.clone(),
                )])
            }
        }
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

fn parse_while<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
) -> Result<(&'a Node<'a>, usize), Vec<(ParserError, CodePlace)>> {
    match tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place.clone())])?
        .toktype
    {
        TokenType::LeftParenthesis => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[1].place.clone(),
            )])
        }
    }

    let output = parse_expr(
        arena,
        tokens
            .get(1..)
            .ok_or(vec![(ParserError::NoToken, tokens[1].place.clone())])?,
        0,
    )?;
    let mut tokprog = output.1 + 1;

    match tokens
        .get(tokprog)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog - 1].place.clone(),
        )])?
        .toktype
    {
        TokenType::LeftCurlyBracket => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog].place.clone(),
            )])
        }
    }

    let (body, tokprog_body) = parse_stmt_group(arena, &tokens[tokprog..])?;

    tokprog += tokprog_body;

    Ok((
        arena.alloc(Node::Stmt(Stmt::While {
            cond: output.0,
            body: body,
        })),
        tokprog,
    ))
}

fn parse_for<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
) -> Result<(&'a Node<'a>, usize), Vec<(ParserError, CodePlace)>> {
    match tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place.clone())])?
        .toktype
    {
        TokenType::LeftParenthesis => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[1].place.clone(),
            )])?
        }
    }

    let (init, mut tokprog_init): (Option<&'a Node>, usize) = match tokens
        .get(2)
        .ok_or(vec![(ParserError::NoToken, tokens[1].place.clone())])?
        .toktype
    {
        TokenType::Semicolon => (None, 3),
        TokenType::Keyword(ref x) if x == "const" || x == "mut" => {
            let expr = parse_variable(arena, &tokens[2..])?;
            (Some(expr.0), expr.1)
        }
        _ => {
            let expr = parse_expr(arena, &tokens[2..], 0)?;
            (Some(expr.0), expr.1)
        }
    };

    if init.is_some() {
        match tokens
            .get(tokprog_init + 2)
            .ok_or(vec![(
                ParserError::NoToken,
                tokens[tokprog_init + 1].place.clone(),
            )])?
            .toktype
        {
            TokenType::Semicolon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog_init + 2].place.clone(),
                )])?
            }
        }
        tokprog_init += 3;
    }

    let (cond, mut tokprog_cond): (Option<&'a Node>, usize) = match tokens
        .get(tokprog_init)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog_init - 1].place.clone(),
        )])?
        .toktype
    {
        TokenType::Semicolon => (None, 1),
        _ => {
            let expr = parse_expr(arena, &tokens[tokprog_init..], 0)?;
            (Some(expr.0), expr.1)
        }
    };

    if cond.is_some() {
        match tokens
            .get(tokprog_init + tokprog_cond)
            .ok_or(vec![(
                ParserError::NoToken,
                tokens[tokprog_init + tokprog_cond - 1].place.clone(),
            )])?
            .toktype
        {
            TokenType::Semicolon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog_init + tokprog_cond].place.clone(),
                )])?
            }
        }

        tokprog_cond += 1;
    }

    let (update, mut tokprog_update): (Option<&'a Node>, usize) = match tokens
        .get(tokprog_init + tokprog_cond)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog_init + tokprog_cond - 1].place.clone(),
        )])?
        .toktype
    {
        TokenType::Semicolon => (None, 1),
        _ => {
            let expr = parse_expr(arena, &tokens[tokprog_init + tokprog_cond..], 0)?;
            (Some(expr.0), expr.1)
        }
    };

    if update.is_some() {
        match tokens
            .get(tokprog_init + tokprog_cond + tokprog_update)
            .ok_or(vec![(
                ParserError::NoToken,
                tokens[tokprog_init + tokprog_cond + tokprog_update - 1]
                    .place
                    .clone(),
            )])?
            .toktype
        {
            TokenType::Semicolon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog_init + tokprog_cond + tokprog_update]
                        .place
                        .clone(),
                )])?
            }
        }

        tokprog_update += 1;
    }

    match tokens
        .get(tokprog_init + tokprog_cond + tokprog_update)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog_init + tokprog_cond + tokprog_update - 1]
                .place
                .clone(),
        )])?
        .toktype
    {
        TokenType::RightParenthesis => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog_init + tokprog_cond + tokprog_update]
                    .place
                    .clone(),
            )])
        }
    }

    let (body, tokprog_body) = match tokens
        .get(tokprog_init + tokprog_cond + tokprog_update + 1)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog_init + tokprog_cond + tokprog_update]
                .place
                .clone(),
        )])?
        .toktype
    {
        TokenType::LeftCurlyBracket => parse_expr(
            arena,
            &tokens[tokprog_init + tokprog_cond + tokprog_update + 1..],
            0,
        )?,
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog_init + tokprog_cond + tokprog_update + 1]
                    .place
                    .clone(),
            )])
        }
    };

    Ok((
        arena.alloc(Node::Stmt(Stmt::For {
            init: init,
            cond: cond,
            update: update,
            body: body,
        })),
        tokprog_init + tokprog_cond + tokprog_update + tokprog_body,
    ))
}

fn parse_foreach<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
) -> Result<(&'a Node<'a>, usize), Vec<(ParserError, CodePlace)>> {
    match tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place.clone())])?
        .toktype
    {
        TokenType::LeftParenthesis => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[1].place.clone(),
            )])
        }
    }

    let var = match tokens
        .get(2)
        .ok_or(vec![(ParserError::NoToken, tokens[1].place.clone())])?
        .toktype
    {
        TokenType::Ident(ref s) => s.to_string(),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[2].place.clone(),
            )])
        }
    };

    match tokens
        .get(3)
        .ok_or(vec![(ParserError::NoToken, tokens[2].place.clone())])?
        .toktype
    {
        TokenType::Colon => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[3].place.clone(),
            )])
        }
    }

    let vartype = match tokens
        .get(4)
        .ok_or(vec![(ParserError::NoToken, tokens[3].place.clone())])?
        .toktype
    {
        TokenType::Ident(ref s) => s.to_string(),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[4].place.clone(),
            )])
        }
    };

    match tokens
        .get(5)
        .ok_or(vec![(ParserError::NoToken, tokens[4].place.clone())])?
        .toktype
    {
        TokenType::Keyword(ref s) if s == "in" => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[5].place.clone(),
            )])
        }
    }

    let (iter, tokprog_iter) = parse_expr(
        arena,
        tokens
            .get(6..)
            .ok_or(vec![(ParserError::NoToken, tokens[5].place.clone())])?,
        0,
    )?;

    match tokens
        .get(tokprog_iter + 6)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog_iter + 5].place.clone(),
        )])?
        .toktype
    {
        TokenType::RightParenthesis => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[6].place.clone(),
            )])
        }
    }

    let (expr, tokprog) = match tokens
        .get(tokprog_iter + 7)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog_iter + 6].place.clone(),
        )])?
        .toktype
    {
        TokenType::LeftCurlyBracket => parse_expr(arena, &tokens[tokprog_iter + 7..], 0)?,
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog_iter + 7].place.clone(),
            )])
        }
    };

    let finalast = arena.alloc(Node::Stmt(Stmt::Foreach {
        variable: var,
        vartype: vartype,
        iter: iter,
        body: expr,
    }));

    Ok((finalast, tokprog + tokprog_iter + 7))
}

fn parse_stmt_group<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
) -> Result<(&'a Node<'a>, usize), Vec<(ParserError, CodePlace)>> {
    parse_expr_block(
        arena,
        tokens
            .get(1..)
            .ok_or(vec![(ParserError::NoToken, tokens[0].place.clone())])?,
    )
}

fn parse_stmt<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
) -> Result<(Vec<&'a Node<'a>>, usize), Vec<(ParserError, CodePlace)>> {
    let mut asts: Vec<&'a Node> = Vec::new();
    let mut i = 0;

    while let Some(tok) = tokens.get(i) {
        let (n, tok_prog) = match tok.toktype {
            TokenType::Keyword(ref s) if s == "const" || s == "mut" => {
                parse_variable(arena, &tokens[i..])?
            }
            TokenType::Keyword(ref s) if s == "fn" => parse_function(arena, &tokens[i..])?,
            TokenType::Keyword(ref s) if s == "while" => parse_while(arena, &tokens[i..])?,
            TokenType::Keyword(ref s) if s == "for" => parse_for(arena, &tokens[i..])?,
            TokenType::Keyword(ref s) if s == "foreach" => parse_foreach(arena, &tokens[i..])?,
            TokenType::LeftCurlyBracket => {
                let (output, tokprog) = parse_stmt_group(arena, &tokens[i..])?;
                let e = arena.alloc(Node::Stmt(Stmt::ExprStmt(output)));
                (&*e, tokprog)
            }
            TokenType::RightCurlyBracket => break,
            _ => {
                let (expr, tokprog) = parse_expr(&arena, &tokens[i..], 0)?;
                let e = arena.alloc(Node::Stmt(Stmt::ExprStmt(expr)));
                match tokens
                    .get(tokprog)
                    .ok_or(vec![(
                        ParserError::NoToken,
                        tokens[tokprog - 1].place.clone(),
                    )])?
                    .toktype
                {
                    TokenType::Semicolon => (),
                    _ => {
                        return Err(vec![(
                            ParserError::UnexpectedToken,
                            tokens[tokprog].place.clone(),
                        )])
                    }
                }
                (&*e, tokprog + 1)
            }
        };

        asts.push(n);
        i += tok_prog;
    }

    Ok((asts, i))
}

pub fn parse<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &Vec<Token>,
) -> Result<Vec<&'a Node<'a>>, Vec<(ParserError, CodePlace)>> {
    Ok(parse_stmt(arena, tokens)?.0)
}

fn is_nud(s: &str) -> bool {
    s == "-" || s == "("
}

fn is_right_associative(s: &str) -> bool {
    s == "**"
        || s == "="
        || s == "+="
        || s == "-="
        || s == "*="
        || s == "/="
        || s == "&="
        || s == "|="
        || s == "<<="
        || s == ">>="
        || s == "%="
        || s == "~="
        || s == "^="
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
        || s == "="
        || s == "+="
        || s == "-="
        || s == "*="
        || s == "/="
        || s == "&="
        || s == "|="
        || s == "<<="
        || s == ">>="
        || s == "%="
        || s == "~="
        || s == "^="
}

fn parse_expr_block<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
) -> Result<(&'a Node<'a>, usize), Vec<(ParserError, CodePlace)>> {
    let (group, tok_prog) = parse_stmt(arena, tokens)?;

    match tokens
        .get(tok_prog)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tok_prog - (if tok_prog == 0 { 0 } else { 1 })]
                .place
                .clone(),
        )])?
        .toktype
    {
        TokenType::RightCurlyBracket => (),
        _ => return Err(vec![(ParserError::NoToken, tokens[tok_prog].place.clone())]),
    }

    Ok((arena.alloc(Node::Expr(Expr::Block(group))), tok_prog + 1))
}

fn parse_expr_group<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
) -> Result<(&'a Node<'a>, usize), Vec<(ParserError, CodePlace)>> {
    let (mut output, mut tok_prog) = parse_expr(arena, tokens, 0)?;
    let tok_str = tokens[tok_prog].get_str();
    let mut tuple_items = Vec::new();

    if tok_str == "," {
        tuple_items.push(output);
        tok_prog += 1;
        while tokens
            .get(tok_prog)
            .ok_or(vec![(
                ParserError::NoToken,
                tokens[tok_prog - 1].place.clone(),
            )])?
            .get_str()
            != ")"
        {
            // let Some(range) = tokens.get(tok_prog..) else {
            //     tok_prog += 1;
            //     continue;
            // };
            let (exproutput, tok_prog2) = parse_expr(arena, &tokens[tok_prog..], 0)?;
            tok_prog += tok_prog2;
            if let Some(x) = tokens.get(tok_prog) {
                if x.toktype == TokenType::Comma {
                    tok_prog += 1;
                }
            } else {
                return Err(vec![(
                    ParserError::NoToken,
                    tokens[tok_prog - 1].place.clone(),
                )]);
            }

            tuple_items.push(exproutput);
        }

        output = arena.alloc(Node::Expr(Expr::Tuple(tuple_items)));
    } else if tok_str != ")" {
        return Err(vec![(
            ParserError::UnexpectedToken,
            tokens[tok_prog].place.clone(),
        )]);
    }

    Ok((output, tok_prog + 1))
}

fn parse_expr<'a>(
    arena: &'a Arena<Node<'a>>,
    tokens: &[Token],
    min_bp: u8,
) -> Result<(&'a Node<'a>, usize), Vec<(ParserError, CodePlace)>> {
    let mut i = 1;
    let mut left: &'a Node<'a> = match tokens[0].toktype {
        TokenType::Number(x) => arena.alloc(Node::Expr(Expr::Number(x))),
        TokenType::Ident(ref x) => arena.alloc(Node::Expr(Expr::Ident(x.to_string()))),
        TokenType::StrLiteral(ref x) => arena.alloc(Node::Expr(Expr::StrLiteral(x.to_vec()))),
        TokenType::Operator(ref x) if is_nud(x) => arena.alloc(Node::Expr(Expr::Unary {
            op: tokens[0].toktype.clone(),
            expr: {
                let (expr, tokprog) = parse_expr(
                    arena,
                    tokens
                        .get(1..)
                        .ok_or(vec![(ParserError::NoToken, tokens[0].place.clone())])?,
                    operator_precedence("PREFIX"),
                )?;
                i += tokprog;

                expr
            },
        })),
        TokenType::LeftParenthesis => {
            let (l, tok_prog) = parse_expr_group(arena, &tokens[1..])?;
            i += tok_prog;

            l
        }
        TokenType::LeftCurlyBracket => {
            let (l, tok_prog) = parse_expr_block(arena, &tokens[1..])?;
            i += tok_prog;

            l
        }
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[0].place.clone(),
            )])
        }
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
                toktype: TokenType::LeftParenthesis,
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
                toktype: TokenType::RightParenthesis,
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
                toktype: TokenType::LeftParenthesis,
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
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("*".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParenthesis,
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
                toktype: TokenType::RightParenthesis,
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
    fn parse_expr_test9() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens: Vec<Token> = vec![
            Token {
                toktype: TokenType::LeftParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(1),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Comma,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(2),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Comma,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(3),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
        ];

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Tuple(vec![
                arena.alloc(Node::Expr(Expr::Number(1))),
                arena.alloc(Node::Expr(Expr::Number(2))),
                arena.alloc(Node::Expr(Expr::Number(3)))
            ])))
        );
    }

    #[test]
    fn parse_expr_test10() {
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
                toktype: TokenType::LeftParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(1),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("+".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(2),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
        ];

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Unary {
                op: TokenType::Operator("-".to_string()),
                expr: arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("+".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Number(1))),
                    right: arena.alloc(Node::Expr(Expr::Number(2))),
                })),
            })),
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

    #[test]
    fn parse_group_test1() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens: Vec<Token> = vec![
            Token {
                toktype: TokenType::LeftCurlyBracket,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("x".to_string()),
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
            Token {
                toktype: TokenType::RightCurlyBracket,
                place: place.clone(),
            },
        ];

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![
                arena.alloc(Node::Stmt(Stmt::ExprStmt(arena.alloc(Node::Expr(
                    Expr::Block(vec![arena.alloc(Node::Stmt(Stmt::ExprStmt(arena.alloc(
                        Node::Expr(Expr::Binary {
                            op: TokenType::Operator("=".to_string()),
                            left: arena.alloc(Node::Expr(Expr::Ident("x".to_string()))),
                            right: arena.alloc(Node::Expr(Expr::Number(314))),
                        })
                    ))))])
                )))))
            ]
        );
    }

    #[test]
    fn parse_function_test1() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens = vec![
            Token {
                toktype: TokenType::Keyword("fn".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("main".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftCurlyBracket,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightCurlyBracket,
                place: place.clone(),
            },
        ];

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main".to_string(),
                arguments: Vec::<(String, String)>::new(),
                returntype: None,
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new())))
            }))]
        );
    }

    #[test]
    fn parse_function_test2() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens = vec![
            Token {
                toktype: TokenType::Keyword("fn".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("main".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Arrow,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("i32".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftCurlyBracket,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightCurlyBracket,
                place: place.clone(),
            },
        ];

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main".to_string(),
                arguments: Vec::<(String, String)>::new(),
                returntype: Some("i32".to_string()),
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new())))
            }))]
        );
    }

    #[test]
    fn parse_function_test3() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens = vec![
            Token {
                toktype: TokenType::Keyword("fn".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("main".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("x".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("i32".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftCurlyBracket,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightCurlyBracket,
                place: place.clone(),
            },
        ];

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main".to_string(),
                arguments: vec![("x".to_string(), "i32".to_string())],
                returntype: None,
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            }))]
        );
    }

    #[test]
    fn parse_function_test4() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens = vec![
            Token {
                toktype: TokenType::Keyword("fn".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("main".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("x".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("i32".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Arrow,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("i32".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftCurlyBracket,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightCurlyBracket,
                place: place.clone(),
            },
        ];

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main".to_string(),
                arguments: vec![("x".to_string(), "i32".to_string())],
                returntype: Some("i32".to_string()),
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            }))]
        );
    }

    #[test]
    fn parse_while_test1() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens = vec![
            Token {
                toktype: TokenType::Keyword("while".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("x".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("<".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(10),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftCurlyBracket,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightCurlyBracket,
                place: place.clone(),
            },
        ];

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::While {
                cond: arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("<".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Ident("x".to_string()))),
                    right: arena.alloc(Node::Expr(Expr::Number(10))),
                })),
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            }))]
        );
    }

    #[test]
    fn parse_for_test1() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens = vec![
            Token {
                toktype: TokenType::Keyword("for".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("i".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("=".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(0),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("i".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("<".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(10),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("i".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("+=".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(1),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftCurlyBracket,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightCurlyBracket,
                place: place.clone(),
            },
        ];

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::For {
                init: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("=".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Ident("i".to_string()))),
                    right: arena.alloc(Node::Expr(Expr::Number(0))),
                }))),
                cond: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("<".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Ident("i".to_string()))),
                    right: arena.alloc(Node::Expr(Expr::Number(10))),
                }))),
                update: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("+=".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Ident("i".to_string()))),
                    right: arena.alloc(Node::Expr(Expr::Number(1))),
                }))),
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            }))]
        );
    }

    #[test]
    fn parse_for_test2() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens = vec![
            Token {
                toktype: TokenType::Keyword("for".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftCurlyBracket,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightCurlyBracket,
                place: place.clone(),
            },
        ];

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::For {
                init: None,
                cond: None,
                update: None,
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            }))]
        );
    }

    #[test]
    fn parse_for_test3() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens = vec![
            Token {
                toktype: TokenType::Keyword("for".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("i".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("=".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(0),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("i".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("+=".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(1),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftCurlyBracket,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightCurlyBracket,
                place: place.clone(),
            },
        ];

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::For {
                init: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("=".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Ident("i".to_string()))),
                    right: arena.alloc(Node::Expr(Expr::Number(0))),
                }))),
                cond: None,
                update: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("+=".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Ident("i".to_string()))),
                    right: arena.alloc(Node::Expr(Expr::Number(1))),
                }))),
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            }))]
        );
    }

    #[test]
    fn parse_for_test4() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens = vec![
            Token {
                toktype: TokenType::Keyword("for".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("i".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Operator("<".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Number(10),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Semicolon,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftCurlyBracket,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightCurlyBracket,
                place: place.clone(),
            },
        ];

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::For {
                init: None,
                cond: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: TokenType::Operator("<".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Ident("i".to_string()))),
                    right: arena.alloc(Node::Expr(Expr::Number(10))),
                }))),
                update: None,
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            }))]
        );
    }

    #[test]
    fn parse_foreach_test() {
        let place = CodePlace {
            beginline: 0,
            begincol: None,
            endline: None,
            endcol: None,
        };
        let arena = Arena::new();

        let tokens = vec![
            Token {
                toktype: TokenType::Keyword("foreach".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("n".to_string()),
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
                toktype: TokenType::Keyword("in".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::Ident("numbers".to_string()),
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightParenthesis,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::LeftCurlyBracket,
                place: place.clone(),
            },
            Token {
                toktype: TokenType::RightCurlyBracket,
                place: place.clone(),
            },
        ];

        let output = parse_foreach(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Stmt(Stmt::Foreach {
                variable: "n".to_string(),
                vartype: "i32".to_string(),
                iter: arena.alloc(Node::Expr(Expr::Ident("numbers".to_string()))),
                body: arena.alloc(Node::Expr(Expr::Block(vec![]))),
            }))
        );
    }
}
