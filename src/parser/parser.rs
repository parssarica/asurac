use crate::common::Either;
use crate::lexer::lexer::{Token, TokenType};
use crate::CodePlace;
use std::borrow::Cow;
use typed_arena::Arena;

#[derive(Debug, PartialEq)]
pub enum Node<'a, 'src> {
    Expr(Expr<'a, 'src>),
    Stmt(Stmt<'a, 'src>),
}

#[derive(Debug, PartialEq)]
pub enum Stmt<'a, 'src> {
    ExprStmt(&'a Node<'a, 'src>),
    Const {
        name: &'src str,
        vartype: Type<'a, 'src>,
        value: Option<&'a Node<'a, 'src>>,
        ispublic: bool,
    },
    Mut {
        name: &'src str,
        vartype: Type<'a, 'src>,
        value: Option<&'a Node<'a, 'src>>,
        ispublic: bool,
    },
    While {
        cond: &'a Node<'a, 'src>,
        body: &'a Node<'a, 'src>,
    },
    For {
        init: Option<&'a Node<'a, 'src>>,
        cond: Option<&'a Node<'a, 'src>>,
        update: Option<&'a Node<'a, 'src>>,
        body: &'a Node<'a, 'src>,
    },
    Foreach {
        variable: &'src str,
        vartype: &'src str,
        iter: &'a Node<'a, 'src>,
        body: &'a Node<'a, 'src>,
    },
    FunctionDefinition {
        name: &'src str,
        arguments: Vec<(&'src str, Type<'a, 'src>)>,
        returntype: Option<Type<'a, 'src>>,
        body: &'a Node<'a, 'src>,
        ispublic: bool,
    },
    Struct {
        name: &'src str,
        fields: Vec<(&'src str, Type<'a, 'src>, bool)>,
        ispublic: bool,
    },
    Defer(&'a Node<'a, 'src>),
    Free(&'a Node<'a, 'src>),
    Yield(&'a Node<'a, 'src>),
}

#[derive(Debug, PartialEq)]
pub enum Expr<'a, 'src> {
    Number(u64),
    Ident(&'src str),
    StrLiteral(Cow<'src, [u8]>),
    Tuple(Vec<&'a Node<'a, 'src>>),
    Binary {
        op: Cow<'src, str>,
        left: &'a Node<'a, 'src>,
        right: &'a Node<'a, 'src>,
    },
    Unary {
        op: Cow<'src, str>,
        expr: &'a Node<'a, 'src>,
    },
    If {
        condition: &'a Node<'a, 'src>,
        then: &'a Node<'a, 'src>,
        elsebranch: Option<&'a Node<'a, 'src>>,
    },
    Block(Vec<&'a Node<'a, 'src>>),
    Call {
        func: &'a Node<'a, 'src>,
        args: Vec<&'a Node<'a, 'src>>,
    },
    New {
        islocal: bool,
        ty: Either<Type<'a, 'src>, &'a Node<'a, 'src>>,
    },
    StructObj {
        ty: Type<'a, 'src>,
        fields: Vec<(&'src str, &'a Node<'a, 'src>)>,
    },
    Member {
        obj: &'a Node<'a, 'src>,
        field: &'src str,
        dereferencing: bool,
    },
    IncrementPrefix(&'a Node<'a, 'src>),
    IncrementPostfix(&'a Node<'a, 'src>),
    DecrementPrefix(&'a Node<'a, 'src>),
    DecrementPostfix(&'a Node<'a, 'src>),
    Array(Vec<&'a Node<'a, 'src>>),
    Move(&'a Node<'a, 'src>),
    Index {
        obj: &'a Node<'a, 'src>,
        index: &'a Node<'a, 'src>,
    },
    Dereference(&'a Node<'a, 'src>),
    Attempt {
        value: &'a Node<'a, 'src>,
        valuename: Option<&'src str>,
        valueexpr: &'a Node<'a, 'src>,
        isnull: bool,
        failname: Option<&'src str>,
        nullfailexpr: &'a Node<'a, 'src>,
    },
    Default(&'a Node<'a, 'src>),
    Return(&'a Node<'a, 'src>),
    Panic(&'a Node<'a, 'src>),
    Match {
        value: &'a Node<'a, 'src>,
        matches: Vec<(MatchType<'a, 'src>, &'a Node<'a, 'src>)>,
    },
}

#[derive(Debug, PartialEq)]
pub enum Type<'a, 'src> {
    Normal(&'src str),
    Generic {
        genericname: &'src str,
        generictype: Vec<Box<Type<'a, 'src>>>,
    },
    Tuple(Vec<Box<Type<'a, 'src>>>),
    Array {
        size: Option<&'a Node<'a, 'src>>,
        arrtype: Box<Type<'a, 'src>>,
    },
    Slice {
        slicetype: Box<Type<'a, 'src>>,
    },
    Pointer(Box<Type<'a, 'src>>),
    Module {
        modtype: Box<Type<'a, 'src>>,
        modfield: &'src str,
    },
    Optional(Box<Type<'a, 'src>>),
    Unit,
}

#[derive(Debug)]
pub enum ParserError {
    UnexpectedToken,
    NoToken,
    UnclosedParenthesis,
    UnclosedCurlyBracket,
    UnclosedSquareBracket,
    UnexpectedField,
    FieldUsedAgain,
    MissingField,
}

#[derive(Debug, PartialEq)]
pub enum MatchType<'a, 'src> {
    SingleMatch(&'a Node<'a, 'src>),
    MultipleMatch(Vec<&'a Node<'a, 'src>>),
    RangeMatch {
        begin: Option<&'a Node<'a, 'src>>,
        end: Option<&'a Node<'a, 'src>>,
        inclusive: bool,
    },
    AnyMatch,
}

fn operator_precedence(op: &str) -> u8 {
    match op {
        "?" | ".." | "!" | "~" | "(" | ")" => 0,
        "=" | "+=" | "-=" | "*=" | "/=" | "&=" | "|=" | "<<=" | ">>=" | "%=" | "~=" | "^=" => 1,
        "or" => 2,
        "||" => 3,
        "&&" => 4,
        "|" => 5,
        "^" => 6,
        "&" => 7,
        "==" | "!=" => 8,
        "<" | ">" | "<=" | ">=" => 9,
        "<<" | ">>" => 10,
        "+" | "-" => 11,
        "*" | "/" => 12,
        "**" => 13,
        "PREFIX" => 14,
        "POSTFIX" => 15,
        _ => unreachable!(),
    }
}

fn parse_type<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(Type<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut parsedtype: Option<Type<'a, 'src>> = None;
    let mut tokprog = 1;
    let name: Option<&'src str> = match tokens[0].toktype {
        TokenType::Ident(s) => Some(s),
        TokenType::LeftParenthesis => {
            let mut types: Vec<Box<Type<'a, 'src>>> = Vec::new();
            while tokens
                .get(tokprog)
                .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
                .toktype
                != TokenType::RightParenthesis
            {
                let (ty, ty_tokprog) = parse_type(arena, &tokens[tokprog..])?;
                tokprog += ty_tokprog;
                types.push(Box::new(ty));
                match tokens
                    .get(tokprog)
                    .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
                    .toktype
                {
                    TokenType::Comma => (),
                    TokenType::RightParenthesis => break,
                    _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
                }
                tokprog += 1;
            }
            parsedtype = Some(if types.len() == 0 {
                Type::Unit
            } else {
                Type::Tuple(types)
            });

            tokprog += 1;

            None
        }
        TokenType::LeftSquareBracket => {
            let (arrsize, sztokprog, isslice) = match tokens
                .get(tokprog)
                .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
                .toktype
            {
                TokenType::Underscore => (None, 1, false),
                TokenType::Colon => (None, 1, true),
                _ => {
                    let (expr, exprtokprog) = parse_expr(arena, &tokens[tokprog..], 0)?;
                    (Some(expr), exprtokprog, false)
                }
            };
            tokprog += sztokprog;
            match tokens
                .get(tokprog)
                .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
                .toktype
            {
                TokenType::RightSquareBracket => (),
                _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
            }
            tokprog += 1;
            let (arrtype, tytokprog) = parse_type(
                arena,
                tokens
                    .get(tokprog..)
                    .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?,
            )?;
            tokprog += tytokprog;
            parsedtype = Some(if isslice {
                Type::Slice {
                    slicetype: Box::new(arrtype),
                }
            } else {
                Type::Array {
                    size: arrsize,
                    arrtype: Box::new(arrtype),
                }
            });

            None
        }
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[0].place)]),
    };
    let mut generictype: Option<Vec<Box<Type<'a, 'src>>>> = None;

    if tokens.get(tokprog).is_some() {
        match tokens[tokprog].toktype {
            TokenType::Operator(s) if s == "<" => {
                let mut generictypes = Vec::new();
                let mut i = tokprog + 1;
                while tokens
                    .get(i)
                    .ok_or(vec![(ParserError::NoToken, tokens[i - 1].place)])?
                    .toktype
                    != TokenType::Operator(">")
                {
                    let generictypeprog = {
                        let (gtypename, gtypeprog) = parse_type(
                            arena,
                            tokens
                                .get(i..)
                                .ok_or(vec![(ParserError::NoToken, tokens[i - 1].place)])?,
                        )?;
                        generictypes.push(Box::new(gtypename));
                        gtypeprog
                    };
                    match tokens
                        .get(i + generictypeprog)
                        .ok_or(vec![(
                            ParserError::NoToken,
                            tokens[i + generictypeprog - 1].place,
                        )])?
                        .toktype
                    {
                        TokenType::Operator(x) if x == ">" => (),
                        TokenType::Comma => i += 1,
                        _ => {
                            return Err(vec![(
                                ParserError::UnexpectedToken,
                                tokens[i + generictypeprog].place,
                            )])
                        }
                    }

                    i += generictypeprog;
                }
                generictype = Some(generictypes);
                tokprog = i + 1;
            }
            _ => (),
        }
    }

    parsedtype = Some({
        let mut parsedcur = match name {
            Some(x) => match generictype {
                Some(s) => Type::Generic {
                    genericname: x,
                    generictype: s,
                },
                None => Type::Normal(x),
            },
            None => parsedtype.unwrap(),
        };

        let tokprog_init = tokprog;

        while let Some(tok) = tokens.get(tokprog) {
            match tok.toktype {
                TokenType::Operator(s) if s == "*" => {
                    parsedcur = Type::Pointer(Box::new(parsedcur))
                }
                TokenType::Operator(s) if s == "?" => {
                    parsedcur = Type::Optional(Box::new(parsedcur))
                }
                TokenType::Dot => {
                    parsedcur = Type::Module {
                        modtype: Box::new(parsedcur),
                        modfield: match tokens
                            .get(tokprog + 1)
                            .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place)])?
                            .toktype
                        {
                            TokenType::Ident(s) => s,
                            _ => {
                                return Err(vec![(
                                    ParserError::UnexpectedToken,
                                    tokens[tokprog + 1].place,
                                )])
                            }
                        },
                    };
                    tokprog += 1;
                }
                _ => {
                    tokprog -= 1;
                    break;
                }
            }
            tokprog += 1;
        }

        if tokprog_init < tokens.len() {
            tokprog += 1;
        }

        parsedcur
    });

    Ok((parsedtype.unwrap(), tokprog))
}

fn parse_function<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
    ispublic: bool,
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut tokprog = 3;
    let funcname = match tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?
        .toktype
    {
        TokenType::Ident(s) => s,
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[1].place)]),
    };
    let mut arguments: Vec<(&'src str, Type)> = Vec::new();
    let mut return_type_given = true;

    match tokens
        .get(2)
        .ok_or(vec![(ParserError::NoToken, tokens[1].place)])?
        .toktype
    {
        TokenType::LeftParenthesis => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[2].place)]),
    }

    while !matches!(
        tokens
            .get(tokprog)
            .ok_or(vec![(
                ParserError::UnclosedParenthesis,
                tokens[tokprog - 1].place
            )])?
            .toktype,
        TokenType::RightParenthesis
    ) {
        let argname = match tokens[tokprog].toktype {
            TokenType::Ident(s) => s,
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog - 1].place,
                )])
            }
        };

        match tokens
            .get(tokprog + 1)
            .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place)])?
            .toktype
        {
            TokenType::Colon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog - 1].place,
                )])
            }
        }

        let (argtype, typetokprog) = parse_type(
            arena,
            tokens
                .get(tokprog + 2..)
                .ok_or(vec![(ParserError::NoToken, tokens[tokprog + 1].place)])?,
        )?;

        arguments.push((argname, argtype));
        tokprog += typetokprog + 2;
    }

    match tokens
        .get(tokprog + 1)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place)])?
        .toktype
    {
        TokenType::Arrow => (),
        _ => {
            tokprog -= 2;
            return_type_given = false;
        }
    }

    let (returntype, returntypetokprog) = if return_type_given {
        {
            let (returntype, rttokprog) = parse_type(
                arena,
                tokens
                    .get(tokprog + 2..)
                    .ok_or(vec![(ParserError::NoToken, tokens[tokprog + 1].place)])?,
            )?;
            (Some(returntype), rttokprog)
        }
    } else {
        (None, 1)
    };
    tokprog += returntypetokprog - 1;

    let (body, tokprog2) = match tokens
        .get(tokprog + 3)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog + 2].place)])?
        .toktype
    {
        TokenType::LeftCurlyBracket => {
            tokprog += 3;
            parse_stmt_group(
                arena,
                tokens
                    .get(tokprog..)
                    .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place)])?,
            )?
        }
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
    };

    tokprog += tokprog2;

    match tokens
        .get(tokprog)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
        .toktype
    {
        TokenType::RightCurlyBracket => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog + 4].place,
            )])
        }
    }

    let finalast = arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
        name: funcname,
        arguments: arguments,
        returntype: returntype,
        body: body,
        ispublic: ispublic,
    }));

    Ok((finalast, tokprog + 1))
}

fn parse_variable<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
    ispublic: bool,
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let is_mutable = match tokens[0].toktype {
        TokenType::Keyword(s) if s == "mut" => true,
        _ => false,
    };
    let mut val_provided = false;

    let varname = match (tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?)
    .toktype
    {
        TokenType::Ident(ref s) => s,
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[1].place)]),
    };

    match (tokens
        .get(2)
        .ok_or(vec![(ParserError::NoToken, tokens[1].place)])?)
    .toktype
    {
        TokenType::Colon => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[2].place)]),
    }

    let (vartype, tokprog_vartype) = parse_type(
        arena,
        tokens
            .get(3..)
            .ok_or(vec![(ParserError::NoToken, tokens[2].place)])?,
    )?;

    match (tokens
        .get(tokprog_vartype + 3)
        .ok_or(vec![(ParserError::NoToken, tokens[3].place)])?)
    .toktype
    {
        TokenType::Operator(s) if s == "=" => val_provided = true,
        TokenType::Semicolon => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[4].place)]),
    }

    let mut val: Option<&'a Node> = None;
    let mut tok_prog = tokprog_vartype + 4;

    if val_provided {
        let expr = parse_expr(
            arena,
            tokens
                .get(tok_prog..)
                .ok_or(vec![(ParserError::NoToken, tokens[tok_prog - 1].place)])?,
            0,
        )?;
        tok_prog += expr.1;
        val = Some(expr.0);

        match tokens
            .get(tok_prog)
            .ok_or(vec![(ParserError::NoToken, tokens[tok_prog - 1].place)])?
            .toktype
        {
            TokenType::Semicolon => tok_prog += 1,
            _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tok_prog].place)]),
        }
    }

    let final_ast = if is_mutable {
        arena.alloc(Node::Stmt(Stmt::Mut {
            name: varname,
            vartype: vartype,
            value: val,
            ispublic: ispublic,
        }))
    } else {
        arena.alloc(Node::Stmt(Stmt::Const {
            name: varname,
            vartype: vartype,
            value: val,
            ispublic: ispublic,
        }))
    };

    Ok((final_ast, tok_prog))
}

fn parse_while<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    match tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?
        .toktype
    {
        TokenType::LeftParenthesis => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[1].place)]),
    }

    let output = parse_expr(
        arena,
        tokens
            .get(1..)
            .ok_or(vec![(ParserError::NoToken, tokens[1].place)])?,
        0,
    )?;
    let mut tokprog = output.1 + 1;

    match tokens
        .get(tokprog)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
        .toktype
    {
        TokenType::LeftCurlyBracket => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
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

fn parse_for<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    match tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?
        .toktype
    {
        TokenType::LeftParenthesis => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[1].place)])?,
    }

    let (init, mut tokprog_init): (Option<&'a Node>, usize) = match tokens
        .get(2)
        .ok_or(vec![(ParserError::NoToken, tokens[1].place)])?
        .toktype
    {
        TokenType::Semicolon => (None, 3),
        TokenType::Keyword(x) if x == "const" || x == "mut" => {
            let expr = parse_variable(arena, &tokens[2..], false)?;
            (Some(expr.0), expr.1 - 1)
        }
        _ => {
            let expr = parse_expr(arena, &tokens[2..], 0)?;
            (Some(expr.0), expr.1)
        }
    };

    if init.is_some() {
        match tokens
            .get(tokprog_init + 2)
            .ok_or(vec![(ParserError::NoToken, tokens[tokprog_init + 1].place)])?
            .toktype
        {
            TokenType::Semicolon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog_init + 2].place,
                )])?
            }
        }
        tokprog_init += 3;
    }

    let (cond, mut tokprog_cond): (Option<&'a Node>, usize) = match tokens
        .get(tokprog_init)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog_init - 1].place)])?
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
                tokens[tokprog_init + tokprog_cond - 1].place,
            )])?
            .toktype
        {
            TokenType::Semicolon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog_init + tokprog_cond].place,
                )])?
            }
        }

        tokprog_cond += 1;
    }

    let (update, mut tokprog_update): (Option<&'a Node>, usize) = match tokens
        .get(tokprog_init + tokprog_cond)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog_init + tokprog_cond - 1].place,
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
                tokens[tokprog_init + tokprog_cond + tokprog_update - 1].place,
            )])?
            .toktype
        {
            TokenType::Semicolon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog_init + tokprog_cond + tokprog_update].place,
                )])?
            }
        }

        tokprog_update += 1;
    }

    match tokens
        .get(tokprog_init + tokprog_cond + tokprog_update)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog_init + tokprog_cond + tokprog_update - 1].place,
        )])?
        .toktype
    {
        TokenType::RightParenthesis => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog_init + tokprog_cond + tokprog_update].place,
            )])
        }
    }

    let (body, tokprog_body) = match tokens
        .get(tokprog_init + tokprog_cond + tokprog_update + 1)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog_init + tokprog_cond + tokprog_update].place,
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
                tokens[tokprog_init + tokprog_cond + tokprog_update + 1].place,
            )])
        }
    };

    match tokens
        .get(tokprog_init + tokprog_cond + tokprog_update + tokprog_body)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tokprog_init + tokprog_cond + tokprog_update + tokprog_body - 1].place,
        )])?
        .toktype
    {
        TokenType::RightCurlyBracket => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog_init + tokprog_cond + tokprog_update + tokprog_body].place,
            )])
        }
    }

    Ok((
        arena.alloc(Node::Stmt(Stmt::For {
            init: init,
            cond: cond,
            update: update,
            body: body,
        })),
        tokprog_init + tokprog_cond + tokprog_update + tokprog_body + 1,
    ))
}

fn parse_foreach<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    match tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?
        .toktype
    {
        TokenType::LeftParenthesis => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[1].place)]),
    }

    let var = match tokens
        .get(2)
        .ok_or(vec![(ParserError::NoToken, tokens[1].place)])?
        .toktype
    {
        TokenType::Ident(s) => s,
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[2].place)]),
    };

    match tokens
        .get(3)
        .ok_or(vec![(ParserError::NoToken, tokens[2].place)])?
        .toktype
    {
        TokenType::Colon => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[3].place)]),
    }

    let vartype = match tokens
        .get(4)
        .ok_or(vec![(ParserError::NoToken, tokens[3].place)])?
        .toktype
    {
        TokenType::Ident(s) => s,
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[4].place)]),
    };

    match tokens
        .get(5)
        .ok_or(vec![(ParserError::NoToken, tokens[4].place)])?
        .toktype
    {
        TokenType::Keyword(s) if s == "in" => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[5].place)]),
    }

    let (iter, tokprog_iter) = parse_expr(
        arena,
        tokens
            .get(6..)
            .ok_or(vec![(ParserError::NoToken, tokens[5].place)])?,
        0,
    )?;

    match tokens
        .get(tokprog_iter + 6)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog_iter + 5].place)])?
        .toktype
    {
        TokenType::RightParenthesis => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[6].place)]),
    }

    let (expr, tokprog) = match tokens
        .get(tokprog_iter + 7)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog_iter + 6].place)])?
        .toktype
    {
        TokenType::LeftCurlyBracket => parse_expr(arena, &tokens[tokprog_iter + 7..], 0)?,
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog_iter + 7].place,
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

fn parse_struct<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
    ispublic: bool,
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut tokprog = 3;
    let structname = match tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?
        .toktype
    {
        TokenType::Ident(s) => s,
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[1].place)]),
    };
    let mut fields: Vec<(&'src str, Type, bool)> = Vec::new();

    match tokens
        .get(2)
        .ok_or(vec![(ParserError::NoToken, tokens[1].place)])?
        .toktype
    {
        TokenType::LeftCurlyBracket => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[2].place)]),
    }

    while tokens
        .get(tokprog)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
        .toktype
        != TokenType::RightCurlyBracket
    {
        let fieldname;
        let mut is_public = false;
        match tokens
            .get(tokprog)
            .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
            .toktype
        {
            TokenType::Keyword(s) if s == "pub" => {
                is_public = true;
                tokprog += 1;
                match tokens
                    .get(tokprog)
                    .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
                    .toktype
                {
                    TokenType::Ident(s) => fieldname = s,
                    _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
                }
            }
            TokenType::Ident(s) => fieldname = s,
            _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
        }

        match tokens
            .get(tokprog + 1)
            .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place)])?
            .toktype
        {
            TokenType::Colon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog + 1].place,
                )])
            }
        }
        let (fieldtype, typetokprog) = parse_type(
            arena,
            tokens
                .get(tokprog + 2..)
                .ok_or(vec![(ParserError::NoToken, tokens[tokprog + 1].place)])?,
        )?;

        tokprog += typetokprog;

        match tokens
            .get(tokprog + 2)
            .ok_or(vec![(ParserError::NoToken, tokens[tokprog + 2].place)])?
            .toktype
        {
            TokenType::Semicolon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog + 3].place,
                )])
            }
        }
        tokprog += 3;
        fields.push((fieldname, fieldtype, is_public));
    }

    tokprog += 1;

    Ok((
        arena.alloc(Node::Stmt(Stmt::Struct {
            name: structname,
            fields: fields,
            ispublic: ispublic,
        })),
        tokprog,
    ))
}

fn parse_return<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let expr = parse_expr(
        arena,
        tokens
            .get(1..)
            .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?,
        0,
    )?;
    Ok((arena.alloc(Node::Expr(Expr::Return(expr.0))), expr.1))
}

fn parse_defer<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let (expr, mut exprtokprog) = parse_expr(
        arena,
        tokens
            .get(1..)
            .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?,
        0,
    )?;
    match tokens[1].toktype {
        TokenType::LeftCurlyBracket => (),
        _ => match tokens[exprtokprog + 1].toktype {
            TokenType::Semicolon => exprtokprog += 1,
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[exprtokprog + 1].place,
                )])
            }
        },
    }
    Ok((arena.alloc(Node::Stmt(Stmt::Defer(expr))), exprtokprog + 1))
}

fn parse_free<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let (expr, mut exprtokprog) = parse_expr(
        arena,
        tokens
            .get(1..)
            .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?,
        0,
    )?;
    match tokens[exprtokprog + 1].toktype {
        TokenType::Semicolon => exprtokprog += 1,
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[exprtokprog + 1].place,
            )])
        }
    }

    Ok((arena.alloc(Node::Stmt(Stmt::Free(expr))), exprtokprog + 1))
}

fn parse_yield<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let (expr, mut exprtokprog) = parse_expr(
        arena,
        tokens
            .get(1..)
            .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?,
        0,
    )?;
    match tokens[exprtokprog + 1].toktype {
        TokenType::Semicolon => exprtokprog += 1,
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[exprtokprog + 1].place,
            )])
        }
    }

    Ok((arena.alloc(Node::Stmt(Stmt::Yield(expr))), exprtokprog + 1))
}

fn parse_stmt_group<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    parse_expr_block(
        arena,
        tokens
            .get(1..)
            .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?,
    )
}

fn parse_stmt<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(Vec<&'a Node<'a, 'src>>, usize), Vec<(ParserError, CodePlace)>> {
    let mut asts: Vec<&'a Node> = Vec::new();
    let mut i = 0;
    let mut ispublic = false;

    'stmtloop: while let Some(tok) = tokens.get(i) {
        let (n, tok_prog) = match tok.toktype {
            TokenType::Keyword(s) if s == "pub" => {
                ispublic = true;
                i += 1;
                continue 'stmtloop;
            }
            TokenType::Keyword(s) if s == "const" || s == "mut" => {
                let stmt = parse_variable(arena, &tokens[i..], ispublic)?;
                ispublic = false;
                stmt
            }
            TokenType::Keyword(s) if s == "fn" => {
                let stmt = parse_function(arena, &tokens[i..], ispublic)?;
                ispublic = false;
                stmt
            }
            TokenType::Keyword(s) if s == "while" => parse_while(arena, &tokens[i..])?,
            TokenType::Keyword(s) if s == "for" => parse_for(arena, &tokens[i..])?,
            TokenType::Keyword(s) if s == "foreach" => parse_foreach(arena, &tokens[i..])?,
            TokenType::Keyword(s) if s == "struct" => {
                let stmt = parse_struct(arena, &tokens[i..], ispublic)?;
                ispublic = false;
                stmt
            }
            TokenType::Keyword(s) if s == "defer" => parse_defer(arena, &tokens[i..])?,
            TokenType::Keyword(s) if s == "free" => parse_free(arena, &tokens[i..])?,
            TokenType::Keyword(s) if s == "yield" => parse_yield(arena, &tokens[i..])?,
            TokenType::LeftCurlyBracket => {
                let (output, tokprog) = parse_stmt_group(arena, &tokens[i..])?;
                let e = arena.alloc(Node::Stmt(Stmt::ExprStmt(output)));
                (&*e, tokprog)
            }
            TokenType::RightCurlyBracket => break,
            _ => {
                let (expr, tokprog) = parse_expr(&arena, &tokens[i..], 0)?;
                let e = arena.alloc(Node::Stmt(Stmt::ExprStmt(expr)));
                if expr_require_semicolon(expr) {
                    match tokens
                        .get(tokprog + i)
                        .ok_or(vec![(ParserError::NoToken, tokens[tokprog + i - 1].place)])?
                        .toktype
                    {
                        TokenType::Semicolon => (),
                        _ => {
                            return Err(vec![(
                                ParserError::UnexpectedToken,
                                tokens[tokprog + i].place,
                            )])
                        }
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

pub fn parse<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &Vec<Token<'src>>,
) -> Result<Vec<&'a Node<'a, 'src>>, Vec<(ParserError, CodePlace)>> {
    Ok(parse_stmt(arena, tokens)?.0)
}

fn is_nud(s: &str) -> bool {
    s == "-" || s == "!" || s == "~"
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
        || s == "or"
}

fn is_postfix(s: &str) -> bool {
    s == "." || s == "(" || s == "[" || s == "->" || s == "++" || s == "--"
}

fn expr_require_semicolon<'a, 'src>(s: &'a Node<'a, 'src>) -> bool {
    match s {
        Node::Expr(Expr::If { .. }) | Node::Expr(Expr::Block(_)) => false,
        _ => true,
    }
}

fn parse_function_call<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
    fnc: &'a Node<'a, 'src>,
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut tok_prog = 1;
    let mut arguments: Vec<&'a Node<'a, 'src>> = Vec::new();
    while tokens
        .get(tok_prog)
        .ok_or(vec![(ParserError::NoToken, tokens[tok_prog - 1].place)])?
        .toktype
        != TokenType::RightParenthesis
    {
        let (expr, tok_prog2) = parse_expr(
            arena,
            tokens
                .get(tok_prog..)
                .ok_or(vec![(ParserError::NoToken, tokens[tok_prog].place)])?,
            0,
        )?;
        match tokens
            .get(tok_prog + tok_prog2)
            .ok_or(vec![(
                ParserError::NoToken,
                tokens[tok_prog + tok_prog2 - 1].place,
            )])?
            .toktype
        {
            TokenType::Comma => (),
            TokenType::RightParenthesis => tok_prog -= 1,
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tok_prog + tok_prog2].place,
                )]);
            }
        }

        arguments.push(expr);
        tok_prog += tok_prog2 + 1;
    }
    tok_prog += 1;

    Ok((
        arena.alloc(Node::Expr(Expr::Call {
            func: fnc,
            args: arguments,
        })),
        tok_prog - 1,
    ))
}

fn parse_expr_block<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let (group, tok_prog) = parse_stmt(arena, tokens)?;

    match tokens
        .get(tok_prog)
        .ok_or(vec![(
            ParserError::NoToken,
            tokens[tok_prog - (if tok_prog == 0 { 0 } else { 1 })].place,
        )])?
        .toktype
    {
        TokenType::RightCurlyBracket => (),
        _ => return Err(vec![(ParserError::NoToken, tokens[tok_prog].place)]),
    }

    Ok((arena.alloc(Node::Expr(Expr::Block(group))), tok_prog + 1))
}

fn parse_expr_group<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let (mut output, mut tok_prog) = parse_expr(arena, tokens, 0)?;
    let tok_str = tokens[tok_prog].get_str();
    let mut tuple_items = Vec::new();

    if tok_str == "," {
        tuple_items.push(output);
        tok_prog += 1;
        while tokens
            .get(tok_prog)
            .ok_or(vec![(ParserError::NoToken, tokens[tok_prog - 1].place)])?
            .get_str()
            != ")"
        {
            let (exproutput, tok_prog2) = parse_expr(arena, &tokens[tok_prog..], 0)?;
            tok_prog += tok_prog2;
            if let Some(x) = tokens.get(tok_prog) {
                if x.toktype == TokenType::Comma {
                    tok_prog += 1;
                }
            } else {
                return Err(vec![(ParserError::NoToken, tokens[tok_prog - 1].place)]);
            }

            tuple_items.push(exproutput);
        }

        output = arena.alloc(Node::Expr(Expr::Tuple(tuple_items)));
    } else if tok_str != ")" {
        return Err(vec![(ParserError::UnexpectedToken, tokens[tok_prog].place)]);
    }

    Ok((output, tok_prog + 1))
}

fn parse_if_expr<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    match tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?
        .toktype
    {
        TokenType::LeftParenthesis => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[1].place)]),
    }

    let (cond, mut tokprog) = parse_expr(
        arena,
        tokens
            .get(2..)
            .ok_or(vec![(ParserError::NoToken, tokens[1].place)])?,
        0,
    )?;
    tokprog += 2;
    match tokens
        .get(tokprog)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
        .toktype
    {
        TokenType::RightParenthesis => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
    }

    let (body, tokprog_body) = match tokens
        .get(tokprog + 1)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
        .toktype
    {
        TokenType::LeftCurlyBracket => parse_expr(arena, &tokens[tokprog + 1..], 0)?,
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog + 1].place,
            )])
        }
    };

    let (elsebranch, tokprog_else) = if tokens.get(tokprog + tokprog_body + 1).is_none() {
        (None, 0)
    } else {
        match tokens[tokprog + tokprog_body + 1].toktype {
            TokenType::Keyword(s) if s == "else" => {
                match tokens
                    .get(tokprog + tokprog_body + 2)
                    .ok_or(vec![(
                        ParserError::NoToken,
                        tokens[tokprog + tokprog_body + 1].place,
                    )])?
                    .toktype
                {
                    TokenType::LeftCurlyBracket => {
                        let (expr, tokprog_else) =
                            parse_expr(arena, &tokens[tokprog + tokprog_body + 2..], 0)?;
                        (Some(expr), tokprog_else)
                    }
                    TokenType::Keyword(s) if s == "if" => {
                        let (expr, tokprog_else) =
                            parse_expr(arena, &tokens[tokprog + tokprog_body + 2..], 0)?;
                        (Some(expr), tokprog_else)
                    }
                    _ => {
                        return Err(vec![(
                            ParserError::UnexpectedToken,
                            tokens[tokprog + tokprog_body + 2].place,
                        )])
                    }
                }
            }
            _ => (None, 0),
        }
    };

    Ok((
        arena.alloc(Node::Expr(Expr::If {
            condition: cond,
            then: body,
            elsebranch: elsebranch,
        })),
        tokprog + tokprog_body + tokprog_else - 1,
    ))
}

fn parse_struct_obj<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let (ty, tytokprog) = match tokens[0].toktype {
        TokenType::Ident(_) => parse_type(arena, tokens)?,
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[0].place)]),
    };

    match tokens
        .get(tytokprog)
        .ok_or(vec![(ParserError::NoToken, tokens[tytokprog - 1].place)])?
        .toktype
    {
        TokenType::LeftCurlyBracket => (),
        _ => return Err(vec![(ParserError::NoToken, tokens[tytokprog].place)]),
    }

    let mut tokprog = tytokprog + 1;
    let mut endedcorrectly = false;
    let mut fields = Vec::new();
    while let Some(tok) = tokens.get(tokprog) {
        if tok.toktype == TokenType::RightCurlyBracket {
            endedcorrectly = true;
            break;
        }
        let fieldname = match tok.toktype {
            TokenType::Ident(s) => s,
            _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
        };
        match tokens
            .get(tokprog + 1)
            .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place)])?
            .toktype
        {
            TokenType::Colon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog + 1].place,
                )])
            }
        }
        let fieldnode = {
            let (fnode, tytokprog) = parse_expr(
                arena,
                tokens
                    .get(tokprog + 2..)
                    .ok_or(vec![(ParserError::NoToken, tokens[tokprog + 1].place)])?,
                0,
            )?;
            tokprog += tytokprog;
            fnode
        };
        match tokens
            .get(tokprog + 2)
            .ok_or(vec![(ParserError::NoToken, tokens[tokprog + 1].place)])?
            .toktype
        {
            TokenType::Comma => (),
            TokenType::RightCurlyBracket => tokprog -= 1,
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog + 3].place,
                )])
            }
        }

        fields.push((fieldname, fieldnode));
        tokprog += 3;
    }

    if !endedcorrectly {
        return Err(vec![(
            ParserError::UnclosedCurlyBracket,
            tokens[tokprog].place,
        )]);
    }

    Ok((
        arena.alloc(Node::Expr(Expr::StructObj {
            ty: ty,
            fields: fields,
        })),
        tokprog + 1,
    ))
}

fn parse_attempt<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    match tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?
        .toktype
    {
        TokenType::LeftParenthesis => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[1].place)]),
    }

    let mut tokprog = 2;
    let (name, nameprog) = parse_expr(
        arena,
        tokens
            .get(2..)
            .ok_or(vec![(ParserError::NoToken, tokens[1].place)])?,
        0,
    )?;
    tokprog += nameprog;

    match tokens
        .get(tokprog)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
        .toktype
    {
        TokenType::RightParenthesis => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
    }

    match tokens
        .get(tokprog + 1)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place)])?
        .toktype
    {
        TokenType::LeftCurlyBracket => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog + 1].place,
            )])
        }
    }

    let mut valuename: Option<&'src str> = None;
    let mut valueexpr: Option<&'a Node<'a, 'src>> = None;
    let mut isnull: Option<bool> = None;
    let mut failname: Option<&'src str> = None;
    let mut nullfailexpr: Option<&'a Node<'a, 'src>> = None;

    tokprog += 2;

    while tokens
        .get(tokprog)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
        .toktype
        != TokenType::RightCurlyBracket
    {
        match tokens[tokprog].toktype {
            TokenType::Ident(s) => {
                match s {
                    "value" | "fail" => {
                        match tokens
                            .get(tokprog + 1)
                            .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place)])?
                            .toktype
                        {
                            TokenType::LeftParenthesis => (),
                            _ => {
                                return Err(vec![(
                                    ParserError::UnexpectedToken,
                                    tokens[tokprog + 1].place,
                                )])
                            }
                        }

                        match tokens
                            .get(tokprog + 2)
                            .ok_or(vec![(ParserError::NoToken, tokens[tokprog + 1].place)])?
                            .toktype
                        {
                            TokenType::Ident(n) => {
                                if s == "value" {
                                    if valuename.is_some() {
                                        return Err(vec![(
                                            ParserError::FieldUsedAgain,
                                            tokens[tokprog].place,
                                        )]);
                                    }
                                    valuename = Some(n);
                                } else {
                                    if isnull.is_some() {
                                        return Err(vec![(
                                            ParserError::FieldUsedAgain,
                                            tokens[tokprog].place,
                                        )]);
                                    }
                                    isnull = Some(false);
                                    if failname.is_some() {
                                        return Err(vec![(
                                            ParserError::FieldUsedAgain,
                                            tokens[tokprog].place,
                                        )]);
                                    }
                                    failname = Some(n);
                                }
                            }
                            TokenType::Underscore => (),
                            _ => {
                                return Err(vec![(
                                    ParserError::UnexpectedToken,
                                    tokens[tokprog + 2].place,
                                )])
                            }
                        }

                        match tokens
                            .get(tokprog + 3)
                            .ok_or(vec![(ParserError::NoToken, tokens[tokprog + 2].place)])?
                            .toktype
                        {
                            TokenType::RightParenthesis => (),
                            _ => {
                                return Err(vec![(
                                    ParserError::UnexpectedToken,
                                    tokens[tokprog + 3].place,
                                )])
                            }
                        }
                        tokprog += 3;
                    }
                    "null" => {
                        if isnull.is_some() {
                            return Err(vec![(ParserError::FieldUsedAgain, tokens[tokprog].place)]);
                        }
                        isnull = Some(true);
                    }
                    _ => return Err(vec![(ParserError::UnexpectedField, tokens[tokprog].place)]),
                }
                match tokens
                    .get(tokprog + 1)
                    .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place)])?
                    .toktype
                {
                    TokenType::FatArrow => (),
                    _ => {
                        return Err(vec![(
                            ParserError::UnexpectedToken,
                            tokens[tokprog + 1].place,
                        )])
                    }
                }
                let (expr, exprprog) = parse_expr(
                    arena,
                    tokens
                        .get(tokprog + 2..)
                        .ok_or(vec![(ParserError::NoToken, tokens[tokprog + 1].place)])?,
                    0,
                )?;
                tokprog += exprprog + 2;
                match s {
                    "value" => valueexpr = Some(expr),
                    "fail" | "null" => nullfailexpr = Some(expr),
                    _ => unreachable!(),
                }
            }
            _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
        }
        match tokens
            .get(tokprog)
            .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
            .toktype
        {
            TokenType::Comma => tokprog += 1,
            TokenType::RightCurlyBracket => (),
            _ => return Err(vec![(ParserError::NoToken, tokens[tokprog].place)]),
        }
    }

    Ok((
        arena.alloc(Node::Expr(Expr::Attempt {
            value: name,
            valuename: valuename,
            valueexpr: valueexpr.ok_or(vec![(ParserError::MissingField, tokens[0].place)])?,
            isnull: isnull.ok_or(vec![(ParserError::MissingField, tokens[0].place)])?,
            failname: failname,
            nullfailexpr: nullfailexpr.unwrap(),
        })),
        tokprog,
    ))
}

fn parse_match<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    match tokens
        .get(1)
        .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?
        .toktype
    {
        TokenType::LeftParenthesis => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[1].place)]),
    }

    let (value, mut tokprog) = parse_expr(
        arena,
        tokens
            .get(2..)
            .ok_or(vec![(ParserError::NoToken, tokens[1].place)])?,
        0,
    )?;
    let mut matches: Vec<(MatchType, &'a Node<'a, 'src>)> = Vec::new();
    tokprog += 2;

    match tokens
        .get(tokprog)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
        .toktype
    {
        TokenType::RightParenthesis => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
    }

    match tokens
        .get(tokprog + 1)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place)])?
        .toktype
    {
        TokenType::LeftCurlyBracket => (),
        _ => {
            return Err(vec![(
                ParserError::UnexpectedToken,
                tokens[tokprog + 1].place,
            )])
        }
    }

    tokprog += 2;

    while tokens
        .get(tokprog)
        .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
        .toktype
        != TokenType::RightCurlyBracket
    {
        let (begin, begintokprog) = if tokens[tokprog].toktype == TokenType::Underscore {
            (None, 0)
        } else {
            let (expr, exprprog) = parse_expr(arena, &tokens[tokprog..], 0)?;
            (Some(expr), exprprog)
        };
        tokprog += begintokprog;
        let matchtype = match tokens
            .get(tokprog)
            .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
            .toktype
        {
            TokenType::Dot
                if tokens
                    .get(tokprog + 1)
                    .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place)])?
                    .toktype
                    == TokenType::Dot =>
            {
                let isinclusive = match tokens
                    .get(tokprog + 2)
                    .ok_or(vec![(ParserError::NoToken, tokens[tokprog + 1].place)])?
                    .toktype
                {
                    TokenType::Operator(s) if s == "=" => {
                        tokprog += 3;
                        true
                    }
                    _ => {
                        tokprog += 2;
                        false
                    }
                };
                let (end, endprog) = parse_expr(
                    arena,
                    tokens
                        .get(tokprog..)
                        .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?,
                    0,
                )?;
                tokprog += endprog;
                match tokens
                    .get(tokprog)
                    .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
                    .toktype
                {
                    TokenType::FatArrow => (),
                    _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
                }

                MatchType::RangeMatch {
                    begin: Some(begin.unwrap()),
                    end: Some(end),
                    inclusive: isinclusive,
                }
            }
            TokenType::Underscore => {
                tokprog += 1;
                MatchType::AnyMatch
            }
            TokenType::FatArrow => MatchType::SingleMatch(begin.unwrap()),
            _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
        };
        let (expr, exprprog) = parse_expr(
            arena,
            tokens
                .get(tokprog + 1..)
                .ok_or(vec![(ParserError::NoToken, tokens[tokprog].place)])?,
            0,
        )?;
        tokprog += exprprog + 1;
        match tokens
            .get(tokprog)
            .ok_or(vec![(ParserError::NoToken, tokens[tokprog - 1].place)])?
            .toktype
        {
            TokenType::Comma => tokprog += 1,
            TokenType::RightCurlyBracket => (),
            _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
        }
        matches.push((matchtype, expr));
    }
    tokprog += 1;

    Ok((
        arena.alloc(Node::Expr(Expr::Match {
            value: value,
            matches: matches,
        })),
        tokprog,
    ))
}

fn parse_expr<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
    min_bp: u8,
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut i = 1;
    let mut left: &'a Node<'a, 'src> = match &tokens[0].toktype {
        TokenType::Number(x) => arena.alloc(Node::Expr(Expr::Number(*x))),
        TokenType::Ident(x) => match tokens.get(1) {
            Some(ref x) if x.toktype == TokenType::LeftCurlyBracket => {
                let (obj, iprog) = parse_struct_obj(arena, &tokens)?;
                i += iprog;
                obj
            }
            _ => arena.alloc(Node::Expr(Expr::Ident(x))),
        },
        TokenType::StrLiteral(x) => arena.alloc(Node::Expr(Expr::StrLiteral(x.clone()))),
        TokenType::Operator(x) if is_nud(x) => arena.alloc(Node::Expr(Expr::Unary {
            op: tokens[0].get_str(),
            expr: {
                let (expr, tokprog) = parse_expr(
                    arena,
                    tokens
                        .get(1..)
                        .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?,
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
        TokenType::LeftSquareBracket => {
            let mut endedcorrectly = false;
            let mut items = Vec::new();
            let mut expr;
            let begin = i;
            while let Some(tok) = tokens.get(i) {
                match tok.toktype {
                    TokenType::RightSquareBracket => {
                        endedcorrectly = true;
                        i += 1;
                        break;
                    }
                    TokenType::Comma => i += 1,
                    _ if i == begin => (),
                    _ => return Err(vec![(ParserError::NoToken, tokens[i].place)]),
                }
                expr = parse_expr(arena, &tokens[i..], 0)?;
                items.push(expr.0);
                i += expr.1;
            }
            if !endedcorrectly {
                return Err(vec![(
                    ParserError::UnclosedSquareBracket,
                    tokens[i - 1].place,
                )]);
            }

            arena.alloc(Node::Expr(Expr::Array(items)))
        }
        TokenType::Keyword(s) if *s == "if" => {
            let (l, tok_prog) = parse_if_expr(arena, &tokens)?;
            i += tok_prog;

            l
        }
        TokenType::Keyword(s) if *s == "return" => {
            let (l, tok_prog) = parse_return(arena, &tokens)?;
            i += tok_prog;

            l
        }
        TokenType::Keyword(s) if *s == "local" || *s == "new" => {
            let mut tokprog = 1;
            let islocal = if *s == "local" {
                tokprog += 1;
                true
            } else {
                false
            };
            let (ty, tokprog2) = match parse_struct_obj(arena, &tokens[tokprog..]) {
                Ok(x) => (Either::Right(x.0), x.1),
                Err(_) => {
                    let (ty, typrog) = parse_type(&arena, &tokens[tokprog..])?;
                    (Either::Left(ty), typrog)
                }
            };

            i += tokprog + tokprog2 - 1;

            arena.alloc(Node::Expr(Expr::New {
                islocal: islocal,
                ty: ty,
            }))
        }
        TokenType::Keyword(s) if *s == "move" => {
            let (expr, exprprog) = parse_expr(
                arena,
                tokens
                    .get(1..)
                    .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?,
                0,
            )?;

            i += exprprog;

            arena.alloc(Node::Expr(Expr::Move(expr)))
        }
        TokenType::Keyword(s) if *s == "attempt" => {
            let (expr, exprprog) = parse_attempt(arena, &tokens)?;
            i += exprprog;

            expr
        }
        TokenType::Keyword(s) if *s == "default" => {
            let (expr, exprprog) = parse_expr(
                arena,
                tokens
                    .get(1..)
                    .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?,
                0,
            )?;
            i += exprprog;

            arena.alloc(Node::Expr(Expr::Default(expr)))
        }
        TokenType::Keyword(s) if *s == "panic" => {
            let (expr, exprprog) = parse_expr(
                arena,
                tokens
                    .get(1..)
                    .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?,
                0,
            )?;
            i += exprprog;

            arena.alloc(Node::Expr(Expr::Panic(expr)))
        }
        TokenType::Keyword(s) if *s == "match" => {
            let (expr, exprprog) = parse_match(arena, &tokens)?;
            i += exprprog;

            expr
        }
        TokenType::Operator(s) if *s == "++" => {
            let expr = parse_expr(
                arena,
                tokens
                    .get(1..)
                    .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?,
                0,
            )?;

            i += expr.1;

            arena.alloc(Node::Expr(Expr::IncrementPrefix(expr.0)))
        }
        TokenType::Operator(s) if *s == "--" => {
            let expr = parse_expr(
                arena,
                tokens
                    .get(1..)
                    .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?,
                0,
            )?;

            i += expr.1;

            arena.alloc(Node::Expr(Expr::DecrementPrefix(expr.0)))
        }
        TokenType::Operator(s) if *s == "*" => {
            let expr = parse_expr(
                arena,
                tokens
                    .get(1..)
                    .ok_or(vec![(ParserError::NoToken, tokens[0].place)])?,
                0,
            )?;

            i += expr.1;

            arena.alloc(Node::Expr(Expr::Dereference(expr.0)))
        }
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[0].place)]),
    };
    let mut tok_prog;
    let mut right;

    while let Some(tok) = tokens.get(i) {
        let mut op_str: Cow<'src, str> = tok.get_str();
        let tok_str = {
            if is_postfix(&op_str) {
                "POSTFIX"
            } else {
                if op_str == "*" {
                    match tokens
                        .get(i + 1)
                        .ok_or(vec![(ParserError::NoToken, tokens[i].place)])?
                        .toktype
                    {
                        TokenType::Operator(s) if s == "*" => {
                            op_str.to_mut().push('*');
                            i += 1;
                        }
                        _ => (),
                    }
                }
                op_str.as_ref()
            }
        };

        if !is_infix(tok_str) && tok_str != "POSTFIX" {
            break;
        }

        let prec = operator_precedence(tok_str);

        if prec <= min_bp {
            break;
        }

        i += 1;

        left = if tok_str == "POSTFIX" {
            match tok.toktype {
                TokenType::LeftParenthesis => {
                    let (left_val, tok_prog2) = parse_function_call(arena, &tokens[i - 1..], left)?;
                    tok_prog = tok_prog2;
                    left_val
                }
                TokenType::Dot | TokenType::Arrow => {
                    let dereferencing = matches!(tok.toktype, TokenType::Arrow);
                    tok_prog = 1;
                    arena.alloc(Node::Expr(Expr::Member {
                        obj: left,
                        field: match tokens
                            .get(i)
                            .ok_or(vec![(ParserError::NoToken, tokens[i - 1].place)])?
                            .toktype
                        {
                            TokenType::Ident(s) => s,
                            _ => return Err(vec![(ParserError::UnexpectedToken, tokens[i].place)]),
                        },
                        dereferencing: dereferencing,
                    }))
                }
                TokenType::Operator(s) if s == "++" => {
                    tok_prog = 0;
                    arena.alloc(Node::Expr(Expr::IncrementPostfix(left)))
                }
                TokenType::Operator(s) if s == "--" => {
                    tok_prog = 0;
                    arena.alloc(Node::Expr(Expr::DecrementPostfix(left)))
                }
                TokenType::LeftSquareBracket => {
                    let expr;
                    (expr, tok_prog) = parse_expr(arena, &tokens[i..], 0)?;
                    match tokens
                        .get(tok_prog + i)
                        .ok_or(vec![(ParserError::NoToken, tokens[tok_prog + i - 1].place)])?
                        .toktype
                    {
                        TokenType::RightSquareBracket => (),
                        _ => {
                            return Err(vec![(
                                ParserError::UnclosedSquareBracket,
                                tokens[tok_prog + i].place,
                            )])
                        }
                    }
                    tok_prog += 1;
                    arena.alloc(Node::Expr(Expr::Index {
                        obj: left,
                        index: expr,
                    }))
                }
                _ => unreachable!(),
            }
        } else {
            (right, tok_prog) = parse_expr(
                arena,
                &tokens[i..],
                if is_right_associative(&tok_str) {
                    prec - 1
                } else {
                    prec
                },
            )?;

            arena.alloc(Node::Expr(Expr::Binary {
                op: op_str,
                left: left,
                right: right,
            }))
        };

        i += tok_prog;
    }

    Ok((left, i))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lexer::lexer;

    #[test]
    fn parse_expr_test1() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("12 + 34").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("+"),
                left: arena.alloc(Node::Expr(Expr::Number(12))),
                right: arena.alloc(Node::Expr(Expr::Number(34))),
            }))
        );
    }

    #[test]
    fn parse_expr_test2() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("-12 + 34").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("+"),
                left: arena.alloc(Node::Expr(Expr::Unary {
                    op: Cow::Borrowed("-"),
                    expr: arena.alloc(Node::Expr(Expr::Number(12)))
                })),
                right: arena.alloc(Node::Expr(Expr::Number(34))),
            }))
        );
    }

    #[test]
    fn parse_expr_test3() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("12 + -34").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("+"),
                left: arena.alloc(Node::Expr(Expr::Number(12))),
                right: arena.alloc(Node::Expr(Expr::Unary {
                    op: Cow::Borrowed("-"),
                    expr: arena.alloc(Node::Expr(Expr::Number(34)))
                })),
            }))
        );
    }

    #[test]
    fn parse_expr_test4() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("12 + 34 * 56").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("+"),
                left: arena.alloc(Node::Expr(Expr::Number(12))),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("*"),
                    left: arena.alloc(Node::Expr(Expr::Number(34))),
                    right: arena.alloc(Node::Expr(Expr::Number(56))),
                })),
            }))
        );
    }

    #[test]
    fn parse_expr_test5() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("12 * (34 + 56)").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("*"),
                left: arena.alloc(Node::Expr(Expr::Number(12))),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("+"),
                    left: arena.alloc(Node::Expr(Expr::Number(34))),
                    right: arena.alloc(Node::Expr(Expr::Number(56))),
                })),
            }))
        );
    }

    #[test]
    fn parse_expr_test6() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("(12 + 34) * (56 + 78)").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("*"),
                left: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("+"),
                    left: arena.alloc(Node::Expr(Expr::Number(12))),
                    right: arena.alloc(Node::Expr(Expr::Number(34))),
                })),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("+"),
                    left: arena.alloc(Node::Expr(Expr::Number(56))),
                    right: arena.alloc(Node::Expr(Expr::Number(78))),
                })),
            }))
        );
    }

    #[test]
    fn parse_expr_test7() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("2 ** 3 ** 4").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Owned("**".to_string()),
                left: arena.alloc(Node::Expr(Expr::Number(2))),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Owned("**".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Number(3))),
                    right: arena.alloc(Node::Expr(Expr::Number(4))),
                }))
            }))
        );
    }

    #[test]
    fn parse_expr_test8() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("2 * 3 + 4 / 2").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("+"),
                left: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("*"),
                    left: arena.alloc(Node::Expr(Expr::Number(2))),
                    right: arena.alloc(Node::Expr(Expr::Number(3))),
                })),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("/"),
                    left: arena.alloc(Node::Expr(Expr::Number(4))),
                    right: arena.alloc(Node::Expr(Expr::Number(2))),
                }))
            }))
        );
    }

    #[test]
    fn parse_expr_test9() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("(1, 2, 3)").unwrap();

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
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("-(1 + 2)").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Unary {
                op: Cow::Borrowed("-"),
                expr: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("+"),
                    left: arena.alloc(Node::Expr(Expr::Number(1))),
                    right: arena.alloc(Node::Expr(Expr::Number(2))),
                })),
            })),
        );
    }

    #[test]
    fn parse_variable_test1() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("const x: i32 = 314;").unwrap();

        let output = parse_variable(&arena, &tokens, false);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Stmt(Stmt::Const {
                name: "x",
                vartype: Type::Normal("i32"),
                value: Some(arena.alloc(Node::Expr(Expr::Number(314)))),
                ispublic: false,
            }))
        );
    }

    #[test]
    fn parse_variable_test2() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("pub mut x: i32 = 314;").unwrap();

        let output = parse_variable(&arena, &tokens[1..], true);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Stmt(Stmt::Mut {
                name: "x",
                vartype: Type::Normal("i32"),
                value: Some(arena.alloc(Node::Expr(Expr::Number(314)))),
                ispublic: true,
            }))
        );
    }

    #[test]
    fn parse_group_test1() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer("{x = 314;}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![
                arena.alloc(Node::Stmt(Stmt::ExprStmt(arena.alloc(Node::Expr(
                    Expr::Block(vec![arena.alloc(Node::Stmt(Stmt::ExprStmt(arena.alloc(
                        Node::Expr(Expr::Binary {
                            op: Cow::Borrowed("="),
                            left: arena.alloc(Node::Expr(Expr::Ident("x"))),
                            right: arena.alloc(Node::Expr(Expr::Number(314))),
                        })
                    ))))])
                )))))
            ]
        );
    }

    #[test]
    fn parse_function_test1() {
        let arena = Arena::new();

        let tokens = lexer("fn main() {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main",
                arguments: vec![],
                returntype: None,
                body: arena.alloc(Node::Expr(Expr::Block(vec![]))),
                ispublic: false,
            }))]
        );
    }

    #[test]
    fn parse_function_test2() {
        let arena = Arena::new();

        let tokens = lexer("fn main() -> i32 {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main",
                arguments: vec![],
                returntype: Some(Type::Normal("i32")),
                body: arena.alloc(Node::Expr(Expr::Block(vec![]))),
                ispublic: false,
            }))]
        );
    }

    #[test]
    fn parse_function_test3() {
        let arena = Arena::new();

        let tokens = lexer("fn main(x: i32) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main",
                arguments: vec![("x", Type::Normal("i32"))],
                returntype: None,
                body: arena.alloc(Node::Expr(Expr::Block(vec![]))),
                ispublic: false,
            }))]
        );
    }

    #[test]
    fn parse_function_test4() {
        let arena = Arena::new();

        let tokens = lexer("fn main(x: i32) -> i32 {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main",
                arguments: vec![("x", Type::Normal("i32"))],
                returntype: Some(Type::Normal("i32")),
                body: arena.alloc(Node::Expr(Expr::Block(vec![]))),
                ispublic: false,
            }))]
        );
    }

    #[test]
    fn parse_function_test5() {
        let arena = Arena::new();

        let tokens = lexer("pub fn main() {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main",
                arguments: vec![],
                returntype: None,
                body: arena.alloc(Node::Expr(Expr::Block(vec![]))),
                ispublic: true,
            }))]
        );
    }

    #[test]
    fn parse_while_test1() {
        let arena = Arena::new();

        let tokens = lexer("while(x < 10) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::While {
                cond: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("<"),
                    left: arena.alloc(Node::Expr(Expr::Ident("x"))),
                    right: arena.alloc(Node::Expr(Expr::Number(10))),
                })),
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            }))]
        );
    }

    #[test]
    fn parse_for_test1() {
        let arena = Arena::new();

        let tokens = lexer("for(i = 0; i < 10; i += 1;) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::For {
                init: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("="),
                    left: arena.alloc(Node::Expr(Expr::Ident("i"))),
                    right: arena.alloc(Node::Expr(Expr::Number(0))),
                }))),
                cond: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("<"),
                    left: arena.alloc(Node::Expr(Expr::Ident("i"))),
                    right: arena.alloc(Node::Expr(Expr::Number(10))),
                }))),
                update: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("+="),
                    left: arena.alloc(Node::Expr(Expr::Ident("i"))),
                    right: arena.alloc(Node::Expr(Expr::Number(1))),
                }))),
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            }))]
        );
    }

    #[test]
    fn parse_for_test2() {
        let arena = Arena::new();

        let tokens = lexer("for(;;;) {}").unwrap();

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
        let arena = Arena::new();

        let tokens = lexer("for(i = 0;; i += 1;) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::For {
                init: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("="),
                    left: arena.alloc(Node::Expr(Expr::Ident("i"))),
                    right: arena.alloc(Node::Expr(Expr::Number(0))),
                }))),
                cond: None,
                update: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("+="),
                    left: arena.alloc(Node::Expr(Expr::Ident("i"))),
                    right: arena.alloc(Node::Expr(Expr::Number(1))),
                }))),
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            }))]
        );
    }

    #[test]
    fn parse_for_test4() {
        let arena = Arena::new();

        let tokens = lexer("for(;i < 10;;) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::For {
                init: None,
                cond: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("<"),
                    left: arena.alloc(Node::Expr(Expr::Ident("i"))),
                    right: arena.alloc(Node::Expr(Expr::Number(10))),
                }))),
                update: None,
                body: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            }))]
        );
    }

    #[test]
    fn parse_foreach_test() {
        let arena = Arena::new();

        let tokens = lexer("foreach(n: i32 in numbers) {}").unwrap();

        let output = parse_foreach(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Stmt(Stmt::Foreach {
                variable: "n",
                vartype: "i32",
                iter: arena.alloc(Node::Expr(Expr::Ident("numbers"))),
                body: arena.alloc(Node::Expr(Expr::Block(vec![]))),
            }))
        );
    }

    #[test]
    fn parse_function_call_test1() {
        let arena = Arena::new();

        let tokens = lexer("foo()").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Call {
                func: arena.alloc(Node::Expr(Expr::Ident("foo"))),
                args: Vec::new(),
            }))
        );
    }

    #[test]
    fn parse_function_call_test2() {
        let arena = Arena::new();

        let tokens = lexer("foo(123, 456)").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Call {
                func: arena.alloc(Node::Expr(Expr::Ident("foo"))),
                args: vec![
                    arena.alloc(Node::Expr(Expr::Number(123))),
                    arena.alloc(Node::Expr(Expr::Number(456)))
                ],
            }))
        );
    }

    #[test]
    fn parse_if_test1() {
        let arena = Arena::new();

        let tokens = lexer("if (a > b) {}").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason").0,
            arena.alloc(Node::Expr(Expr::If {
                condition: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed(">"),
                    left: arena.alloc(Node::Expr(Expr::Ident("a"))),
                    right: arena.alloc(Node::Expr(Expr::Ident("b"))),
                })),
                then: arena.alloc(Node::Expr(Expr::Block(vec![]))),
                elsebranch: None,
            }))
        );
    }

    #[test]
    fn parse_if_test2() {
        let arena = Arena::new();

        let tokens = lexer("if (a > b) {fnc();}").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason").0,
            arena.alloc(Node::Expr(Expr::If {
                condition: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed(">"),
                    left: arena.alloc(Node::Expr(Expr::Ident("a"))),
                    right: arena.alloc(Node::Expr(Expr::Ident("b"))),
                })),
                then: arena.alloc(Node::Expr(Expr::Block(vec![arena.alloc(Node::Stmt(
                    Stmt::ExprStmt(arena.alloc(Node::Expr(Expr::Call {
                        func: arena.alloc(Node::Expr(Expr::Ident("fnc"))),
                        args: vec![],
                    })))
                ))]))),
                elsebranch: None,
            }))
        );
    }

    #[test]
    fn parse_if_test3() {
        let arena = Arena::new();

        let tokens = lexer("if (a > b) {} else {}").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason").0,
            arena.alloc(Node::Expr(Expr::If {
                condition: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed(">"),
                    left: arena.alloc(Node::Expr(Expr::Ident("a"))),
                    right: arena.alloc(Node::Expr(Expr::Ident("b"))),
                })),
                then: arena.alloc(Node::Expr(Expr::Block(vec![]))),
                elsebranch: Some(arena.alloc(Node::Expr(Expr::Block(vec![])))),
            }))
        );
    }

    #[test]
    fn parse_if_test4() {
        let arena = Arena::new();

        let tokens = lexer("if (a > b) {} else if (a < b) {} else {}").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason").0,
            arena.alloc(Node::Expr(Expr::If {
                condition: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed(">"),
                    left: arena.alloc(Node::Expr(Expr::Ident("a"))),
                    right: arena.alloc(Node::Expr(Expr::Ident("b"))),
                })),
                then: arena.alloc(Node::Expr(Expr::Block(vec![]))),
                elsebranch: Some(arena.alloc(Node::Expr(Expr::If {
                    condition: arena.alloc(Node::Expr(Expr::Binary {
                        op: Cow::Borrowed("<"),
                        left: arena.alloc(Node::Expr(Expr::Ident("a"))),
                        right: arena.alloc(Node::Expr(Expr::Ident("b"))),
                    })),
                    then: arena.alloc(Node::Expr(Expr::Block(vec![]))),
                    elsebranch: Some(arena.alloc(Node::Expr(Expr::Block(vec![])))),
                }))),
            }))
        );
    }

    #[test]
    fn parse_if_test5() {
        let arena = Arena::new();

        let tokens = lexer("const max: i32 = if (a > b) {return a;} else {return b;};").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Const {
                name: "max",
                vartype: Type::Normal("i32"),
                value: Some(arena.alloc(Node::Expr(Expr::If {
                    condition: arena.alloc(Node::Expr(Expr::Binary {
                        op: Cow::Borrowed(">"),
                        left: arena.alloc(Node::Expr(Expr::Ident("a"))),
                        right: arena.alloc(Node::Expr(Expr::Ident("b"))),
                    })),
                    then: arena.alloc(Node::Expr(Expr::Block(vec![arena.alloc(Node::Stmt(
                        Stmt::ExprStmt(arena.alloc(Node::Expr(Expr::Return(
                            arena.alloc(Node::Expr(Expr::Ident("a")))
                        ))))
                    ))]))),
                    elsebranch: Some(arena.alloc(Node::Expr(Expr::Block(vec![arena.alloc(
                        Node::Stmt(Stmt::ExprStmt(arena.alloc(Node::Expr(Expr::Return(
                            arena.alloc(Node::Expr(Expr::Ident("b")))
                        )))))
                    )])))),
                }))),
                ispublic: false,
            }))]
        );
    }

    #[test]
    fn parse_struct_test1() {
        let arena = Arena::new();

        let tokens = lexer("struct X {a: i32; pub b: i32; c: i32;}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Struct {
                name: "X",
                fields: vec![
                    ("a", Type::Normal("i32"), false),
                    ("b", Type::Normal("i32"), true),
                    ("c", Type::Normal("i32"), false)
                ],
                ispublic: false,
            }))]
        );
    }

    #[test]
    fn parse_struct_test2() {
        let arena = Arena::new();

        let tokens = lexer("struct X {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Struct {
                name: "X",
                fields: vec![],
                ispublic: false,
            }))]
        );
    }

    #[test]
    fn parse_struct_test3() {
        let arena = Arena::new();

        let tokens = lexer("pub struct X {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Struct {
                name: "X",
                fields: vec![],
                ispublic: true,
            }))]
        );
    }

    #[test]
    fn parse_type_test1() {
        let tokens = lexer("i32").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Normal("i32"),
        );
    }

    #[test]
    fn parse_type_test2() {
        let tokens = lexer("vec<i32>").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Generic {
                genericname: "vec",
                generictype: vec![Box::new(Type::Normal("i32"))],
            },
        );
    }

    #[test]
    fn parse_type_test3() {
        let tokens = lexer("(i32, vec<i32>)").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Tuple(vec![
                Box::new(Type::Normal("i32")),
                Box::new(Type::Generic {
                    genericname: "vec",
                    generictype: vec![Box::new(Type::Normal("i32"))],
                }),
            ]),
        );
    }

    #[test]
    fn parse_type_test4() {
        let tokens = lexer("()").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Unit,
        );
    }

    #[test]
    fn parse_type_test5() {
        let tokens = lexer("[10]i32").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Array {
                size: Some(arena.alloc(Node::Expr(Expr::Number(10)))),
                arrtype: Box::new(Type::Normal("i32")),
            },
        );
    }

    #[test]
    fn parse_type_test6() {
        let tokens = lexer("[:]i32").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Slice {
                slicetype: Box::new(Type::Normal("i32")),
            },
        );
    }

    #[test]
    fn parse_type_test7() {
        let tokens = lexer("[_]i32").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Array {
                size: None,
                arrtype: Box::new(Type::Normal("i32")),
            },
        );
    }

    #[test]
    fn parse_type_test8() {
        let tokens = lexer("type<i32, i32, (i32, i32)>").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Generic {
                genericname: "type",
                generictype: vec![
                    Box::new(Type::Normal("i32")),
                    Box::new(Type::Normal("i32")),
                    Box::new(Type::Tuple(vec![
                        Box::new(Type::Normal("i32")),
                        Box::new(Type::Normal("i32")),
                    ])),
                ],
            }
        );
    }

    #[test]
    fn parse_type_test9() {
        let tokens = lexer("type<i32, i32, (i32, i32)>**").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Pointer(Box::new(Type::Pointer(Box::new(Type::Generic {
                genericname: "type",
                generictype: vec![
                    Box::new(Type::Normal("i32")),
                    Box::new(Type::Normal("i32")),
                    Box::new(Type::Tuple(vec![
                        Box::new(Type::Normal("i32")),
                        Box::new(Type::Normal("i32")),
                    ])),
                ],
            }))))
        );
    }

    #[test]
    fn parse_type_test10() {
        let tokens = lexer("util.Point*").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Pointer(Box::new(Type::Module {
                modtype: Box::new(Type::Normal("util")),
                modfield: "Point",
            }))
        );
    }

    #[test]
    fn parse_type_test11() {
        let tokens = lexer("util.structs.Point*").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Pointer(Box::new(Type::Module {
                modtype: Box::new(Type::Module {
                    modtype: Box::new(Type::Normal("util")),
                    modfield: "structs",
                }),
                modfield: "Point",
            }))
        );
    }

    #[test]
    fn parse_type_test12() {
        let tokens = lexer("i32?").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Optional(Box::new(Type::Normal("i32")))
        );
    }

    #[test]
    fn parse_return_test() {
        let tokens = lexer("return 314;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![
                arena.alloc(Node::Stmt(Stmt::ExprStmt(arena.alloc(Node::Expr(
                    Expr::Return(arena.alloc(Node::Expr(Expr::Number(314))))
                )))))
            ]
        );
    }

    #[test]
    fn parse_memalloc_test1() {
        let tokens = lexer("new i32").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason."),
            (
                &*arena.alloc(Node::Expr(Expr::New {
                    islocal: false,
                    ty: Either::Left(Type::Normal("i32")),
                })),
                2
            )
        );
    }

    #[test]
    fn parse_memalloc_test2() {
        let tokens = lexer("local new i32").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason."),
            (
                &*arena.alloc(Node::Expr(Expr::New {
                    islocal: true,
                    ty: Either::Left(Type::Normal("i32")),
                })),
                3
            )
        );
    }

    #[test]
    fn parse_memalloc_test3() {
        let tokens = lexer("mut x: [_]i32 = new [3]i32;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Mut {
                name: "x",
                vartype: Type::Array {
                    size: None,
                    arrtype: Box::new(Type::Normal("i32")),
                },
                value: Some(arena.alloc(Node::Expr(Expr::New {
                    islocal: false,
                    ty: Either::Left(Type::Array {
                        size: Some(arena.alloc(Node::Expr(Expr::Number(3)))),
                        arrtype: Box::new(Type::Normal("i32")),
                    }),
                }))),
                ispublic: false,
            }))],
        );
    }

    #[test]
    fn parse_memalloc_test4() {
        let tokens = lexer("mut x: Container = new Container {a: b};").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Mut {
                name: "x",
                vartype: Type::Normal("Container"),
                value: Some(arena.alloc(Node::Expr(Expr::New {
                    islocal: false,
                    ty: Either::Right(arena.alloc(Node::Expr(Expr::StructObj {
                        ty: Type::Normal("Container"),
                        fields: vec![("a", arena.alloc(Node::Expr(Expr::Ident("b"))))],
                    }))),
                }))),
                ispublic: false,
            }))],
        );
    }

    #[test]
    fn parse_structinit_test1() {
        let tokens = lexer("Container {id: id, data: new vec<string>}").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::StructObj {
                ty: Type::Normal("Container"),
                fields: vec![
                    ("id", arena.alloc(Node::Expr(Expr::Ident("id")))),
                    (
                        "data",
                        arena.alloc(Node::Expr(Expr::New {
                            islocal: false,
                            ty: Either::Left(Type::Generic {
                                genericname: "vec",
                                generictype: vec![Box::new(Type::Normal("string"))]
                            })
                        }))
                    )
                ],
            }))
        );
    }

    #[test]
    fn parse_structinit_test2() {
        let tokens = lexer("Container {}").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::StructObj {
                ty: Type::Normal("Container"),
                fields: vec![],
            }))
        );
    }

    #[test]
    fn parse_member_access_test1() {
        let tokens = lexer("structobj.fielda").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Member {
                obj: arena.alloc(Node::Expr(Expr::Ident("structobj"))),
                field: "fielda",
                dereferencing: false,
            }))
        );
    }

    #[test]
    fn parse_member_access_test2() {
        let tokens = lexer("const x: i32 = structobj.fielda.fieldb;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);
        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Const {
                name: "x",
                vartype: Type::Normal("i32"),
                value: Some(arena.alloc(Node::Expr(Expr::Member {
                    obj: arena.alloc(Node::Expr(Expr::Member {
                        obj: arena.alloc(Node::Expr(Expr::Ident("structobj"))),
                        field: "fielda",
                        dereferencing: false,
                    })),
                    field: "fieldb",
                    dereferencing: false,
                }))),
                ispublic: false,
            }))]
        );
    }

    #[test]
    fn parse_member_access_test3() {
        let tokens = lexer("structobj->fielda").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Member {
                obj: arena.alloc(Node::Expr(Expr::Ident("structobj"))),
                field: "fielda",
                dereferencing: true,
            }))
        );
    }

    #[test]
    fn parse_increment_postfix_test() {
        let tokens = lexer("i++").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::IncrementPostfix(
                arena.alloc(Node::Expr(Expr::Ident("i")))
            )))
        );
    }

    #[test]
    fn parse_increment_prefix_test() {
        let tokens = lexer("++i").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::IncrementPrefix(
                arena.alloc(Node::Expr(Expr::Ident("i")))
            )))
        );
    }

    #[test]
    fn parse_decrement_postfix_test() {
        let tokens = lexer("i--").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::DecrementPostfix(
                arena.alloc(Node::Expr(Expr::Ident("i")))
            )))
        );
    }

    #[test]
    fn parse_decrement_prefix_test() {
        let tokens = lexer("--i").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::DecrementPrefix(
                arena.alloc(Node::Expr(Expr::Ident("i")))
            )))
        );
    }

    #[test]
    fn parse_postfix_test() {
        let tokens = lexer("const x: i32 = i++;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Const {
                name: "x",
                vartype: Type::Normal("i32"),
                value: Some(arena.alloc(Node::Expr(Expr::IncrementPostfix(
                    arena.alloc(Node::Expr(Expr::Ident("i")))
                )))),
                ispublic: false,
            }))]
        );
    }

    #[test]
    fn parse_array_test() {
        let tokens = lexer("[1, 2, 3]").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Array(vec![
                arena.alloc(Node::Expr(Expr::Number(1))),
                arena.alloc(Node::Expr(Expr::Number(2))),
                arena.alloc(Node::Expr(Expr::Number(3)))
            ])))
        );
    }

    #[test]
    fn parse_move_test() {
        let tokens = lexer("const x: Container* = move contobj;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Const {
                name: "x",
                vartype: Type::Pointer(Box::new(Type::Normal("Container"))),
                value: Some(arena.alloc(Node::Expr(Expr::Move(
                    arena.alloc(Node::Expr(Expr::Ident("contobj")))
                )))),
                ispublic: false,
            }))]
        );
    }

    #[test]
    fn parse_defer_test1() {
        let tokens = lexer("defer x = 1;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Defer(arena.alloc(Node::Expr(
                Expr::Binary {
                    op: Cow::Borrowed("="),
                    left: arena.alloc(Node::Expr(Expr::Ident("x"))),
                    right: arena.alloc(Node::Expr(Expr::Number(1))),
                }
            )))))]
        );
    }

    #[test]
    fn parse_defer_test2() {
        let tokens = lexer("defer {x = 1; y = 2;}").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Defer(arena.alloc(Node::Expr(
                Expr::Block(vec![
                    arena.alloc(Node::Stmt(Stmt::ExprStmt(arena.alloc(Node::Expr(
                        Expr::Binary {
                            op: Cow::Borrowed("="),
                            left: arena.alloc(Node::Expr(Expr::Ident("x"))),
                            right: arena.alloc(Node::Expr(Expr::Number(1))),
                        }
                    ))))),
                    arena.alloc(Node::Stmt(Stmt::ExprStmt(arena.alloc(Node::Expr(
                        Expr::Binary {
                            op: Cow::Borrowed("="),
                            left: arena.alloc(Node::Expr(Expr::Ident("y"))),
                            right: arena.alloc(Node::Expr(Expr::Number(2))),
                        }
                    )))))
                ])
            )))))]
        );
    }

    #[test]
    fn parse_free_test() {
        let tokens = lexer("free x;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Free(
                arena.alloc(Node::Expr(Expr::Ident("x")))
            )))],
        );
    }

    #[test]
    fn parse_index_test() {
        let tokens = lexer("const x: i32 = a[1 + 2];").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Const {
                name: "x",
                vartype: Type::Normal("i32"),
                value: Some(arena.alloc(Node::Expr(Expr::Index {
                    obj: arena.alloc(Node::Expr(Expr::Ident("a"))),
                    index: arena.alloc(Node::Expr(Expr::Binary {
                        op: Cow::Borrowed("+"),
                        left: arena.alloc(Node::Expr(Expr::Number(1))),
                        right: arena.alloc(Node::Expr(Expr::Number(2))),
                    }))
                }))),
                ispublic: false
            }))],
        );
    }

    #[test]
    fn parse_dereference_test1() {
        let tokens = lexer("*pointer").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Dereference(
                arena.alloc(Node::Expr(Expr::Ident("pointer")))
            ))),
        );
    }

    #[test]
    fn parse_dereference_test2() {
        let tokens = lexer("**doublepointer").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Dereference(arena.alloc(Node::Expr(
                Expr::Dereference(arena.alloc(Node::Expr(Expr::Ident("doublepointer"))))
            ))))),
        );
    }

    #[test]
    fn parse_attempt_test1() {
        let tokens = lexer(
            "attempt (maybeval) {
    value(val) => {},
    null => {},
}",
        )
        .unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Attempt {
                value: arena.alloc(Node::Expr(Expr::Ident("maybeval"))),
                valuename: Some("val"),
                valueexpr: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
                isnull: true,
                failname: None,
                nullfailexpr: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            })),
        );
    }

    #[test]
    fn parse_attempt_test2() {
        let tokens = lexer(
            "attempt (maybeval) {
    value(val) => {},
    fail(e) => {},
}",
        )
        .unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Attempt {
                value: arena.alloc(Node::Expr(Expr::Ident("maybeval"))),
                valuename: Some("val"),
                valueexpr: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
                isnull: false,
                failname: Some("e"),
                nullfailexpr: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
            })),
        );
    }

    #[test]
    fn parse_attempt_test3() {
        let tokens = lexer(
            "const x: i32 = attempt (maybeval) {
    value(val) => {},
    null => {},
};",
        )
        .unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Const {
                name: "x",
                vartype: Type::Normal("i32"),
                value: Some(arena.alloc(Node::Expr(Expr::Attempt {
                    value: arena.alloc(Node::Expr(Expr::Ident("maybeval"))),
                    valuename: Some("val"),
                    valueexpr: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
                    isnull: true,
                    failname: None,
                    nullfailexpr: arena.alloc(Node::Expr(Expr::Block(Vec::new()))),
                }))),
                ispublic: false
            }))],
        );
    }

    #[test]
    fn parse_yield_test() {
        let tokens = lexer("yield 314;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Yield(
                arena.alloc(Node::Expr(Expr::Number(314)))
            )))],
        );
    }

    #[test]
    fn parse_or_test() {
        let tokens = lexer("maybe_val or explosionEffectGoesHere").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("or"),
                left: arena.alloc(Node::Expr(Expr::Ident("maybe_val"))),
                right: arena.alloc(Node::Expr(Expr::Ident("explosionEffectGoesHere"))),
            })),
        );
    }

    #[test]
    fn parse_or_default_test() {
        let tokens = lexer("maybe_val or default explosionEffectGoesHere").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("or"),
                left: arena.alloc(Node::Expr(Expr::Ident("maybe_val"))),
                right: arena.alloc(Node::Expr(Expr::Default(
                    arena.alloc(Node::Expr(Expr::Ident("explosionEffectGoesHere")))
                ))),
            })),
        );
    }

    #[test]
    fn parse_panic_test() {
        let tokens = lexer("panic \"good panics\";").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![
                arena.alloc(Node::Stmt(Stmt::ExprStmt(arena.alloc(Node::Expr(
                    Expr::Panic(
                        arena.alloc(Node::Expr(Expr::StrLiteral(Cow::Borrowed(b"good panics"))))
                    )
                )))))
            ],
        );
    }

    #[test]
    fn parse_or_panic_test() {
        let tokens = lexer("maybe_val or panic \"good panics\"").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("or"),
                left: arena.alloc(Node::Expr(Expr::Ident("maybe_val"))),
                right: arena.alloc(Node::Expr(Expr::Panic(
                    arena.alloc(Node::Expr(Expr::StrLiteral(Cow::Borrowed(b"good panics"))))
                ))),
            })),
        );
    }

    #[test]
    fn parse_match_test1() {
        let tokens = lexer("match (x) { 1 => val, 2 => val2, _ => val3 }").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Match {
                value: arena.alloc(Node::Expr(Expr::Ident("x"))),
                matches: vec![
                    (
                        MatchType::SingleMatch(arena.alloc(Node::Expr(Expr::Number(1)))),
                        arena.alloc(Node::Expr(Expr::Ident("val")))
                    ),
                    (
                        MatchType::SingleMatch(arena.alloc(Node::Expr(Expr::Number(2)))),
                        arena.alloc(Node::Expr(Expr::Ident("val2")))
                    ),
                    (
                        MatchType::AnyMatch,
                        arena.alloc(Node::Expr(Expr::Ident("val3")))
                    ),
                ],
            }))
        );
    }
}
