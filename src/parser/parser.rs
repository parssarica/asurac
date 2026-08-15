use crate::common::Either;
use crate::lexer::lexer::{Token, TokenType};
use crate::CodePlace;
use std::borrow::Cow;
use std::ops::RangeBounds;
use typed_arena::Arena;

macro_rules! gettok {
    ($tokens:expr, $x:expr) => {
        &$tokens
            .get($x)
            .ok_or_else(|| vec![(ParserError::NoToken, $tokens[$x - 1].place)])?
            .toktype
    };
}

macro_rules! gettokerr {
    ($tokens:expr, $x:expr, $err:expr) => {
        &$tokens
            .get($x)
            .ok_or_else(|| vec![($err, $tokens[$x - 1].place)])?
            .toktype
    };
}

macro_rules! gettokraw {
    ($tokens:expr, $x:expr) => {
        &$tokens
            .get($x)
            .ok_or_else(|| vec![(ParserError::NoToken, $tokens[$x - 1].place)])?
    };
}

macro_rules! gettokrange {
    ($tokens:expr, $x:expr) => {{
        let start_idx = match $x.start_bound() {
            std::ops::Bound::Included(&idx) => idx,
            std::ops::Bound::Excluded(&idx) => idx + 1,
            std::ops::Bound::Unbounded => 0,
        };
        $tokens
            .get($x)
            .ok_or_else(|| vec![(ParserError::NoToken, $tokens[start_idx - 1].place)])?
    }};
}

#[derive(Debug, PartialEq, Clone)]
pub enum Node<'a, 'src> {
    Expr(Expr<'a, 'src>),
    Stmt(Stmt<'a, 'src>),
}

#[derive(Debug, PartialEq, Clone)]
pub enum Stmt<'a, 'src> {
    ExprStmt {
        stmt: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    Const {
        name: &'src str,
        vartype: Type<'a, 'src>,
        value: Option<&'a Node<'a, 'src>>,
        ispublic: bool,
        pos: CodePlace,
    },
    Mut {
        name: &'src str,
        vartype: Type<'a, 'src>,
        value: Option<&'a Node<'a, 'src>>,
        ispublic: bool,
        pos: CodePlace,
    },
    While {
        cond: &'a Node<'a, 'src>,
        body: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    For {
        init: Option<&'a Node<'a, 'src>>,
        cond: Option<&'a Node<'a, 'src>>,
        update: Option<&'a Node<'a, 'src>>,
        body: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    Foreach {
        variable: &'src str,
        vartype: Type<'a, 'src>,
        iter: &'a Node<'a, 'src>,
        body: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    FunctionDefinition {
        name: &'src str,
        arguments: Vec<(&'src str, Type<'a, 'src>)>,
        returntype: Option<Type<'a, 'src>>,
        body: &'a Node<'a, 'src>,
        ispublic: bool,
        generics: Vec<(&'src str, Vec<Type<'a, 'src>>)>,
        pos: CodePlace,
    },
    Struct {
        name: &'src str,
        fields: Vec<(&'src str, Type<'a, 'src>, bool)>,
        methods: Vec<&'a Node<'a, 'src>>,
        overloads: Vec<&'a Node<'a, 'src>>,
        ispublic: bool,
        generics: Vec<(&'src str, Vec<Type<'a, 'src>>)>,
        pos: CodePlace,
    },
    Defer {
        stmt: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    Enum {
        enumname: &'src str,
        enumtype: Type<'a, 'src>,
        fields: Vec<(&'src str, Option<&'a Node<'a, 'src>>)>,
        methods: Vec<&'a Node<'a, 'src>>,
        overloads: Vec<&'a Node<'a, 'src>>,
        ispublic: bool,
        pos: CodePlace,
    },
    Overload {
        op: &'src str,
        selfarg: Type<'a, 'src>,
        other: Option<(&'src str, Type<'a, 'src>)>,
        returntype: Option<Type<'a, 'src>>,
        block: &'a Node<'a, 'src>,
        ispublic: bool,
        pos: CodePlace,
    },
}

#[derive(Debug, PartialEq, Clone)]
pub enum Expr<'a, 'src> {
    Number {
        expr: u64,
        pos: CodePlace,
    },
    FloatingPoint {
        expr: f64,
        pos: CodePlace,
    },
    Ident {
        expr: &'src str,
        pos: CodePlace,
    },
    StrLiteral {
        expr: Cow<'src, [u8]>,
        pos: CodePlace,
    },
    Tuple {
        expr: Vec<&'a Node<'a, 'src>>,
        pos: CodePlace,
    },
    Boolean {
        expr: bool,
        pos: CodePlace,
    },
    CharLiteral {
        expr: u8,
        pos: CodePlace,
    },
    Binary {
        op: Cow<'src, str>,
        left: &'a Node<'a, 'src>,
        right: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    Unary {
        op: Cow<'src, str>,
        expr: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    If {
        condition: &'a Node<'a, 'src>,
        then: &'a Node<'a, 'src>,
        elsebranch: Option<&'a Node<'a, 'src>>,
        pos: CodePlace,
    },
    Block {
        expr: Vec<&'a Node<'a, 'src>>,
        pos: CodePlace,
    },
    Call {
        func: &'a Node<'a, 'src>,
        args: Vec<&'a Node<'a, 'src>>,
        pos: CodePlace,
    },
    New {
        islocal: bool,
        ty: Either<Type<'a, 'src>, &'a Node<'a, 'src>>,
        pos: CodePlace,
    },
    StructObj {
        structobj: &'a Node<'a, 'src>,
        fields: Vec<(&'src str, &'a Node<'a, 'src>)>,
        pos: CodePlace,
    },
    Member {
        obj: &'a Node<'a, 'src>,
        field: &'src str,
        dereferencing: bool,
        pos: CodePlace,
    },
    IncrementPrefix {
        expr: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    IncrementPostfix {
        expr: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    DecrementPrefix {
        expr: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    DecrementPostfix {
        expr: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    Array {
        expr: Vec<&'a Node<'a, 'src>>,
        pos: CodePlace,
    },
    Move {
        expr: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    Index {
        obj: &'a Node<'a, 'src>,
        index: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    Slice {
        obj: &'a Node<'a, 'src>,
        start: Option<&'a Node<'a, 'src>>,
        end: Option<&'a Node<'a, 'src>>,
        inclusive: bool,
        pos: CodePlace,
    },
    Dereference {
        expr: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    Attempt {
        value: &'a Node<'a, 'src>,
        attempts: Vec<(AttemptType<'src>, &'a Node<'a, 'src>)>,
        pos: CodePlace,
    },
    Return {
        expr: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    Panic {
        expr: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    Match {
        value: &'a Node<'a, 'src>,
        matches: Vec<(MatchType<'a, 'src>, &'a Node<'a, 'src>)>,
        pos: CodePlace,
    },
    Free {
        expr: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    Yield {
        expr: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    Continue(CodePlace),
    Break(CodePlace),
    Null(CodePlace),
}

#[derive(Debug, PartialEq, Clone)]
pub enum Type<'a, 'src> {
    Normal {
        name: &'src str,
        pos: CodePlace,
    },
    Generic {
        genericname: &'src str,
        generictype: Vec<Box<Type<'a, 'src>>>,
        pos: CodePlace,
    },
    Tuple {
        ty: Vec<Box<Type<'a, 'src>>>,
        pos: CodePlace,
    },
    Array {
        size: Option<&'a Node<'a, 'src>>,
        arrtype: Box<Type<'a, 'src>>,
        pos: CodePlace,
    },
    Slice {
        slicetype: Box<Type<'a, 'src>>,
        pos: CodePlace,
    },
    Pointer {
        ty: Box<Type<'a, 'src>>,
        pos: CodePlace,
    },
    Module {
        modtype: Box<Type<'a, 'src>>,
        modfield: &'src str,
        pos: CodePlace,
    },
    Optional {
        ty: Box<Type<'a, 'src>>,
        pos: CodePlace,
    },
    FunctionPointer {
        returntype: Box<Type<'a, 'src>>,
        parameters: Vec<Type<'a, 'src>>,
        pos: CodePlace,
    },
    Unit(CodePlace),
    Never(CodePlace),
}

#[derive(Hash, Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParserError {
    UnexpectedToken,
    NoToken,
    UnclosedParenthesis,
    UnclosedCurlyBracket,
    UnclosedSquareBracket,
    UnexpectedField,
    FieldUsedAgain,
    MissingField,
    ExpectedSemicolon,
    UnexpectedMatchType,
    InclusiveRangeWithNoEnd,
}

#[derive(Debug, PartialEq, Clone)]
pub enum MatchType<'a, 'src> {
    SingleMatch {
        matched: &'a Node<'a, 'src>,
        pos: CodePlace,
    },
    MultipleMatch {
        matched: Vec<Box<MatchType<'a, 'src>>>,
        pos: CodePlace,
    },
    RangeMatch {
        begin: Option<&'a Node<'a, 'src>>,
        end: Option<&'a Node<'a, 'src>>,
        inclusive: bool,
        pos: CodePlace,
    },
    AnyMatch(CodePlace),
}

#[derive(Debug, PartialEq, Clone)]
pub enum AttemptType<'src> {
    ValueMatch(Option<&'src str>),
    FailMatch(Option<&'src str>),
    NullMatch,
    AnyMatch,
}

impl<'a, 'src> Node<'a, 'src> {
    pub fn travel<F, G>(
        &'a self,
        fnc: &mut F,
        cond: &mut G,
        parent: Option<&'a Self>,
        recursionlevel: u64,
    ) where
        F: FnMut(&'a Node<'a, 'src>, Option<&'a Self>, u64),
        G: FnMut(&'a Node<'a, 'src>, Option<&'a Self>, u64) -> bool,
    {
        if cond(self, parent, recursionlevel) {
            fnc(self, parent, recursionlevel);
        }

        match self {
            Node::Stmt(Stmt::Const { value, .. }) if value.is_some() => {
                value
                    .unwrap()
                    .travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Stmt(Stmt::Mut { value, .. }) if value.is_some() => {
                value
                    .unwrap()
                    .travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Stmt(Stmt::While {
                cond: loopcond,
                body,
                ..
            }) => {
                loopcond.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                body.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Stmt(Stmt::For {
                init,
                cond: loopcond,
                update,
                body,
                ..
            }) => {
                if let Some(n) = init {
                    n.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }

                if let Some(n) = loopcond {
                    n.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }

                if let Some(n) = update {
                    n.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }

                body.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Stmt(Stmt::Foreach { iter, body, .. }) => {
                iter.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                body.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Stmt(Stmt::FunctionDefinition { body, .. }) => {
                body.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Stmt(Stmt::Struct {
                methods, overloads, ..
            })
            | Node::Stmt(Stmt::Enum {
                methods, overloads, ..
            }) => {
                for method in methods {
                    method.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }

                for overload in overloads {
                    overload.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }
            }
            Node::Stmt(Stmt::Defer { stmt, .. }) => {
                stmt.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Stmt(Stmt::Overload { block, .. }) => {
                block.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Stmt(Stmt::ExprStmt { stmt, .. }) => {
                stmt.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::Block { expr, .. }) => {
                for i in expr {
                    i.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }
            }
            Node::Expr(Expr::Tuple { expr, .. }) => {
                for i in expr {
                    i.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }
            }
            Node::Expr(Expr::If {
                condition,
                then,
                elsebranch,
                ..
            }) => {
                condition.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                then.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                if let Some(n) = elsebranch {
                    n.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }
            }
            Node::Expr(Expr::Call { func, args, .. }) => {
                func.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                for arg in args {
                    arg.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }
            }
            Node::Expr(Expr::New { ty, .. }) => match ty {
                Either::Right(n) => n.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1),
                _ => (),
            },
            Node::Expr(Expr::StructObj {
                structobj, fields, ..
            }) => {
                structobj.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                for field in fields {
                    field
                        .1
                        .travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }
            }
            Node::Expr(Expr::Member { obj, .. }) => {
                obj.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::IncrementPrefix { expr, .. }) => {
                expr.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::IncrementPostfix { expr, .. }) => {
                expr.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::DecrementPrefix { expr, .. }) => {
                expr.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::DecrementPostfix { expr, .. }) => {
                expr.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::Array { expr, .. }) => {
                for i in expr {
                    i.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }
            }
            Node::Expr(Expr::Move { expr, .. }) => {
                expr.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::Index { obj, index, .. }) => {
                obj.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                index.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::Dereference { expr, .. }) => {
                expr.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::Attempt {
                value, attempts, ..
            }) => {
                value.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                for attempt in attempts {
                    attempt
                        .1
                        .travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }
            }
            Node::Expr(Expr::Return { expr, .. }) => {
                expr.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::Match { value, matches, .. }) => {
                value.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                for matched in matches {
                    matched
                        .1
                        .travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                }
            }
            Node::Expr(Expr::Free { expr, .. }) => {
                expr.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::Yield { expr, .. }) => {
                expr.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::Binary { left, right, .. }) => {
                left.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
                right.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            Node::Expr(Expr::Unary { expr, .. }) => {
                expr.travel(&mut *fnc, &mut *cond, Some(self), recursionlevel + 1);
            }
            _ => (),
        }
    }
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

fn skip_next<'src>(tokens: &[Token<'src>], tokentypes: &[TokenType<'src>]) -> usize {
    let mut i = 0;
    loop {
        if i >= tokens.len() {
            break i;
        } else if !tokentypes.contains(&tokens[i].toktype) {
            i += 1;
        } else {
            break i;
        }
    }
}

fn parse_type<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(Type<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    let mut parsedtype: Option<Type<'a, 'src>> = None;
    let mut tokprog = 1;
    let name: Option<&'src str> = match tokens[0].toktype {
        TokenType::Ident(s) => Some(s),
        TokenType::Keyword(s) if s == "never" => {
            return Ok((Type::Never(tokens[0].place), 1));
        }
        TokenType::Keyword(s) if s == "fn" => {
            tokprog = 2;
            match *gettok!(tokens, 1) {
                TokenType::Operator(s) if s == "<" => (),
                _ => errs.push((ParserError::UnexpectedToken, tokens[1].place)),
            }

            let returntype = parse_type(arena, &tokens[tokprog..]);
            let returnty_tokprog = match returntype {
                Ok(ref s) => s.1,
                Err(ref e) => {
                    errs.extend(e.iter().copied());
                    skip_next(tokens, &[TokenType::Comma, TokenType::LeftParenthesis])
                }
            };
            tokprog += returnty_tokprog;

            match *gettok!(tokens, tokprog) {
                TokenType::LeftParenthesis => tokprog += 1,
                _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
            }

            let mut fp_parts: Vec<Type<'a, 'src>> = Vec::new();

            while *gettok!(tokens, tokprog) != TokenType::RightParenthesis {
                let fp_ty = parse_type(arena, &tokens[tokprog..]);

                match fp_ty {
                    Ok(s) => {
                        tokprog += s.1;
                        fp_parts.push(s.0);
                    }
                    Err(e) => {
                        errs.extend(e.iter().copied());
                        tokprog +=
                            skip_next(tokens, &[TokenType::Comma, TokenType::RightParenthesis]);
                    }
                }

                match *gettok!(tokens, tokprog) {
                    TokenType::Comma => tokprog += 1,
                    TokenType::RightParenthesis => (),
                    _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
                }
            }

            tokprog += 2;

            match *gettok!(tokens, tokprog - 1) {
                TokenType::Operator(s) if s == ">" => (),
                _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog - 1].place)),
            }

            if let Ok(r) = returntype {
                parsedtype = Some(Type::FunctionPointer {
                    returntype: Box::new(r.0),
                    parameters: fp_parts,
                    pos: tokens[0].place,
                });
            }

            None
        }
        TokenType::LeftParenthesis => {
            let mut types: Vec<Box<Type<'a, 'src>>> = Vec::new();
            while *gettok!(tokens, tokprog) != TokenType::RightParenthesis {
                let ty = parse_type(arena, &tokens[tokprog..]);
                let ty_tokprog = if ty.is_err() {
                    errs.extend(ty.as_ref().unwrap_err().iter().copied());
                    skip_next(tokens, &[TokenType::Comma, TokenType::RightParenthesis])
                } else {
                    ty.as_ref().unwrap().1
                };
                tokprog += ty_tokprog;
                if ty.is_ok() {
                    types.push(Box::new(ty.unwrap().0));
                }
                match *gettok!(tokens, tokprog) {
                    TokenType::Comma => (),
                    TokenType::RightParenthesis => break,
                    _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
                }
                tokprog += 1;
            }
            parsedtype = Some(if types.len() == 0 {
                Type::Unit(tokens[0].place)
            } else {
                Type::Tuple {
                    ty: types,
                    pos: tokens[0].place,
                }
            });

            tokprog += 1;

            None
        }
        TokenType::LeftSquareBracket => {
            let (arrsize, sztokprog, isslice) = match *gettok!(tokens, tokprog) {
                TokenType::Underscore => (None, 1, false),
                TokenType::Colon => (None, 1, true),
                _ => {
                    let expr = parse_expr(arena, &tokens[tokprog..], 0);
                    let exprtokprog = if expr.is_err() {
                        errs.extend(expr.as_ref().unwrap_err().iter().copied());
                        skip_next(tokens, &[TokenType::RightSquareBracket])
                    } else {
                        expr.as_ref().unwrap().1
                    };
                    if expr.is_err() {
                        (None, exprtokprog, false)
                    } else {
                        (Some(expr.unwrap().0), exprtokprog, false)
                    }
                }
            };
            tokprog += sztokprog;
            match *gettok!(tokens, tokprog) {
                TokenType::RightSquareBracket => (),
                _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
            }
            tokprog += 1;
            let arrtype = parse_type(arena, gettokrange!(tokens, tokprog..));
            let tytokprog = if arrtype.is_err() {
                errs.extend(arrtype.as_ref().unwrap_err().iter().copied());
                skip_next(
                    tokens,
                    &[
                        TokenType::Semicolon,
                        TokenType::Comma,
                        TokenType::RightParenthesis,
                        TokenType::RightSquareBracket,
                        TokenType::RightCurlyBracket,
                    ],
                )
            } else {
                arrtype.as_ref().unwrap().1
            };
            tokprog += tytokprog;
            if arrtype.is_ok() {
                parsedtype = Some(if isslice {
                    Type::Slice {
                        slicetype: Box::new(arrtype.unwrap().0),
                        pos: tokens[0].place,
                    }
                } else {
                    Type::Array {
                        size: arrsize,
                        arrtype: Box::new(arrtype.unwrap().0),
                        pos: tokens[0].place,
                    }
                });
            }

            None
        }
        _ => {
            errs.push((ParserError::UnexpectedToken, tokens[0].place));
            None
        }
    };
    let mut generictype: Option<Vec<Box<Type<'a, 'src>>>> = None;

    if tokens.get(tokprog).is_some() {
        match tokens[tokprog].toktype {
            TokenType::Operator(s) if s == "<" => {
                let mut generictypes = Vec::new();
                let mut i = tokprog + 1;
                while *gettok!(tokens, i) != TokenType::Operator(">") {
                    let generictypeprog = {
                        let gtypename = parse_type(arena, gettokrange!(tokens, i..));
                        if gtypename.is_err() {
                            errs.extend(gtypename.as_ref().unwrap_err().iter().copied());
                            skip_next(tokens, &[TokenType::Operator(">"), TokenType::Comma])
                        } else {
                            let gtypetokprog = gtypename.as_ref().unwrap().1;
                            generictypes.push(Box::new(gtypename.unwrap().0));
                            gtypetokprog
                        }
                    };
                    match *gettok!(tokens, i + generictypeprog) {
                        TokenType::Operator(x) if x == ">" => (),
                        TokenType::Comma => i += 1,
                        _ => {
                            errs.push((
                                ParserError::UnexpectedToken,
                                tokens[i + generictypeprog].place,
                            ));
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

    parsedtype = {
        let mut parsedcur = if errs.len() != 0 {
            None
        } else {
            Some(match name {
                Some(x) => match generictype {
                    Some(s) => Type::Generic {
                        genericname: x,
                        generictype: s,
                        pos: tokens[0].place,
                    },
                    None => Type::Normal {
                        name: x,
                        pos: tokens[0].place,
                    },
                },
                None => parsedtype.unwrap(),
            })
        };

        let tokprog_init = tokprog;

        while let Some(tok) = tokens.get(tokprog) {
            match tok.toktype {
                TokenType::Operator(s) if s == "*" => {
                    if errs.len() == 0 {
                        parsedcur = Some(Type::Pointer {
                            ty: Box::new(parsedcur.unwrap()),
                            pos: tokens[0].place,
                        })
                    }
                }
                TokenType::Operator(s) if s == "?" => {
                    if errs.len() == 0 {
                        parsedcur = Some(Type::Optional {
                            ty: Box::new(parsedcur.unwrap()),
                            pos: tokens[0].place,
                        })
                    }
                }
                TokenType::Dot => {
                    if errs.len() == 0 {
                        parsedcur = Some(Type::Module {
                            modtype: Box::new(parsedcur.unwrap()),
                            modfield: match *gettok!(tokens, tokprog + 1) {
                                TokenType::Ident(s) => s,
                                _ => {
                                    errs.push((
                                        ParserError::UnexpectedToken,
                                        tokens[tokprog + 1].place,
                                    ));
                                    ""
                                }
                            },
                            pos: tokens[0].place,
                        });
                    }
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
    };

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((parsedtype.unwrap(), tokprog))
    }
}

fn parse_generic<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(Vec<(&'src str, Vec<Type<'a, 'src>>)>, usize), Vec<(ParserError, CodePlace)>> {
    let mut generics: Vec<(&'src str, Vec<Type<'a, 'src>>)> = Vec::new();
    let mut tokprog = 1;
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    let mut genericname: Option<&'src str> = None;

    while tokprog < tokens.len() {
        let mut generictypes: Vec<Type<'a, 'src>> = Vec::new();
        match *gettok!(tokens, tokprog) {
            TokenType::Ident(s) => {
                tokprog += 1;
                genericname = Some(s)
            }
            TokenType::LeftCurlyBracket => break,
            _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
        }

        if tokprog < tokens.len() {
            match tokens[tokprog].toktype {
                TokenType::LeftCurlyBracket => (),
                TokenType::Comma => tokprog += 1,
                TokenType::Colon => {
                    let mut generictype: Type<'a, 'src>;
                    let mut typetokprog;

                    tokprog += 1;
                    loop {
                        match parse_type(arena, gettokrange!(tokens, tokprog..)) {
                            Ok(n) => (generictype, typetokprog) = n,
                            Err(e) => {
                                errs.extend((&e).iter().copied());
                                skip_next(tokens, &[TokenType::Comma, TokenType::LeftCurlyBracket]);
                                continue;
                            }
                        }
                        generictypes.push(generictype);
                        tokprog += typetokprog;
                        if tokprog < tokens.len() {
                            match tokens[tokprog].toktype {
                                TokenType::Comma => tokprog += 1,
                                _ => break,
                            }
                        } else {
                            break;
                        }
                    }
                }
                _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
            }
        }

        if let Some(s) = genericname {
            generics.push((s, generictypes));
        }
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((generics, tokprog))
    }
}

fn parse_function<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
    ispublic: bool,
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    let mut tokprog = 3;
    let funcname = match *gettok!(tokens, 1) {
        TokenType::Ident(s) => Some(s),
        _ => {
            errs.push((ParserError::UnexpectedToken, tokens[1].place));
            None
        }
    };
    let mut arguments: Vec<(&'src str, Type<'a, 'src>)> = Vec::new();
    let mut generics: Vec<(&'src str, Vec<Type<'a, 'src>>)> = Vec::new();
    let mut return_type_given = true;

    match *gettok!(tokens, 2) {
        TokenType::LeftParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[2].place)),
    }

    while !matches!(
        *gettokerr!(tokens, tokprog, ParserError::UnclosedParenthesis),
        TokenType::RightParenthesis
    ) {
        let argname = match tokens[tokprog].toktype {
            TokenType::Ident(s) => Some(s),
            _ => {
                errs.push((ParserError::UnexpectedToken, tokens[tokprog].place));
                tokprog -= 1;
                None
            }
        };

        match *gettok!(tokens, tokprog + 1) {
            TokenType::Colon => (),
            _ if argname == Some("self") => tokprog -= 2,
            _ => {
                errs.push((ParserError::UnexpectedToken, tokens[tokprog + 1].place));
                tokprog -= 1;
            }
        }

        let argtype = parse_type(arena, gettokrange!(tokens, tokprog + 2..));
        let typetokprog = if argtype.is_err() {
            tokprog -= 1;
            errs.extend(argtype.as_ref().unwrap_err().iter().copied());
            skip_next(tokens, &[TokenType::Comma, TokenType::RightParenthesis])
        } else {
            argtype.as_ref().unwrap().1
        };

        match gettok!(tokens, tokprog + typetokprog + 2) {
            TokenType::Comma => tokprog += 1,
            TokenType::RightParenthesis => (),
            _ => {
                errs.push((
                    ParserError::UnexpectedToken,
                    tokens[tokprog + typetokprog + 2].place,
                ));
                tokprog -= 1;
            }
        }

        if argname.is_some() && argtype.is_ok() {
            arguments.push((argname.unwrap(), argtype.unwrap().0));
        }
        tokprog += typetokprog + 2;
    }

    match *gettok!(tokens, tokprog + 1) {
        TokenType::Arrow => (),
        _ => {
            tokprog -= 2;
            return_type_given = false;
        }
    }

    let (returntype, returntypetokprog) = if return_type_given {
        let returntype = parse_type(arena, gettokrange!(tokens, tokprog + 2..));
        let rttokprog = if returntype.is_err() {
            errs.extend(returntype.as_ref().unwrap_err().iter().copied());
            skip_next(tokens, &[TokenType::LeftCurlyBracket])
        } else {
            returntype.as_ref().unwrap().1
        };
        if returntype.is_ok() {
            (Some(returntype.unwrap().0), rttokprog)
        } else {
            (None, rttokprog)
        }
    } else {
        (None, 1)
    };
    tokprog += returntypetokprog - 1;

    let (body, tokprog2) = match *gettok!(tokens, tokprog + 3) {
        TokenType::LeftCurlyBracket => {
            tokprog += 3;
            let b = parse_stmt_group(arena, gettokrange!(tokens, tokprog..));
            if b.is_err() {
                errs.extend(b.as_ref().unwrap_err().iter().copied());
                (None, skip_next(tokens, &[TokenType::RightCurlyBracket]))
            } else {
                let tokprog2 = b.as_ref().unwrap().1;
                (Some(b.unwrap().0), tokprog2)
            }
        }
        TokenType::Keyword(s) if s == "generic" => {
            match parse_generic(arena, gettokrange!(tokens, tokprog + 3..)) {
                Ok(n) => {
                    tokprog += n.1 + 3;
                    generics = n.0;
                    let b = parse_stmt_group(arena, gettokrange!(tokens, tokprog..));
                    if b.is_err() {
                        errs.extend(b.as_ref().unwrap_err().iter().copied());
                        (None, skip_next(tokens, &[TokenType::RightCurlyBracket]))
                    } else {
                        let tokprog2 = b.as_ref().unwrap().1;
                        (Some(b.unwrap().0), tokprog2)
                    }
                }
                Err(e) => {
                    errs.extend((&e).iter().copied());
                    (None, 0)
                }
            }
        }
        _ => {
            errs.push((ParserError::UnexpectedToken, tokens[tokprog + 3].place));
            (None, 0)
        }
    };

    tokprog += tokprog2;

    match *gettok!(tokens, tokprog) {
        TokenType::RightCurlyBracket => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((
            arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: funcname.unwrap(),
                arguments: arguments,
                returntype: returntype,
                body: body.unwrap(),
                ispublic: ispublic,
                generics: generics,
                pos: tokens[0].place,
            })),
            tokprog + 1,
        ))
    }
}

fn parse_variable<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
    ispublic: bool,
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    let is_mutable = match tokens[0].toktype {
        TokenType::Keyword(s) if s == "mut" => true,
        _ => false,
    };
    let mut val_provided = false;

    let varname = match *gettok!(tokens, 1) {
        TokenType::Ident(ref s) => Some(s),
        _ => {
            errs.push((ParserError::UnexpectedToken, tokens[1].place));
            None
        }
    };

    match *gettok!(tokens, 2) {
        TokenType::Colon => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[2].place)),
    }

    let vartype = parse_type(arena, gettokrange!(tokens, 3..));
    let tokprog_vartype = if vartype.is_err() {
        errs.extend(vartype.as_ref().unwrap_err().iter().copied());
        skip_next(tokens, &[TokenType::Operator("="), TokenType::Semicolon]) - 2
    } else {
        vartype.as_ref().unwrap().1
    };

    match *gettok!(tokens, tokprog_vartype + 3) {
        TokenType::Operator(s) if s == "=" => val_provided = true,
        TokenType::Semicolon => (),
        _ => {
            errs.push((
                ParserError::UnexpectedToken,
                tokens[tokprog_vartype + 3].place,
            ));
        }
    }

    let mut val: Option<&'a Node> = None;
    let mut tok_prog = tokprog_vartype + 4;

    if val_provided {
        let expr = parse_expr(arena, gettokrange!(tokens, tok_prog..), 0);
        tok_prog += if expr.is_err() {
            errs.extend(expr.as_ref().unwrap_err().iter().copied());
            skip_next(tokens, &[TokenType::Semicolon])
        } else {
            expr.as_ref().unwrap().1
        };
        val = expr.map(|x| x.0).ok();

        match *gettok!(tokens, tok_prog) {
            TokenType::Semicolon => tok_prog += 1,
            _ => errs.push((ParserError::UnexpectedToken, tokens[tok_prog].place)),
        }
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        let final_ast = if is_mutable {
            arena.alloc(Node::Stmt(Stmt::Mut {
                name: varname.unwrap(),
                vartype: vartype.unwrap().0,
                value: val,
                ispublic: ispublic,
                pos: tokens[0].place,
            }))
        } else {
            arena.alloc(Node::Stmt(Stmt::Const {
                name: varname.unwrap(),
                vartype: vartype.unwrap().0,
                value: val,
                ispublic: ispublic,
                pos: tokens[0].place,
            }))
        };

        Ok((final_ast, tok_prog))
    }
}

fn parse_while<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    match *gettok!(tokens, 1) {
        TokenType::LeftParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[1].place)),
    }

    let output = parse_expr(arena, gettokrange!(tokens, 1..), 0);
    let mut tokprog = if output.is_err() {
        errs.extend(output.as_ref().unwrap_err().iter().copied());
        skip_next(tokens, &[TokenType::LeftCurlyBracket])
    } else {
        output.as_ref().unwrap().1
    } + 1;

    match *gettok!(tokens, tokprog) {
        TokenType::LeftCurlyBracket => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
    }

    let body = parse_stmt_group(arena, &tokens[tokprog..]);

    tokprog += if body.is_err() {
        errs.extend(body.as_ref().unwrap_err().iter().copied());
        skip_next(tokens, &[TokenType::RightCurlyBracket])
    } else {
        body.as_ref().unwrap().1
    };

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((
            arena.alloc(Node::Stmt(Stmt::While {
                cond: output.unwrap().0,
                body: body.unwrap().0,
                pos: tokens[0].place,
            })),
            tokprog + 1,
        ))
    }
}

fn parse_for<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    match *gettok!(tokens, 1) {
        TokenType::LeftParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[1].place)),
    }

    let (init, mut tokprog_init): (Option<&'a Node>, usize) = match *gettok!(tokens, 2) {
        TokenType::Semicolon => (None, 3),
        TokenType::Keyword(x) if x == "const" || x == "mut" => {
            let expr = parse_variable(arena, &tokens[2..], false);
            if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                (None, skip_next(tokens, &[TokenType::Semicolon]))
            } else {
                let tokprog_init = expr.as_ref().unwrap().1;
                (Some(expr.as_ref().unwrap().0), tokprog_init - 1)
            }
        }
        _ => {
            let expr = parse_expr(arena, &tokens[2..], 0);
            if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                (None, skip_next(tokens, &[TokenType::Semicolon]))
            } else {
                let tokprog_init = expr.as_ref().unwrap().1;
                (Some(expr.as_ref().unwrap().0), tokprog_init)
            }
        }
    };

    if init.is_some() {
        match *gettok!(tokens, tokprog_init + 2) {
            TokenType::Semicolon => (),
            _ => {
                errs.push((ParserError::UnexpectedToken, tokens[tokprog_init + 2].place));
            }
        }
        tokprog_init += 3;
    }

    let (cond, mut tokprog_cond): (Option<&'a Node>, usize) = match *gettok!(tokens, tokprog_init) {
        TokenType::Semicolon => (None, 1),
        _ => {
            let expr = parse_expr(arena, &tokens[tokprog_init..], 0);
            if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                (None, skip_next(tokens, &[TokenType::Semicolon]))
            } else {
                let tokprog_cond = expr.as_ref().unwrap().1;
                (Some(expr.unwrap().0), tokprog_cond)
            }
        }
    };

    if cond.is_some() {
        match *gettok!(tokens, tokprog_init + tokprog_cond) {
            TokenType::Semicolon => (),
            _ => {
                errs.push((
                    ParserError::UnexpectedToken,
                    tokens[tokprog_init + tokprog_cond].place,
                ));
            }
        }

        tokprog_cond += 1;
    }

    let (update, mut tokprog_update): (Option<&'a Node>, usize) =
        match *gettok!(tokens, tokprog_init + tokprog_cond) {
            TokenType::Semicolon => (None, 1),
            _ => {
                let expr = parse_expr(arena, &tokens[tokprog_init + tokprog_cond..], 0);
                if expr.is_err() {
                    errs.extend(expr.as_ref().unwrap_err().iter().copied());
                    (None, skip_next(tokens, &[TokenType::Semicolon]))
                } else {
                    let tokprog_update = expr.as_ref().unwrap().1;
                    (Some(expr.unwrap().0), tokprog_update)
                }
            }
        };

    if update.is_some() {
        match *gettok!(tokens, tokprog_init + tokprog_cond + tokprog_update) {
            TokenType::Semicolon => (),
            _ => {
                errs.push((
                    ParserError::UnexpectedToken,
                    tokens[tokprog_init + tokprog_cond + tokprog_update].place,
                ));
            }
        }

        tokprog_update += 1;
    }

    match *gettok!(tokens, tokprog_init + tokprog_cond + tokprog_update) {
        TokenType::RightParenthesis => (),
        _ => {
            errs.push((
                ParserError::UnexpectedToken,
                tokens[tokprog_init + tokprog_cond + tokprog_update].place,
            ));
        }
    }

    let body = match *gettok!(tokens, tokprog_init + tokprog_cond + tokprog_update + 1) {
        TokenType::LeftCurlyBracket => {
            let expr = parse_expr(
                arena,
                &tokens[tokprog_init + tokprog_cond + tokprog_update + 1..],
                0,
            );
            if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                (None, 0)
            } else {
                let bodytokprog = expr.as_ref().unwrap().1;
                (Some(expr.unwrap().0), bodytokprog)
            }
        }
        _ => {
            errs.push((
                ParserError::UnexpectedToken,
                tokens[tokprog_init + tokprog_cond + tokprog_update + 1].place,
            ));
            (None, 0)
        }
    };
    let tokprog_body = if body.0.is_none() {
        skip_next(tokens, &[TokenType::RightCurlyBracket])
            - tokprog_init
            - tokprog_cond
            - tokprog_update
            - 1
    } else {
        body.1
    };

    match *gettok!(
        tokens,
        tokprog_init + tokprog_cond + tokprog_update + tokprog_body
    ) {
        TokenType::RightCurlyBracket => (),
        _ => {
            errs.push((
                ParserError::UnexpectedToken,
                tokens[tokprog_init + tokprog_cond + tokprog_update + tokprog_body].place,
            ));
        }
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((
            arena.alloc(Node::Stmt(Stmt::For {
                init: init,
                cond: cond,
                update: update,
                body: body.0.unwrap(),
                pos: tokens[0].place,
            })),
            tokprog_init + tokprog_cond + tokprog_update + tokprog_body + 1,
        ))
    }
}

fn parse_foreach<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    match *gettok!(tokens, 1) {
        TokenType::LeftParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[1].place)),
    }

    let var = match *gettok!(tokens, 2) {
        TokenType::Ident(s) => Some(s),
        _ => {
            errs.push((ParserError::UnexpectedToken, tokens[2].place));
            None
        }
    };

    match *gettok!(tokens, 3) {
        TokenType::Colon => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[3].place)),
    }

    let vartype = parse_type(arena, gettokrange!(tokens, 4..));
    let mut tokprog = if vartype.is_err() {
        errs.extend(vartype.as_ref().unwrap_err().iter().copied());
        skip_next(tokens, &[TokenType::RightParenthesis])
    } else {
        vartype.as_ref().unwrap().1
    };

    tokprog += 4;

    match *gettok!(tokens, tokprog) {
        TokenType::Keyword(s) if s == "in" => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
    }

    let iter = parse_expr(arena, gettokrange!(tokens, tokprog + 1..), 0);
    let tokprog_iter = if iter.is_err() {
        errs.extend(iter.as_ref().unwrap_err().iter().copied());
        skip_next(tokens, &[TokenType::RightParenthesis])
    } else {
        iter.as_ref().unwrap().1
    };

    match *gettok!(tokens, tokprog_iter + tokprog + 1) {
        TokenType::RightParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[6].place)),
    }

    let expr = match *gettok!(tokens, tokprog_iter + tokprog + 2) {
        TokenType::LeftCurlyBracket => parse_expr(arena, &tokens[tokprog_iter + tokprog + 2..], 0),
        _ => Err(vec![(
            ParserError::UnexpectedToken,
            tokens[tokprog_iter + tokprog + 2].place,
        )]),
    };
    let tokprog = if expr.is_err() {
        errs.extend(expr.as_ref().unwrap_err().iter().copied());
        tokprog + tokprog_iter + 2 + skip_next(tokens, &[TokenType::RightCurlyBracket])
    } else {
        tokprog + tokprog_iter + 2 + expr.as_ref().unwrap().1
    };

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((
            arena.alloc(Node::Stmt(Stmt::Foreach {
                variable: var.unwrap(),
                vartype: vartype.unwrap().0,
                iter: iter.unwrap().0,
                body: expr.unwrap().0,
                pos: tokens[0].place,
            })),
            tokprog,
        ))
    }
}

fn parse_overload<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
    ispublic: bool,
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    let op = match tokens[0].toktype {
        TokenType::Operator(op) => Some(op),
        _ => {
            errs.push((ParserError::UnexpectedToken, tokens[0].place));
            None
        }
    };
    let mut other: Option<(&'src str, Type<'a, 'src>)> = None;

    match *gettok!(tokens, 1) {
        TokenType::LeftParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[1].place)),
    }

    let selfarg = parse_type(arena, gettokrange!(tokens, 2..));
    let mut tokprog = if selfarg.is_err() {
        errs.extend(selfarg.as_ref().unwrap_err().iter().copied());
        skip_next(tokens, &[TokenType::Comma])
    } else {
        selfarg.as_ref().unwrap().1
    };
    tokprog += 2;

    match *gettok!(tokens, tokprog) {
        TokenType::Comma => 'other_parsing: {
            let othername = match *gettok!(tokens, tokprog + 1) {
                TokenType::Ident(s) => s,
                _ => {
                    errs.push((ParserError::UnexpectedToken, tokens[tokprog + 1].place));
                    break 'other_parsing;
                }
            };

            match *gettok!(tokens, tokprog + 2) {
                TokenType::Colon => (),
                _ => {
                    errs.push((ParserError::UnexpectedToken, tokens[tokprog + 2].place));
                }
            }

            let othertype = parse_type(arena, gettokrange!(tokens, tokprog + 3..));
            let othertokprog = if othertype.is_err() {
                errs.extend(othertype.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &[TokenType::RightParenthesis])
            } else {
                othertype.as_ref().unwrap().1
            };
            let Ok(othertype_unwrapped) = othertype else {
                break 'other_parsing;
            };
            tokprog += othertokprog + 3;
            other = Some((othername, othertype_unwrapped.0));

            match *gettok!(tokens, tokprog) {
                TokenType::RightParenthesis => (),
                _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog - 1].place)),
            }
        }
        TokenType::RightParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
    }

    tokprog += 1;

    let returntype: Option<Type<'a, 'src>> = match *gettok!(tokens, tokprog) {
        TokenType::Arrow => {
            let returntype = parse_type(arena, gettokrange!(tokens, tokprog + 1..));
            let rtytokprog = if returntype.is_err() {
                errs.extend(returntype.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &[TokenType::LeftCurlyBracket])
            } else {
                returntype.as_ref().unwrap().1
            };
            tokprog += rtytokprog + 1;

            match *gettok!(tokens, tokprog) {
                TokenType::LeftCurlyBracket => (),
                _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
            }

            returntype.map(|x| x.0).ok()
        }
        TokenType::LeftCurlyBracket => None,
        _ => {
            errs.push((ParserError::UnexpectedToken, tokens[tokprog + 1].place));
            None
        }
    };

    let block = parse_expr(arena, gettokrange!(tokens, tokprog..), 0);
    let blocktokprog = if block.is_err() {
        errs.extend(block.as_ref().unwrap_err().iter().copied());
        skip_next(tokens, &[TokenType::RightCurlyBracket])
    } else {
        block.as_ref().unwrap().1
    };
    tokprog += blocktokprog;

    Ok((
        arena.alloc(Node::Stmt(Stmt::Overload {
            op: op.unwrap(),
            selfarg: selfarg.unwrap().0,
            other: other,
            returntype: returntype,
            block: block.unwrap().0,
            ispublic: ispublic,
            pos: tokens[0].place,
        })),
        tokprog + 1,
    ))
}

fn parse_struct<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
    ispublic: bool,
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut tokprog = 3;
    let structname = match *gettok!(tokens, 1) {
        TokenType::Ident(s) => s,
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[1].place)]),
    };
    let mut fields: Vec<(&'src str, Type, bool)> = Vec::new();
    let mut methods: Vec<&'a Node<'a, 'src>> = Vec::new();
    let mut overloads: Vec<&'a Node<'a, 'src>> = Vec::new();
    let mut generics: Option<Vec<(&'src str, Vec<Type<'a, 'src>>)>> = None;

    match *gettok!(tokens, 2) {
        TokenType::LeftCurlyBracket => (),
        TokenType::Keyword(s) if s == "generic" => {
            let generic = parse_generic(arena, gettokrange!(tokens, 2..))?;

            tokprog += generic.1;
            generics = Some(generic.0);
        }
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[2].place)]),
    }

    while *gettok!(tokens, tokprog) != TokenType::RightCurlyBracket {
        let fieldname;
        let mut is_public = false;
        match *gettok!(tokens, tokprog) {
            TokenType::Keyword(s) if s == "pub" => {
                is_public = true;
                tokprog += 1;
            }
            TokenType::Keyword(_) | TokenType::Ident(_) => (),
            _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
        }

        match *gettok!(tokens, tokprog) {
            TokenType::Ident(s) => fieldname = s,
            TokenType::Keyword(s) if s == "fn" => {
                let fnc = parse_function(arena, &tokens[tokprog..], is_public)?;
                tokprog += fnc.1;
                methods.push(fnc.0);
                continue;
            }
            TokenType::Keyword(s) if s == "operator" => {
                let fnc = parse_overload(arena, gettokrange!(tokens, tokprog + 1..), is_public)?;
                tokprog += fnc.1;
                overloads.push(fnc.0);
                continue;
            }
            _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
        }

        match *gettok!(tokens, tokprog + 1) {
            TokenType::Colon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog + 1].place,
                )])
            }
        }
        let (fieldtype, typetokprog) = parse_type(arena, gettokrange!(tokens, tokprog + 2..))?;

        tokprog += typetokprog;

        match *gettok!(tokens, tokprog + 2) {
            TokenType::Semicolon => (),
            _ => {
                return Err(vec![(
                    ParserError::UnexpectedToken,
                    tokens[tokprog + 2].place,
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
            methods: methods,
            overloads: overloads,
            ispublic: ispublic,
            generics: generics.unwrap_or_else(Vec::new),
            pos: tokens[0].place,
        })),
        tokprog,
    ))
}

fn parse_return<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let expr = parse_expr(arena, gettokrange!(tokens, 1..), 0)?;
    Ok((
        arena.alloc(Node::Expr(Expr::Return {
            expr: expr.0,
            pos: tokens[0].place,
        })),
        expr.1,
    ))
}

fn parse_defer<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let (expr, mut exprtokprog) = parse_expr(arena, gettokrange!(tokens, 1..), 0)?;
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
    Ok((
        arena.alloc(Node::Stmt(Stmt::Defer {
            stmt: expr,
            pos: tokens[0].place,
        })),
        exprtokprog + 1,
    ))
}

fn parse_free<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let (expr, exprtokprog) = parse_expr(arena, gettokrange!(tokens, 1..), 0)?;

    Ok((
        arena.alloc(Node::Expr(Expr::Free {
            expr: expr,
            pos: tokens[0].place,
        })),
        exprtokprog,
    ))
}

fn parse_yield<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let (expr, exprtokprog) = parse_expr(arena, gettokrange!(tokens, 1..), 0)?;

    Ok((
        arena.alloc(Node::Expr(Expr::Yield {
            expr: expr,
            pos: tokens[0].place,
        })),
        exprtokprog,
    ))
}

fn parse_stmt_group<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    parse_expr_block(arena, gettokrange!(tokens, 1..))
}

fn parse_enum<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
    ispublic: bool,
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let enumname = match *gettok!(tokens, 1) {
        TokenType::Ident(s) => s,
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[1].place)]),
    };

    match *gettok!(tokens, 2) {
        TokenType::Colon => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[2].place)]),
    }

    let (enumtype, mut tokprog) = parse_type(arena, gettokrange!(tokens, 3..))?;
    tokprog += 3;
    match *gettok!(tokens, tokprog) {
        TokenType::LeftCurlyBracket => (),
        _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
    }
    tokprog += 1;

    let mut endedcorrectly = false;
    let mut fields = Vec::new();
    let mut methods = Vec::new();
    let mut overloads = Vec::new();
    while let Some(tok) = tokens.get(tokprog) {
        let fieldname = match tok.toktype {
            TokenType::Ident(s) => s,
            TokenType::Keyword(s) if s == "fn" || s == "operator" || s == "pub" => {
                let is_public = if s == "pub"
                    && (match *gettok!(tokens, tokprog + 1) {
                        TokenType::Keyword(n) if n == "fn" || n == "operator" => {
                            tokprog += 1;
                            true
                        }
                        _ => {
                            return Err(vec![(
                                ParserError::UnexpectedToken,
                                tokens[tokprog + 1].place,
                            )])
                        }
                    }) {
                    true
                } else {
                    false
                };
                let n = match *gettok!(tokens, tokprog) {
                    TokenType::Keyword(n) => n,
                    _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
                };
                tokprog += if n == "fn" {
                    let fnc = parse_function(arena, &tokens[tokprog..], is_public)?;
                    methods.push(fnc.0);
                    fnc.1
                } else if n == "operator" {
                    let overload =
                        parse_overload(arena, gettokrange!(tokens, tokprog + 1..), is_public)?;
                    overloads.push(overload.0);
                    overload.1
                } else {
                    return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]);
                };

                continue;
            }
            TokenType::RightCurlyBracket => {
                endedcorrectly = true;
                break;
            }
            _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
        };

        let fieldval = match *gettok!(tokens, tokprog + 1) {
            TokenType::Operator(x) if x == "=" => {
                let fieldval = parse_expr(arena, gettokrange!(tokens, tokprog + 2..), 0)?;
                tokprog += fieldval.1 + 2;
                Some(fieldval.0)
            }
            _ => {
                tokprog += 1;
                None
            }
        };

        match *gettok!(tokens, tokprog) {
            TokenType::Comma => tokprog += 1,
            TokenType::RightCurlyBracket => (),
            TokenType::Keyword(s) if s == "pub" || s == "fn" || s == "operator" => (),
            _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
        }
        fields.push((fieldname, fieldval));
    }

    if !endedcorrectly {
        return Err(vec![(
            ParserError::UnclosedCurlyBracket,
            tokens[tokprog].place,
        )]);
    }

    Ok((
        arena.alloc(Node::Stmt(Stmt::Enum {
            enumname: enumname,
            enumtype: enumtype,
            fields: fields,
            methods: methods,
            overloads: overloads,
            ispublic: ispublic,
            pos: tokens[0].place,
        })),
        tokprog + 1,
    ))
}

fn parse_stmt<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(Vec<&'a Node<'a, 'src>>, usize), Vec<(ParserError, CodePlace)>> {
    let mut asts: Vec<&'a Node> = Vec::new();
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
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
                let stmt = parse_variable(arena, &tokens[i..], ispublic);
                if stmt.is_err() {
                    errs.extend(stmt.unwrap_err());
                    i += skip_next(tokens, &[TokenType::Semicolon]);
                    continue 'stmtloop;
                } else {
                    ispublic = false;
                    stmt.unwrap()
                }
            }
            TokenType::Keyword(s) if s == "fn" => {
                let stmt = parse_function(arena, &tokens[i..], ispublic);
                if stmt.is_err() {
                    errs.extend(stmt.as_ref().unwrap_err().iter().copied());
                    i += skip_next(tokens, &[TokenType::Semicolon]);
                    continue 'stmtloop;
                } else {
                    ispublic = false;
                    stmt.unwrap()
                }
            }
            TokenType::Keyword(s) if s == "while" => {
                let stmt = parse_while(arena, &tokens[i..]);
                if stmt.is_err() {
                    errs.extend(stmt.as_ref().unwrap_err().iter().copied());
                    i += skip_next(tokens, &[TokenType::Semicolon]);
                    continue 'stmtloop;
                } else {
                    stmt.unwrap()
                }
            }
            TokenType::Keyword(s) if s == "for" => {
                let stmt = parse_for(arena, &tokens[i..]);
                if stmt.is_err() {
                    errs.extend(stmt.as_ref().unwrap_err().iter().copied());
                    i += skip_next(tokens, &[TokenType::RightCurlyBracket]);
                    continue 'stmtloop;
                } else {
                    stmt.unwrap()
                }
            }
            TokenType::Keyword(s) if s == "foreach" => {
                let stmt = parse_foreach(arena, &tokens[i..]);
                if stmt.is_err() {
                    errs.extend(stmt.as_ref().unwrap_err().iter().copied());
                    i += skip_next(tokens, &[TokenType::RightCurlyBracket]);
                    continue 'stmtloop;
                } else {
                    stmt.unwrap()
                }
            }
            TokenType::Keyword(s) if s == "struct" => {
                let stmt = parse_struct(arena, &tokens[i..], ispublic);
                if stmt.is_err() {
                    errs.extend(stmt.as_ref().unwrap_err().iter().copied());
                    i += skip_next(tokens, &[TokenType::RightCurlyBracket]);
                    continue 'stmtloop;
                } else {
                    ispublic = false;
                    stmt.unwrap()
                }
            }
            TokenType::Keyword(s) if s == "enum" => {
                let stmt = parse_enum(arena, &tokens[i..], ispublic);
                if stmt.is_err() {
                    errs.extend(stmt.as_ref().unwrap_err().iter().copied());
                    i += skip_next(tokens, &[TokenType::RightCurlyBracket]);
                    continue 'stmtloop;
                } else {
                    ispublic = false;
                    stmt.unwrap()
                }
            }
            TokenType::Keyword(s) if s == "defer" => {
                let stmt = parse_defer(arena, &tokens[i..]);
                if stmt.is_err() {
                    errs.extend(stmt.as_ref().unwrap_err().iter().copied());
                    i += skip_next(
                        tokens,
                        &[TokenType::RightCurlyBracket, TokenType::Semicolon],
                    );
                    continue 'stmtloop;
                } else {
                    stmt.unwrap()
                }
            }
            TokenType::LeftCurlyBracket => {
                let output = parse_stmt_group(arena, &tokens[i..]);
                if output.is_err() {
                    errs.extend(output.as_ref().unwrap_err().iter().copied());
                    i += skip_next(tokens, &[TokenType::RightCurlyBracket]);
                    continue 'stmtloop;
                } else {
                    let tokprog = output.as_ref().unwrap().1;
                    let e = arena.alloc(Node::Stmt(Stmt::ExprStmt {
                        stmt: output.unwrap().0,
                        pos: tokens[0].place,
                    }));
                    (&*e, tokprog)
                }
            }
            TokenType::RightCurlyBracket => break,
            _ => {
                let expr = parse_expr(&arena, &tokens[i..], 0);
                if expr.is_err() {
                    errs.extend(expr.as_ref().unwrap_err().iter().copied());
                    i += skip_next(
                        &tokens[i..],
                        &[TokenType::Semicolon, TokenType::RightCurlyBracket],
                    ) + 1;
                    continue 'stmtloop;
                } else {
                    let mut tokprog = expr.as_ref().unwrap().1;
                    let e = arena.alloc(Node::Stmt(Stmt::ExprStmt {
                        stmt: expr.as_ref().unwrap().0,
                        pos: tokens[i].place,
                    }));
                    if expr_require_semicolon(expr.as_ref().unwrap().0) {
                        match *gettok!(tokens, tokprog + i) {
                            TokenType::Semicolon => tokprog += 1,
                            _ => {
                                errs.push((
                                    ParserError::ExpectedSemicolon,
                                    tokens[tokprog + i].place,
                                ));
                            }
                        }
                    }
                    (&*e, tokprog)
                }
            }
        };

        asts.push(n);
        i += tok_prog;
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((asts, i))
    }
}

pub fn parse<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &Vec<Token<'src>>,
) -> Result<Vec<&'a Node<'a, 'src>>, Vec<(ParserError, CodePlace)>> {
    Ok(parse_stmt(arena, tokens)?.0)
}

fn is_nud(s: &str) -> bool {
    s == "-" || s == "!" || s == "~" || s == "&" || s == "?"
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
    s == "." || s == "(" || s == "[" || s == "->" || s == "++" || s == "--" || s == "{"
}

fn expr_require_semicolon<'a, 'src>(s: &'a Node<'a, 'src>) -> bool {
    match s {
        Node::Expr(Expr::If { .. })
        | Node::Expr(Expr::Block { .. })
        | Node::Expr(Expr::Match { .. })
        | Node::Expr(Expr::Attempt { .. }) => false,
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
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    'argloop: while *gettok!(tokens, tok_prog) != TokenType::RightParenthesis {
        let (expr, tok_prog2) = match parse_expr(arena, gettokrange!(tokens, tok_prog..), 0) {
            Ok(n) => n,
            Err(x) => {
                errs.extend(x);
                tok_prog += skip_next(tokens, &[TokenType::Comma, TokenType::RightParenthesis]);
                continue 'argloop;
            }
        };
        match *gettok!(tokens, tok_prog + tok_prog2) {
            TokenType::Comma => (),
            TokenType::RightParenthesis => tok_prog -= 1,
            _ => {
                errs.push((
                    ParserError::UnexpectedToken,
                    tokens[tok_prog + tok_prog2].place,
                ));
            }
        }

        arguments.push(expr);
        tok_prog += tok_prog2 + 1;
    }
    tok_prog += 1;

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((
            arena.alloc(Node::Expr(Expr::Call {
                func: fnc,
                args: arguments,
                pos: tokens[0].place,
            })),
            tok_prog - 1,
        ))
    }
}

fn parse_expr_block<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    let group = parse_stmt(arena, tokens);

    let tok_prog = if group.is_err() {
        errs.extend(group.as_ref().unwrap_err().iter().copied());
        skip_next(tokens, &[TokenType::RightCurlyBracket])
    } else {
        group.as_ref().unwrap().1
    };

    match *gettok!(tokens, tok_prog) {
        TokenType::RightCurlyBracket => (),
        _ => errs.push((ParserError::NoToken, tokens[tok_prog].place)),
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((
            arena.alloc(Node::Expr(Expr::Block {
                expr: group.unwrap().0,
                pos: tokens[0].place,
            })),
            tok_prog + 1,
        ))
    }
}

fn parse_expr_group<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    let mut output = match tokens[0].toktype {
        TokenType::RightParenthesis => Ok((
            &*arena.alloc(Node::Expr(Expr::Tuple {
                expr: Vec::new(),
                pos: tokens[0].place,
            })),
            0,
        )),
        _ => parse_expr(arena, tokens, 0),
    };
    let mut tok_prog = if output.is_err() {
        errs.extend(output.as_ref().unwrap_err().iter().copied());
        skip_next(tokens, &[TokenType::Comma, TokenType::RightCurlyBracket])
    } else {
        output.as_ref().unwrap().1
    };
    let tok_str = tokens[tok_prog].get_str();
    let mut tuple_items = Vec::new();

    if tok_str == "," {
        if errs.len() == 0 {
            tuple_items.push(output.as_ref().unwrap().0);
        }
        tok_prog += 1;
        while (*gettokraw!(tokens, tok_prog)).get_str() != ")" {
            let exproutput = parse_expr(arena, &tokens[tok_prog..], 0);
            let tok_prog2 = if exproutput.is_err() {
                skip_next(tokens, &[TokenType::Comma])
            } else {
                exproutput.as_ref().unwrap().1
            };
            tok_prog += tok_prog2;
            if let Some(x) = tokens.get(tok_prog) {
                if x.toktype == TokenType::Comma {
                    tok_prog += 1;
                }
            } else {
                errs.push((ParserError::NoToken, tokens[tok_prog - 1].place));
            }

            if exproutput.is_ok() {
                tuple_items.push(exproutput.as_ref().unwrap().0);
            }
        }

        output = Ok((
            arena.alloc(Node::Expr(Expr::Tuple {
                expr: tuple_items,
                pos: tokens[0].place,
            })),
            0,
        ));
    } else if tok_str != ")" {
        errs.push((ParserError::UnexpectedToken, tokens[tok_prog].place));
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((output.unwrap().0, tok_prog + 1))
    }
}

fn parse_if_expr<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    match *gettok!(tokens, 1) {
        TokenType::LeftParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[1].place)),
    }

    let cond = parse_expr(arena, gettokrange!(tokens, 2..), 0);
    let mut tokprog = if cond.is_err() {
        skip_next(
            tokens,
            &[TokenType::RightParenthesis, TokenType::RightCurlyBracket],
        )
    } else {
        cond.as_ref().unwrap().1
    };
    tokprog += 2;
    match *gettok!(tokens, tokprog) {
        TokenType::RightParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
    }

    let (body, tokprog_body) = match *gettok!(tokens, tokprog + 1) {
        TokenType::LeftCurlyBracket => {
            let body = parse_expr(arena, &tokens[tokprog + 1..], 0);
            if body.is_err() {
                errs.extend(body.unwrap_err());
                (None, skip_next(tokens, &[TokenType::RightCurlyBracket]))
            } else {
                (Some(body.as_ref().unwrap().0), body.as_ref().unwrap().1)
            }
        }
        _ => {
            errs.push((ParserError::UnexpectedToken, tokens[tokprog + 1].place));
            (None, skip_next(tokens, &[TokenType::RightCurlyBracket]))
        }
    };

    let (elsebranch, tokprog_else) = if tokens.get(tokprog + tokprog_body + 1).is_none() {
        (None, 0)
    } else {
        match tokens[tokprog + tokprog_body + 1].toktype {
            TokenType::Keyword(s) if s == "else" => {
                match *gettok!(tokens, tokprog + tokprog_body + 2) {
                    TokenType::LeftCurlyBracket => {
                        let expr = parse_expr(arena, &tokens[tokprog + tokprog_body + 2..], 0);
                        if expr.is_err() {
                            errs.extend(expr.unwrap_err());
                            (None, skip_next(tokens, &[TokenType::RightCurlyBracket]))
                        } else {
                            (Some(expr.as_ref().unwrap().0), expr.as_ref().unwrap().1 + 1)
                        }
                    }
                    TokenType::Keyword(s) if s == "if" => {
                        let expr = parse_expr(arena, &tokens[tokprog + tokprog_body + 2..], 0);

                        if expr.is_err() {
                            errs.extend(expr.unwrap_err().iter().copied());
                            (None, skip_next(tokens, &[TokenType::RightCurlyBracket]))
                        } else {
                            (Some(expr.as_ref().unwrap().0), expr.as_ref().unwrap().1)
                        }
                    }
                    _ => {
                        errs.push((
                            ParserError::UnexpectedToken,
                            tokens[tokprog + tokprog_body + 2].place,
                        ));
                        (None, skip_next(tokens, &[TokenType::RightCurlyBracket]))
                    }
                }
            }
            _ => (None, 0),
        }
    };

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((
            arena.alloc(Node::Expr(Expr::If {
                condition: cond.unwrap().0,
                then: body.unwrap(),
                elsebranch: elsebranch,
                pos: tokens[0].place,
            })),
            tokprog + tokprog_body + tokprog_else,
        ))
    }
}

fn parse_struct_obj<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
    structobj: &'a Node<'a, 'src>,
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    match tokens[0].toktype {
        TokenType::LeftCurlyBracket => (),
        _ => errs.push((ParserError::NoToken, tokens[0].place)),
    }

    let mut tokprog = 1;
    let mut endedcorrectly = false;
    let mut fields = Vec::new();
    while let Some(tok) = tokens.get(tokprog) {
        if tok.toktype == TokenType::RightCurlyBracket {
            endedcorrectly = true;
            break;
        }
        let fieldname = match tok.toktype {
            TokenType::Ident(s) => Some(s),
            _ => {
                errs.push((ParserError::UnexpectedToken, tokens[tokprog].place));
                None
            }
        };
        match *gettok!(tokens, tokprog + 1) {
            TokenType::Colon => (),
            _ => {
                errs.push((ParserError::UnexpectedToken, tokens[tokprog + 1].place));
            }
        }
        let fieldnode = {
            let fnode = parse_expr(arena, gettokrange!(tokens, tokprog + 2..), 0);
            let tytokprog = if fnode.is_err() {
                errs.extend(fnode.as_ref().unwrap_err());
                skip_next(tokens, &[TokenType::Comma, TokenType::RightCurlyBracket])
            } else {
                fnode.as_ref().unwrap().1
            };
            tokprog += tytokprog;
            if fnode.is_err() {
                None
            } else {
                Some(fnode.as_ref().unwrap().0)
            }
        };
        match *gettok!(tokens, tokprog + 2) {
            TokenType::Comma => (),
            TokenType::RightCurlyBracket => tokprog -= 1,
            _ => {
                errs.push((ParserError::UnexpectedToken, tokens[tokprog + 3].place));
            }
        }

        if fieldname.is_some() && fieldnode.is_some() {
            fields.push((fieldname, fieldnode));
        }
        tokprog += 3;
    }

    if !endedcorrectly {
        errs.push((ParserError::UnclosedCurlyBracket, tokens[tokprog].place));
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((
            arena.alloc(Node::Expr(Expr::StructObj {
                structobj: structobj,
                fields: fields
                    .iter()
                    .map(|x| (x.0.unwrap(), x.1.unwrap()))
                    .collect(),
                pos: tokens[0].place,
            })),
            tokprog,
        ))
    }
}

fn parse_attempt<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    match *gettok!(tokens, 1) {
        TokenType::LeftParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[1].place)),
    }

    let mut tokprog = 2;
    let name = parse_expr(arena, gettokrange!(tokens, 2..), 0);
    let nameprog = if name.is_err() {
        errs.extend(name.as_ref().unwrap_err().iter().copied());
        skip_next(tokens, &[TokenType::RightParenthesis])
    } else {
        name.as_ref().unwrap().1
    };
    tokprog += nameprog;

    match *gettok!(tokens, tokprog) {
        TokenType::RightParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
    }

    match *gettok!(tokens, tokprog + 1) {
        TokenType::LeftCurlyBracket => (),
        _ => {
            errs.push((ParserError::UnexpectedToken, tokens[tokprog + 1].place));
        }
    }

    let mut attempts: Vec<(AttemptType<'src>, &'a Node<'a, 'src>)> = Vec::new();
    let mut attemptname: Option<&'src str> = None;
    let mut attempttype: Option<AttemptType<'src>>;

    tokprog += 2;

    while *gettok!(tokens, tokprog) != TokenType::RightCurlyBracket {
        attempttype = None;
        match tokens[tokprog].toktype {
            TokenType::Ident(s) => match s {
                "value" | "fail" => {
                    match *gettok!(tokens, tokprog + 1) {
                        TokenType::LeftParenthesis => (),
                        _ => {
                            errs.push((ParserError::UnexpectedToken, tokens[tokprog + 1].place));
                        }
                    }

                    match *gettok!(tokens, tokprog + 2) {
                        TokenType::Ident(n) => {
                            attemptname = Some(n);
                        }
                        TokenType::Underscore => (),
                        _ => {
                            errs.push((ParserError::UnexpectedToken, tokens[tokprog + 2].place));
                        }
                    }

                    match *gettok!(tokens, tokprog + 3) {
                        TokenType::RightParenthesis => (),
                        _ => {
                            errs.push((ParserError::UnexpectedToken, tokens[tokprog + 3].place));
                        }
                    }
                    tokprog += 3;
                    if s == "value" {
                        for attempt in &attempts {
                            if matches!(attempt.0, AttemptType::ValueMatch(..)) {
                                errs.push((ParserError::FieldUsedAgain, tokens[tokprog].place));
                            }
                        }
                        attempttype = Some(AttemptType::ValueMatch(attemptname));
                    } else {
                        for attempt in &attempts {
                            if matches!(attempt.0, AttemptType::FailMatch(..)) {
                                errs.push((ParserError::FieldUsedAgain, tokens[tokprog].place));
                            }
                        }
                        attempttype = Some(AttemptType::FailMatch(attemptname));
                    }
                }
                "null" => {
                    for attempt in &attempts {
                        if attempt.0 == AttemptType::NullMatch {
                            errs.push((ParserError::FieldUsedAgain, tokens[tokprog].place));
                        }
                    }
                    attempttype = Some(AttemptType::NullMatch);
                }
                _ => errs.push((ParserError::UnexpectedField, tokens[tokprog].place)),
            },
            TokenType::Underscore => attempttype = Some(AttemptType::AnyMatch),
            _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
        }

        match *gettok!(tokens, tokprog + 1) {
            TokenType::FatArrow => (),
            _ => {
                errs.push((ParserError::UnexpectedToken, tokens[tokprog + 1].place));
            }
        }

        let expr = parse_expr(arena, gettokrange!(tokens, tokprog + 2..), 0);
        let exprprog = if expr.is_err() {
            errs.extend(expr.as_ref().unwrap_err().iter().copied());
            skip_next(tokens, &[TokenType::Comma, TokenType::RightCurlyBracket])
        } else {
            expr.as_ref().unwrap().1
        };
        tokprog += exprprog + 2;
        if expr.is_ok() && attempttype.is_some() {
            attempts.push((attempttype.unwrap(), expr.unwrap().0));
        }

        match *gettok!(tokens, tokprog) {
            TokenType::Comma => tokprog += 1,
            TokenType::RightCurlyBracket => (),
            _ => errs.push((ParserError::NoToken, tokens[tokprog].place)),
        }
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((
            arena.alloc(Node::Expr(Expr::Attempt {
                value: name.unwrap().0,
                attempts: attempts,
                pos: tokens[0].place,
            })),
            tokprog,
        ))
    }
}

fn parse_match_row<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(MatchType<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    let mut tokprog;
    let (begin, begintokprog) =
        if tokens[0].toktype == TokenType::Underscore || tokens[0].toktype == TokenType::DotDot {
            (None, 0)
        } else {
            let expr = parse_expr(arena, &tokens[0..], 0);
            if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                (
                    None,
                    skip_next(
                        tokens,
                        &[
                            TokenType::DotDot,
                            TokenType::Underscore,
                            TokenType::FatArrow,
                            TokenType::Comma,
                        ],
                    ),
                )
            } else {
                (Some(expr.as_ref().unwrap().0), expr.as_ref().unwrap().1)
            }
        };
    tokprog = begintokprog;
    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((
            match *gettok!(tokens, tokprog) {
                TokenType::DotDot => {
                    let isinclusive = match *gettok!(tokens, tokprog + 1) {
                        TokenType::Operator(s) if s == "=" => {
                            tokprog += 2;
                            true
                        }
                        _ => {
                            tokprog += 1;
                            false
                        }
                    };
                    let (end, endprog) = if tokprog < tokens.len()
                        && tokens[tokprog].toktype == TokenType::FatArrow
                    {
                        (None, 0)
                    } else {
                        let expr = parse_expr(arena, gettokrange!(tokens, tokprog..), 0);
                        if expr.is_err() {
                            errs.extend(expr.as_ref().unwrap_err());
                            return Err(errs);
                        } else {
                            (Some(expr.as_ref().unwrap().0), expr.as_ref().unwrap().1)
                        }
                    };
                    tokprog += endprog;
                    MatchType::RangeMatch {
                        begin: begin,
                        end: end,
                        inclusive: isinclusive,
                        pos: tokens[0].place,
                    }
                }
                TokenType::Underscore => {
                    tokprog += 1;
                    MatchType::AnyMatch(tokens[0].place)
                }
                TokenType::FatArrow => MatchType::SingleMatch {
                    matched: begin.unwrap(),
                    pos: tokens[0].place,
                },
                TokenType::Comma => MatchType::SingleMatch {
                    matched: begin.unwrap(),
                    pos: tokens[0].place,
                },
                _ => {
                    errs.push((ParserError::UnexpectedToken, tokens[tokprog].place));
                    return Err(errs);
                }
            },
            tokprog,
        ))
    }
}

fn parse_match<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    match *gettok!(tokens, 1) {
        TokenType::LeftParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[1].place)),
    }

    let value = parse_expr(arena, gettokrange!(tokens, 2..), 0);
    let mut tokprog = if value.is_err() {
        errs.extend(value.as_ref().unwrap_err().iter().copied());
        skip_next(tokens, &[TokenType::RightParenthesis])
    } else {
        value.as_ref().unwrap().1
    };
    let mut matches: Vec<(MatchType, &'a Node<'a, 'src>)> = Vec::new();
    tokprog += 2;

    match *gettok!(tokens, tokprog) {
        TokenType::RightParenthesis => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
    }

    match *gettok!(tokens, tokprog + 1) {
        TokenType::LeftCurlyBracket => (),
        _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog + 1].place)),
    }

    tokprog += 2;

    while *gettok!(tokens, tokprog) != TokenType::RightCurlyBracket {
        let mut matchtype = parse_match_row(arena, gettokrange!(tokens, tokprog..));
        let matchtokprog = tokprog;
        tokprog += if matchtype.is_err() {
            errs.extend(matchtype.as_ref().unwrap_err().iter().copied());
            skip_next(tokens, &[TokenType::Comma, TokenType::FatArrow])
        } else {
            matchtype.as_ref().unwrap().1
        };
        match *gettok!(tokens, tokprog) {
            TokenType::Comma => {
                if matchtype.is_ok() {
                    if matches!(matchtype.as_ref().unwrap().0, MatchType::AnyMatch(_)) {
                        errs.push((ParserError::UnexpectedMatchType, tokens[tokprog].place));
                    }
                }
                let mut matched = if matchtype.is_ok() {
                    vec![Box::new(matchtype.unwrap().0)]
                } else {
                    Vec::new()
                };
                while *gettok!(tokens, tokprog) != TokenType::FatArrow {
                    match *gettok!(tokens, tokprog) {
                        TokenType::Comma => tokprog += 1,
                        TokenType::FatArrow => (),
                        _ => {
                            errs.push((ParserError::UnexpectedToken, tokens[tokprog].place));
                        }
                    }
                    let matchedpart = parse_match_row(arena, gettokrange!(tokens, tokprog..));

                    tokprog += if matchedpart.is_err() {
                        errs.extend(matchedpart.as_ref().unwrap_err().iter().copied());
                        skip_next(tokens, &[TokenType::Comma, TokenType::FatArrow])
                    } else {
                        matchedpart.as_ref().unwrap().1
                    };
                    if matchedpart.is_ok() {
                        matched.push(Box::new(matchedpart.unwrap().0));
                    }
                }
                matchtype = Ok((
                    MatchType::MultipleMatch {
                        matched: matched,
                        pos: tokens[matchtokprog].place,
                    },
                    0,
                ));
            }
            TokenType::FatArrow => (),
            _ => return Err(vec![(ParserError::UnexpectedToken, tokens[tokprog].place)]),
        }
        let expr = parse_expr(arena, gettokrange!(tokens, tokprog + 1..), 0);
        let exprprog = if expr.is_err() {
            errs.extend(expr.as_ref().unwrap_err().iter().copied());
            skip_next(tokens, &[TokenType::Comma, TokenType::RightCurlyBracket])
        } else {
            expr.as_ref().unwrap().1
        };
        tokprog += exprprog + 1;
        match *gettok!(tokens, tokprog) {
            TokenType::Comma => tokprog += 1,
            TokenType::RightCurlyBracket => (),
            _ => errs.push((ParserError::UnexpectedToken, tokens[tokprog].place)),
        }
        if expr.is_ok() && matchtype.is_ok() {
            matches.push((matchtype.unwrap().0, expr.unwrap().0));
        }
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((
            arena.alloc(Node::Expr(Expr::Match {
                value: value.unwrap().0,
                matches: matches,
                pos: tokens[0].place,
            })),
            tokprog,
        ))
    }
}

fn parse_expr<'a, 'src>(
    arena: &'a Arena<Node<'a, 'src>>,
    tokens: &[Token<'src>],
    min_bp: u8,
) -> Result<(&'a Node<'a, 'src>, usize), Vec<(ParserError, CodePlace)>> {
    let safetoks = [
        TokenType::Semicolon,
        TokenType::Comma,
        TokenType::RightParenthesis,
        TokenType::RightSquareBracket,
        TokenType::RightCurlyBracket,
    ];
    let mut errs: Vec<(ParserError, CodePlace)> = Vec::new();
    let mut i = 1;
    let mut left: Option<&'a Node<'a, 'src>> = match &tokens[0].toktype {
        TokenType::Number(x) => Some(arena.alloc(Node::Expr(Expr::Number {
            expr: *x,
            pos: tokens[0].place,
        }))),
        TokenType::FloatingPoint(x) => Some(arena.alloc(Node::Expr(Expr::FloatingPoint {
            expr: *x,
            pos: tokens[0].place,
        }))),
        TokenType::Ident(x) if *x != "null" => Some(arena.alloc(Node::Expr(Expr::Ident {
            expr: x,
            pos: tokens[0].place,
        }))),
        TokenType::Ident(_) => Some(arena.alloc(Node::Expr(Expr::Null(tokens[0].place)))),
        TokenType::StrLiteral(x) => Some(arena.alloc(Node::Expr(Expr::StrLiteral {
            expr: x.clone(),
            pos: tokens[0].place,
        }))),
        TokenType::Keyword(x) if *x == "false" => Some(arena.alloc(Node::Expr(Expr::Boolean {
            expr: false,
            pos: tokens[0].place,
        }))),
        TokenType::Keyword(x) if *x == "true" => Some(arena.alloc(Node::Expr(Expr::Boolean {
            expr: true,
            pos: tokens[0].place,
        }))),
        TokenType::CharLiteral(x) => Some(arena.alloc(Node::Expr(Expr::CharLiteral {
            expr: *x,
            pos: tokens[0].place,
        }))),
        TokenType::Operator(x) if is_nud(x) => {
            let expr = {
                let expr = parse_expr(
                    arena,
                    gettokrange!(tokens, 1..),
                    operator_precedence("PREFIX"),
                );
                i += if expr.is_err() {
                    errs.extend(expr.as_ref().unwrap_err().iter().copied());
                    skip_next(tokens, &safetoks)
                } else {
                    expr.as_ref().unwrap().1
                };

                expr.ok()
            };
            if expr.is_some() {
                Some(arena.alloc(Node::Expr(Expr::Unary {
                    op: tokens[0].get_str(),
                    expr: expr.unwrap().0,
                    pos: tokens[0].place,
                })))
            } else {
                None
            }
        }
        TokenType::LeftParenthesis => {
            let l = parse_expr_group(arena, &tokens[1..]);
            i += if l.is_err() {
                errs.extend(l.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &safetoks)
            } else {
                l.as_ref().unwrap().1
            };

            if l.is_ok() {
                Some(l.unwrap().0)
            } else {
                None
            }
        }
        TokenType::LeftCurlyBracket => {
            let l = parse_expr_block(arena, &tokens[1..]);
            i += if l.is_err() {
                errs.extend(l.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &safetoks)
            } else {
                l.as_ref().unwrap().1
            };

            if l.is_ok() {
                Some(l.unwrap().0)
            } else {
                None
            }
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
                    _ => errs.push((ParserError::NoToken, tokens[i].place)),
                }
                expr = parse_expr(arena, &tokens[i..], 0);
                if expr.is_err() {
                    errs.extend(expr.as_ref().unwrap_err().iter().copied());
                    i += skip_next(tokens, &safetoks);
                } else {
                    let exprprog = expr.as_ref().unwrap().1;
                    items.push(expr.unwrap().0);
                    i += exprprog;
                }
            }
            if !endedcorrectly {
                errs.push((ParserError::UnclosedSquareBracket, tokens[i - 1].place));
            }

            Some(arena.alloc(Node::Expr(Expr::Array {
                expr: items,
                pos: tokens[0].place,
            })))
        }
        TokenType::Keyword(s) if *s == "if" => {
            let l = parse_if_expr(arena, &tokens);
            i += if l.is_err() {
                errs.extend(l.as_ref().unwrap_err());
                skip_next(tokens, &safetoks)
            } else {
                l.as_ref().unwrap().1
            };

            if l.is_ok() {
                Some(l.unwrap().0)
            } else {
                None
            }
        }
        TokenType::Keyword(s) if *s == "return" => {
            let l = parse_return(arena, &tokens);
            i += if l.is_err() {
                errs.extend(l.as_ref().unwrap_err());
                skip_next(tokens, &safetoks)
            } else {
                l.as_ref().unwrap().1
            };

            if l.is_ok() {
                Some(l.unwrap().0)
            } else {
                None
            }
        }
        TokenType::Keyword(s) if *s == "local" || *s == "new" => {
            let mut tokprog = 1;
            let islocal = if *s == "local" {
                tokprog += 1;
                true
            } else {
                false
            };
            let (ty, tokprog2) = match parse_expr(arena, &tokens[tokprog..], 0) {
                Ok(x) if matches!(x.0, Node::Expr(Expr::StructObj { .. })) => {
                    (Some(Either::Right(x.0)), x.1)
                }
                _ => {
                    let ty = parse_type(&arena, &tokens[tokprog..]);
                    if ty.is_err() {
                        errs.extend(ty.as_ref().unwrap_err().iter().copied());
                        (None, skip_next(tokens, &safetoks))
                    } else {
                        let typrog = ty.as_ref().unwrap().1;
                        (Some(Either::Left(ty.unwrap().0)), typrog)
                    }
                }
            };

            i += tokprog + tokprog2 - 1;

            if ty.is_none() {
                None
            } else {
                Some(arena.alloc(Node::Expr(Expr::New {
                    islocal: islocal,
                    ty: ty.unwrap(),
                    pos: tokens[0].place,
                })))
            }
        }
        TokenType::Keyword(s) if *s == "move" => {
            let expr = parse_expr(arena, gettokrange!(tokens, 1..), 0);
            i += if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &safetoks)
            } else {
                expr.as_ref().unwrap().1
            };

            if expr.is_ok() {
                Some(arena.alloc(Node::Expr(Expr::Move {
                    expr: expr.unwrap().0,
                    pos: tokens[0].place,
                })))
            } else {
                None
            }
        }
        TokenType::Keyword(s) if *s == "attempt" => {
            let expr = parse_attempt(arena, &tokens);
            i += if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &safetoks)
            } else {
                expr.as_ref().unwrap().1
            };

            if expr.is_ok() {
                Some(expr.unwrap().0)
            } else {
                None
            }
        }
        TokenType::Keyword(s) if *s == "panic" => {
            let expr = parse_expr(arena, gettokrange!(tokens, 1..), 0);
            i += if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &safetoks)
            } else {
                expr.as_ref().unwrap().1
            };

            if expr.is_ok() {
                Some(arena.alloc(Node::Expr(Expr::Panic {
                    expr: expr.unwrap().0,
                    pos: tokens[0].place,
                })))
            } else {
                None
            }
        }
        TokenType::Keyword(s) if *s == "match" => {
            let expr = parse_match(arena, &tokens);
            i += if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &safetoks)
            } else {
                expr.as_ref().unwrap().1
            };

            if expr.is_ok() {
                Some(expr.unwrap().0)
            } else {
                None
            }
        }
        TokenType::Keyword(s) if *s == "yield" => {
            let expr = parse_yield(arena, &tokens);
            i += if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &safetoks)
            } else {
                expr.as_ref().unwrap().1
            };

            if expr.is_ok() {
                Some(expr.unwrap().0)
            } else {
                None
            }
        }
        TokenType::Keyword(s) if *s == "free" => {
            let expr = parse_free(arena, &tokens);
            i += if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &safetoks)
            } else {
                expr.as_ref().unwrap().1
            };

            if expr.is_ok() {
                Some(expr.unwrap().0)
            } else {
                None
            }
        }
        TokenType::Keyword(s) if *s == "continue" => {
            Some(arena.alloc(Node::Expr(Expr::Continue(tokens[0].place))))
        }
        TokenType::Keyword(s) if *s == "break" => {
            Some(arena.alloc(Node::Expr(Expr::Break(tokens[0].place))))
        }
        TokenType::Operator(s) if *s == "++" => {
            let expr = parse_expr(arena, gettokrange!(tokens, 1..), 0);

            i += if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &safetoks)
            } else {
                expr.as_ref().unwrap().1
            };

            if expr.is_ok() {
                Some(arena.alloc(Node::Expr(Expr::IncrementPrefix {
                    expr: expr.unwrap().0,
                    pos: tokens[0].place,
                })))
            } else {
                None
            }
        }
        TokenType::Operator(s) if *s == "--" => {
            let expr = parse_expr(arena, gettokrange!(tokens, 1..), 0);

            i += if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &safetoks)
            } else {
                expr.as_ref().unwrap().1
            };

            if expr.is_ok() {
                Some(arena.alloc(Node::Expr(Expr::DecrementPrefix {
                    expr: expr.unwrap().0,
                    pos: tokens[0].place,
                })))
            } else {
                None
            }
        }
        TokenType::Operator(s) if *s == "*" => {
            let expr = parse_expr(arena, gettokrange!(tokens, 1..), 0);

            i += if expr.is_err() {
                errs.extend(expr.as_ref().unwrap_err().iter().copied());
                skip_next(tokens, &safetoks)
            } else {
                expr.as_ref().unwrap().1
            };

            if expr.is_ok() {
                Some(arena.alloc(Node::Expr(Expr::Dereference {
                    expr: expr.unwrap().0,
                    pos: tokens[0].place,
                })))
            } else {
                None
            }
        }
        _ => {
            errs.push((ParserError::UnexpectedToken, tokens[0].place));
            None
        }
    };
    let mut tok_prog = 0;
    let mut right;

    while let Some(tok) = tokens.get(i) {
        let mut op_str: Cow<'src, str> = tok.get_str();
        let tok_str = {
            if is_postfix(&op_str) {
                "POSTFIX"
            } else {
                if op_str == "*" {
                    match *gettok!(tokens, i + 1) {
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

        if prec <= min_bp && !is_right_associative(&tok_str) {
            break;
        }

        i += 1;

        if left.is_some() {
            left = if tok_str == "POSTFIX" {
                match tok.toktype {
                    TokenType::LeftParenthesis => {
                        let left_val = parse_function_call(arena, &tokens[i - 1..], left.unwrap());
                        tok_prog = if left_val.is_err() {
                            errs.extend(left_val.as_ref().unwrap_err().iter().copied());
                            skip_next(tokens, &safetoks)
                        } else {
                            left_val.as_ref().unwrap().1
                        };
                        if left_val.is_ok() {
                            Some(left_val.unwrap().0)
                        } else {
                            None
                        }
                    }
                    TokenType::Dot | TokenType::Arrow => {
                        let dereferencing = matches!(tok.toktype, TokenType::Arrow);
                        tok_prog = 1;
                        let mut fieldname: Option<&'src str> = None;
                        match *gettok!(tokens, i) {
                            TokenType::Ident(s) => fieldname = Some(s),
                            _ => errs.push((ParserError::UnexpectedToken, tokens[i].place)),
                        }
                        if fieldname.is_some() {
                            Some(arena.alloc(Node::Expr(Expr::Member {
                                obj: left.unwrap(),
                                field: fieldname.unwrap(),
                                dereferencing: dereferencing,
                                pos: tokens[i].place,
                            })))
                        } else {
                            None
                        }
                    }
                    TokenType::Operator(s) if s == "++" => {
                        tok_prog = 0;
                        Some(arena.alloc(Node::Expr(Expr::IncrementPostfix {
                            expr: left.unwrap(),
                            pos: tokens[i - 1].place,
                        })))
                    }
                    TokenType::Operator(s) if s == "--" => {
                        tok_prog = 0;
                        Some(arena.alloc(Node::Expr(Expr::DecrementPostfix {
                            expr: left.unwrap(),
                            pos: tokens[i - 1].place,
                        })))
                    }
                    TokenType::LeftSquareBracket => {
                        let mut start: Option<&'a Node<'a, 'src>> = None;
                        let mut end: Option<&'a Node<'a, 'src>> = None;
                        let mut inclusive: bool = false;
                        let mut is_slice: bool = false;
                        let mut expr = match *gettok!(tokens, i) {
                            TokenType::DotDot => match *gettok!(tokens, i + 1) {
                                TokenType::Operator(s) if s == "=" => {
                                    parse_expr(arena, gettokrange!(tokens, i + 2..), 0)
                                }
                                _ => parse_expr(arena, gettokrange!(tokens, i + 1..), 0),
                            },
                            _ => parse_expr(arena, &tokens[i..], 0),
                        };
                        let mut anyerr: bool = false;
                        match *gettok!(tokens, i) {
                            TokenType::DotDot => {
                                i += 1;
                                is_slice = true;
                                match *gettok!(tokens, i) {
                                    TokenType::Operator(s) if s == "=" => {
                                        i += 1;
                                        inclusive = true;
                                    }
                                    _ => (),
                                }

                                match *gettok!(tokens, i) {
                                    TokenType::RightSquareBracket => (),
                                    _ => {
                                        end = {
                                            i += if expr.is_err() {
                                                errs.extend(
                                                    expr.as_ref().unwrap_err().iter().copied(),
                                                );
                                                anyerr = true;
                                                skip_next(tokens, &safetoks)
                                            } else {
                                                expr.as_ref().unwrap().1
                                            };

                                            match expr {
                                                Ok(e) => Some(e.0),
                                                _ => None,
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {
                                tok_prog = if expr.is_err() {
                                    errs.extend(expr.as_ref().unwrap_err().iter().copied());
                                    anyerr = true;
                                    skip_next(tokens, &safetoks)
                                } else {
                                    expr.as_ref().unwrap().1
                                };
                            }
                        }

                        match *gettok!(tokens, tok_prog + i) {
                            TokenType::RightSquareBracket => (),
                            TokenType::DotDot if expr.is_ok() => {
                                start = match expr {
                                    Ok(s) => Some(s.0),
                                    _ => None,
                                };
                                is_slice = true;
                                i += 1;
                                match *gettok!(tokens, tok_prog + i) {
                                    TokenType::Operator(s) if s == "=" => {
                                        i += 1;
                                        inclusive = true;
                                    }
                                    _ => (),
                                }

                                match *gettok!(tokens, tok_prog + i) {
                                    TokenType::RightSquareBracket => (),
                                    _ => {
                                        end = {
                                            expr = parse_expr(arena, &tokens[tok_prog + i..], 0);
                                            i += if expr.is_err() {
                                                errs.extend(
                                                    expr.as_ref().unwrap_err().iter().copied(),
                                                );
                                                anyerr = true;
                                                skip_next(tokens, &safetoks)
                                            } else {
                                                expr.as_ref().unwrap().1
                                            };

                                            match *gettok!(tokens, tok_prog + i) {
                                                TokenType::RightSquareBracket => (),
                                                _ => {
                                                    errs.push((
                                                        ParserError::UnclosedSquareBracket,
                                                        tokens[tok_prog + i].place,
                                                    ));
                                                    anyerr = true;
                                                }
                                            }

                                            match expr {
                                                Ok(e) => Some(e.0),
                                                _ => None,
                                            }
                                        }
                                    }
                                }
                            }
                            _ => {
                                errs.push((
                                    ParserError::UnclosedSquareBracket,
                                    tokens[tok_prog + i].place,
                                ));
                                anyerr = true;
                            }
                        }

                        if end.is_none() && inclusive {
                            errs.push((ParserError::InclusiveRangeWithNoEnd, tokens[i].place));
                            anyerr = true;
                        }

                        tok_prog += 1;
                        if !anyerr {
                            if is_slice {
                                Some(arena.alloc(Node::Expr(Expr::Slice {
                                    obj: left.unwrap(),
                                    start: start,
                                    end: end,
                                    inclusive: inclusive,
                                    pos: tokens[i].place,
                                })))
                            } else {
                                Some(arena.alloc(Node::Expr(Expr::Index {
                                    obj: left.unwrap(),
                                    index: expr.unwrap().0,
                                    pos: tokens[i].place,
                                })))
                            }
                        } else {
                            None
                        }
                    }
                    TokenType::LeftCurlyBracket
                        if matches!(left.unwrap(), Node::Expr(Expr::Member { .. }))
                            || matches!(left.unwrap(), Node::Expr(Expr::Ident { .. })) =>
                    {
                        let obj = parse_struct_obj(arena, &tokens[i - 1..], left.unwrap());
                        tok_prog = if obj.is_err() {
                            errs.extend(obj.as_ref().unwrap_err().iter().copied());
                            skip_next(tokens, &safetoks)
                        } else {
                            obj.as_ref().unwrap().1
                        };
                        if obj.is_ok() {
                            Some(obj.unwrap().0)
                        } else {
                            None
                        }
                    }
                    TokenType::LeftCurlyBracket => {
                        return Ok((left.unwrap(), i - 1));
                    }
                    _ => unreachable!(),
                }
            } else {
                right = parse_expr(arena, &tokens[i..], prec);
                tok_prog = if right.is_err() {
                    errs.extend(right.as_ref().unwrap_err().iter().copied());
                    skip_next(tokens, &safetoks)
                } else {
                    right.as_ref().unwrap().1
                };

                if right.is_ok() {
                    Some(arena.alloc(Node::Expr(Expr::Binary {
                        op: op_str,
                        left: left.unwrap(),
                        right: right.unwrap().0,
                        pos: tokens[0].place,
                    })))
                } else {
                    None
                }
            }
        } else {
            tok_prog = skip_next(tokens, &safetoks);
        };

        i += tok_prog;
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((left.unwrap(), i))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lexer::lexer;
    use pretty_assertions::assert_eq;

    #[test]
    fn gettok_macro_test1() -> Result<(), Vec<(ParserError, CodePlace)>> {
        let tokens = lexer(b"fnc(123, 456);").unwrap();

        let tok = gettok!(tokens, 2);

        assert_eq!(*tok, TokenType::Number(123));
        Ok(())
    }

    #[test]
    fn gettok_macro_test2() -> Result<(), Vec<(ParserError, CodePlace)>> {
        let tokens = lexer(b"fnc(123, 456);").unwrap();

        let tok = gettokrange!(tokens, 1..);

        assert_eq!(tok, &tokens[1..]);
        Ok(())
    }

    #[test]
    fn gettok_macro_test3() -> Result<(), Vec<(ParserError, CodePlace)>> {
        let tokens = lexer(b"fnc(123, 456);").unwrap();

        let tok = gettokraw!(tokens, 2);

        assert_eq!(
            **tok,
            Token {
                toktype: TokenType::Number(123),
                place: CodePlace::new(1, 5),
            }
        );
        Ok(())
    }

    #[test]
    fn gettok_macro_test4() -> Result<(), Vec<(ParserError, CodePlace)>> {
        let tokens = lexer(b"fnc(123, 456);").unwrap();

        let tok = gettokerr!(tokens, 2, ParserError::UnexpectedToken);

        assert_eq!(*tok, TokenType::Number(123));
        Ok(())
    }

    #[test]
    fn parse_expr_test1() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"12 + 34").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("+"),
                left: arena.alloc(Node::Expr(Expr::Number {
                    expr: 12,
                    pos: CodePlace::new(1, 1)
                })),
                right: arena.alloc(Node::Expr(Expr::Number {
                    expr: 34,
                    pos: CodePlace::new(1, 6)
                })),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_expr_test2() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"-12 + 34").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("+"),
                left: arena.alloc(Node::Expr(Expr::Unary {
                    op: Cow::Borrowed("-"),
                    expr: arena.alloc(Node::Expr(Expr::Number {
                        expr: 12,
                        pos: CodePlace::new(1, 2)
                    })),
                    pos: CodePlace::new(1, 1),
                })),
                right: arena.alloc(Node::Expr(Expr::Number {
                    expr: 34,
                    pos: CodePlace::new(1, 7)
                })),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_expr_test3() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"12 + -34").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("+"),
                left: arena.alloc(Node::Expr(Expr::Number {
                    expr: 12,
                    pos: CodePlace::new(1, 1)
                })),
                right: arena.alloc(Node::Expr(Expr::Unary {
                    op: Cow::Borrowed("-"),
                    expr: arena.alloc(Node::Expr(Expr::Number {
                        expr: 34,
                        pos: CodePlace::new(1, 7)
                    })),
                    pos: CodePlace::new(1, 6),
                })),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_expr_test4() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"12 + 34 * 56").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("+"),
                left: arena.alloc(Node::Expr(Expr::Number {
                    expr: 12,
                    pos: CodePlace::new(1, 1)
                })),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("*"),
                    left: arena.alloc(Node::Expr(Expr::Number {
                        expr: 34,
                        pos: CodePlace::new(1, 6)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 56,
                        pos: CodePlace::new(1, 11)
                    })),
                    pos: CodePlace::new(1, 6),
                })),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_expr_test5() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"12 * (34 + 56)").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("*"),
                left: arena.alloc(Node::Expr(Expr::Number {
                    expr: 12,
                    pos: CodePlace::new(1, 1)
                })),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("+"),
                    left: arena.alloc(Node::Expr(Expr::Number {
                        expr: 34,
                        pos: CodePlace::new(1, 7)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 56,
                        pos: CodePlace::new(1, 12)
                    })),
                    pos: CodePlace::new(1, 7),
                })),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_expr_test6() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"(12 + 34) * (56 + 78)").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("*"),
                left: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("+"),
                    left: arena.alloc(Node::Expr(Expr::Number {
                        expr: 12,
                        pos: CodePlace::new(1, 2)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 34,
                        pos: CodePlace::new(1, 7)
                    })),
                    pos: CodePlace::new(1, 2),
                })),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("+"),
                    left: arena.alloc(Node::Expr(Expr::Number {
                        expr: 56,
                        pos: CodePlace::new(1, 14)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 78,
                        pos: CodePlace::new(1, 19)
                    })),
                    pos: CodePlace::new(1, 14),
                })),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_expr_test7() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"2 ** 3 ** 4").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Owned("**".to_string()),
                left: arena.alloc(Node::Expr(Expr::Number {
                    expr: 2,
                    pos: CodePlace::new(1, 1)
                })),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Owned("**".to_string()),
                    left: arena.alloc(Node::Expr(Expr::Number {
                        expr: 3,
                        pos: CodePlace::new(1, 6)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 4,
                        pos: CodePlace::new(1, 11)
                    })),
                    pos: CodePlace::new(1, 6),
                })),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_expr_test8() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"2 * 3 + 4 / 2").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("+"),
                left: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("*"),
                    left: arena.alloc(Node::Expr(Expr::Number {
                        expr: 2,
                        pos: CodePlace::new(1, 1)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 3,
                        pos: CodePlace::new(1, 5)
                    })),
                    pos: CodePlace::new(1, 1),
                })),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("/"),
                    left: arena.alloc(Node::Expr(Expr::Number {
                        expr: 4,
                        pos: CodePlace::new(1, 9)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 2,
                        pos: CodePlace::new(1, 13)
                    })),
                    pos: CodePlace::new(1, 9),
                })),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_expr_test9() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"(1, 2, 3)").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Tuple {
                expr: vec![
                    arena.alloc(Node::Expr(Expr::Number {
                        expr: 1,
                        pos: CodePlace::new(1, 2)
                    })),
                    arena.alloc(Node::Expr(Expr::Number {
                        expr: 2,
                        pos: CodePlace::new(1, 5)
                    })),
                    arena.alloc(Node::Expr(Expr::Number {
                        expr: 3,
                        pos: CodePlace::new(1, 8)
                    }))
                ],
                pos: CodePlace::new(1, 2)
            }))
        );
    }

    #[test]
    fn parse_expr_test10() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"-(1 + 2)").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Unary {
                op: Cow::Borrowed("-"),
                expr: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("+"),
                    left: arena.alloc(Node::Expr(Expr::Number {
                        expr: 1,
                        pos: CodePlace::new(1, 3)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 2,
                        pos: CodePlace::new(1, 7)
                    })),
                    pos: CodePlace::new(1, 3),
                })),
                pos: CodePlace::new(1, 1),
            })),
        );
    }

    #[test]
    fn parse_expr_test11() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"a = s = u = r = a").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("="),
                left: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "a",
                    pos: CodePlace::new(1, 1)
                })),
                right: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("="),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "s",
                        pos: CodePlace::new(1, 5)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Binary {
                        op: Cow::Borrowed("="),
                        left: arena.alloc(Node::Expr(Expr::Ident {
                            expr: "u",
                            pos: CodePlace::new(1, 9)
                        })),
                        right: arena.alloc(Node::Expr(Expr::Binary {
                            op: Cow::Borrowed("="),
                            left: arena.alloc(Node::Expr(Expr::Ident {
                                expr: "r",
                                pos: CodePlace::new(1, 13)
                            })),
                            right: arena.alloc(Node::Expr(Expr::Ident {
                                expr: "a",
                                pos: CodePlace::new(1, 17)
                            })),
                            pos: CodePlace::new(1, 13),
                        })),
                        pos: CodePlace::new(1, 9),
                    })),
                    pos: CodePlace::new(1, 5),
                })),
                pos: CodePlace::new(1, 1),
            })),
        );
    }

    #[test]
    fn parse_expr_test12() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"3.14 + 'a'").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("+"),
                left: arena.alloc(Node::Expr(Expr::FloatingPoint {
                    expr: 3.14,
                    pos: CodePlace::new(1, 1)
                })),
                right: arena.alloc(Node::Expr(Expr::CharLiteral {
                    expr: 97,
                    pos: CodePlace::new(1, 8)
                })),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_variable_test1() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"const x: i32 = 314;").unwrap();

        let output = parse_variable(&arena, &tokens, false);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Stmt(Stmt::Const {
                name: "x",
                vartype: Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10)
                },
                value: Some(arena.alloc(Node::Expr(Expr::Number {
                    expr: 314,
                    pos: CodePlace::new(1, 16)
                }))),
                ispublic: false,
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_variable_test2() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"pub mut x: i32 = 314;").unwrap();

        let output = parse_variable(&arena, &tokens[1..], true);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Stmt(Stmt::Mut {
                name: "x",
                vartype: Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 12)
                },
                value: Some(arena.alloc(Node::Expr(Expr::Number {
                    expr: 314,
                    pos: CodePlace::new(1, 18)
                }))),
                ispublic: true,
                pos: CodePlace::new(1, 5),
            }))
        );
    }

    #[test]
    fn parse_group_test1() {
        let arena = Arena::new();

        let tokens: Vec<Token> = lexer(b"{x = 314;}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                        stmt: arena.alloc(Node::Expr(Expr::Binary {
                            op: Cow::Borrowed("="),
                            left: arena.alloc(Node::Expr(Expr::Ident {
                                expr: "x",
                                pos: CodePlace::new(1, 2)
                            })),
                            right: arena.alloc(Node::Expr(Expr::Number {
                                expr: 314,
                                pos: CodePlace::new(1, 6)
                            })),
                            pos: CodePlace::new(1, 2),
                        })),
                        pos: CodePlace::new(1, 2)
                    }))],
                    pos: CodePlace::new(1, 2)
                })),
                pos: CodePlace::new(1, 1)
            }))]
        );
    }

    #[test]
    fn parse_function_test1() {
        let arena = Arena::new();

        let tokens = lexer(b"fn main() {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main",
                arguments: vec![],
                returntype: None,
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 12)
                })),
                ispublic: false,
                generics: Vec::new(),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_function_test2() {
        let arena = Arena::new();

        let tokens = lexer(b"fn main() -> i32 {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main",
                arguments: vec![],
                returntype: Some(Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 14)
                }),
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 19)
                })),
                ispublic: false,
                generics: Vec::new(),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_function_test3() {
        let arena = Arena::new();

        let tokens = lexer(b"fn main(x: i32) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main",
                arguments: vec![(
                    "x",
                    Type::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 12)
                    }
                )],
                returntype: None,
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 18)
                })),
                ispublic: false,
                generics: Vec::new(),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_function_test4() {
        let arena = Arena::new();

        let tokens = lexer(b"fn main(x: i32) -> i32 {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main",
                arguments: vec![(
                    "x",
                    Type::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 12)
                    }
                )],
                returntype: Some(Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 20)
                }),
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 25)
                })),
                ispublic: false,
                generics: Vec::new(),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_function_test5() {
        let arena = Arena::new();

        let tokens = lexer(b"pub fn main() {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main",
                arguments: vec![],
                returntype: None,
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 16)
                })),
                ispublic: true,
                generics: Vec::new(),
                pos: CodePlace::new(1, 5),
            }))]
        );
    }

    #[test]
    fn parse_function_test7() {
        let arena = Arena::new();

        let tokens = lexer(b"fn fnc(self) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "fnc",
                arguments: vec![(
                    "self",
                    Type::Normal {
                        name: "self",
                        pos: CodePlace::new(1, 8)
                    }
                )],
                returntype: None,
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 15)
                })),
                ispublic: false,
                generics: Vec::new(),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_function_test8() {
        let arena = Arena::new();

        let tokens = lexer(b"fn fnc(self*) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "fnc",
                arguments: vec![(
                    "self",
                    Type::Pointer {
                        ty: Box::new(Type::Normal {
                            name: "self",
                            pos: CodePlace::new(1, 8)
                        }),
                        pos: CodePlace::new(1, 8)
                    }
                )],
                returntype: None,
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
                generics: Vec::new(),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_function_test9() {
        let arena = Arena::new();

        let tokens = lexer(b"fn main(x: i32, y: i32) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "main",
                arguments: vec![
                    (
                        "x",
                        Type::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 12),
                        }
                    ),
                    (
                        "y",
                        Type::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 20),
                        }
                    )
                ],
                returntype: None,
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 26)
                })),
                ispublic: false,
                generics: Vec::new(),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_function_test10() {
        let arena = Arena::new();

        let tokens = lexer(b"fn genericfnc() generic T {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "genericfnc",
                arguments: Vec::new(),
                returntype: None,
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: Vec::new(),
                    pos: CodePlace::new(1, 28),
                })),
                ispublic: false,
                generics: vec![("T", Vec::new()),],
                pos: CodePlace::new(1, 1),
            }))],
        );
    }

    #[test]
    fn parse_function_test11() {
        let arena = Arena::new();

        let tokens = lexer(b"fn fnc() -> never {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                name: "fnc",
                arguments: Vec::new(),
                returntype: Some(Type::Never(CodePlace::new(1, 13))),
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: Vec::new(),
                    pos: CodePlace::new(1, 20),
                })),
                ispublic: false,
                generics: Vec::new(),
                pos: CodePlace::new(1, 1),
            }))],
        );
    }

    #[test]
    fn parse_while_test1() {
        let arena = Arena::new();

        let tokens = lexer(b"while(x < 10) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::While {
                cond: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("<"),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "x",
                        pos: CodePlace::new(1, 7)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 10,
                        pos: CodePlace::new(1, 11)
                    })),
                    pos: CodePlace::new(1, 7),
                })),
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: Vec::new(),
                    pos: CodePlace::new(1, 16)
                })),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_for_test1() {
        let arena = Arena::new();

        let tokens = lexer(b"for(i = 0; i < 10; i += 1;) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::For {
                init: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("="),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "i",
                        pos: CodePlace::new(1, 5)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 0,
                        pos: CodePlace::new(1, 9)
                    })),
                    pos: CodePlace::new(1, 5),
                }))),
                cond: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("<"),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "i",
                        pos: CodePlace::new(1, 12)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 10,
                        pos: CodePlace::new(1, 16)
                    })),
                    pos: CodePlace::new(1, 12),
                }))),
                update: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("+="),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "i",
                        pos: CodePlace::new(1, 20)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 1,
                        pos: CodePlace::new(1, 25)
                    })),
                    pos: CodePlace::new(1, 20),
                }))),
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: Vec::new(),
                    pos: CodePlace::new(1, 30)
                })),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_for_test2() {
        let arena = Arena::new();

        let tokens = lexer(b"for(;;;) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::For {
                init: None,
                cond: None,
                update: None,
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: Vec::new(),
                    pos: CodePlace::new(1, 11)
                })),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_for_test3() {
        let arena = Arena::new();

        let tokens = lexer(b"for(i = 0;; i += 1;) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::For {
                init: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("="),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "i",
                        pos: CodePlace::new(1, 5)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 0,
                        pos: CodePlace::new(1, 9)
                    })),
                    pos: CodePlace::new(1, 5),
                }))),
                cond: None,
                update: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("+="),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "i",
                        pos: CodePlace::new(1, 13)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 1,
                        pos: CodePlace::new(1, 18)
                    })),
                    pos: CodePlace::new(1, 13),
                }))),
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: Vec::new(),
                    pos: CodePlace::new(1, 23)
                })),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_for_test4() {
        let arena = Arena::new();

        let tokens = lexer(b"for(;i < 10;;) {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::For {
                init: None,
                cond: Some(arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("<"),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "i",
                        pos: CodePlace::new(1, 6)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 10,
                        pos: CodePlace::new(1, 10)
                    })),
                    pos: CodePlace::new(1, 6),
                }))),
                update: None,
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: Vec::new(),
                    pos: CodePlace::new(1, 17)
                })),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_foreach_test() {
        let arena = Arena::new();

        let tokens = lexer(b"foreach(n: i32 in numbers) {}").unwrap();

        let output = parse_foreach(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Stmt(Stmt::Foreach {
                variable: "n",
                vartype: Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 12)
                },
                iter: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "numbers",
                    pos: CodePlace::new(1, 19)
                })),
                body: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 29)
                })),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_function_call_test1() {
        let arena = Arena::new();

        let tokens = lexer(b"foo()").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Call {
                func: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "foo",
                    pos: CodePlace::new(1, 1)
                })),
                args: Vec::new(),
                pos: CodePlace::new(1, 4),
            }))
        );
    }

    #[test]
    fn parse_function_call_test2() {
        let arena = Arena::new();

        let tokens = lexer(b"foo(123, 456)").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Call {
                func: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "foo",
                    pos: CodePlace::new(1, 1)
                })),
                args: vec![
                    arena.alloc(Node::Expr(Expr::Number {
                        expr: 123,
                        pos: CodePlace::new(1, 5)
                    })),
                    arena.alloc(Node::Expr(Expr::Number {
                        expr: 456,
                        pos: CodePlace::new(1, 10)
                    }))
                ],
                pos: CodePlace::new(1, 4),
            }))
        );
    }

    #[test]
    fn parse_if_test1() {
        let arena = Arena::new();

        let tokens = lexer(b"if (a > b) {}").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason").0,
            arena.alloc(Node::Expr(Expr::If {
                condition: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed(">"),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "a",
                        pos: CodePlace::new(1, 5)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "b",
                        pos: CodePlace::new(1, 9)
                    })),
                    pos: CodePlace::new(1, 5),
                })),
                then: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 13)
                })),
                elsebranch: None,
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_if_test2() {
        let arena = Arena::new();

        let tokens = lexer(b"if (a > b) {fnc();}").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason").0,
            arena.alloc(Node::Expr(Expr::If {
                condition: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed(">"),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "a",
                        pos: CodePlace::new(1, 5)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "b",
                        pos: CodePlace::new(1, 9)
                    })),
                    pos: CodePlace::new(1, 5),
                })),
                then: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                        stmt: arena.alloc(Node::Expr(Expr::Call {
                            func: arena.alloc(Node::Expr(Expr::Ident {
                                expr: "fnc",
                                pos: CodePlace::new(1, 13)
                            })),
                            args: vec![],
                            pos: CodePlace::new(1, 16),
                        })),
                        pos: CodePlace::new(1, 13)
                    }))],
                    pos: CodePlace::new(1, 13)
                })),
                elsebranch: None,
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_if_test3() {
        let arena = Arena::new();

        let tokens = lexer(b"if (a > b) {} else {}").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason").0,
            arena.alloc(Node::Expr(Expr::If {
                condition: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed(">"),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "a",
                        pos: CodePlace::new(1, 5)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "b",
                        pos: CodePlace::new(1, 9),
                    })),
                    pos: CodePlace::new(1, 5),
                })),
                then: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 13)
                })),
                elsebranch: Some(arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 21)
                }))),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_if_test4() {
        let arena = Arena::new();

        let tokens = lexer(b"if (a > b) {} else if (a < b) {} else {}").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason").0,
            arena.alloc(Node::Expr(Expr::If {
                condition: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed(">"),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "a",
                        pos: CodePlace::new(1, 5)
                    })),
                    right: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "b",
                        pos: CodePlace::new(1, 9)
                    })),
                    pos: CodePlace::new(1, 5),
                })),
                then: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![],
                    pos: CodePlace::new(1, 13)
                })),
                elsebranch: Some(arena.alloc(Node::Expr(Expr::If {
                    condition: arena.alloc(Node::Expr(Expr::Binary {
                        op: Cow::Borrowed("<"),
                        left: arena.alloc(Node::Expr(Expr::Ident {
                            expr: "a",
                            pos: CodePlace::new(1, 24)
                        })),
                        right: arena.alloc(Node::Expr(Expr::Ident {
                            expr: "b",
                            pos: CodePlace::new(1, 28)
                        })),
                        pos: CodePlace::new(1, 24),
                    })),
                    then: arena.alloc(Node::Expr(Expr::Block {
                        expr: vec![],
                        pos: CodePlace::new(1, 32)
                    })),
                    elsebranch: Some(arena.alloc(Node::Expr(Expr::Block {
                        expr: vec![],
                        pos: CodePlace::new(1, 40)
                    }))),
                    pos: CodePlace::new(1, 20),
                }))),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_if_test5() {
        let arena = Arena::new();

        let tokens = lexer(b"const max: i32 = if (a > b) {return a;} else {return b;};").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Const {
                name: "max",
                vartype: Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 12)
                },
                value: Some(arena.alloc(Node::Expr(Expr::If {
                    condition: arena.alloc(Node::Expr(Expr::Binary {
                        op: Cow::Borrowed(">"),
                        left: arena.alloc(Node::Expr(Expr::Ident {
                            expr: "a",
                            pos: CodePlace::new(1, 22)
                        })),
                        right: arena.alloc(Node::Expr(Expr::Ident {
                            expr: "b",
                            pos: CodePlace::new(1, 26)
                        })),
                        pos: CodePlace::new(1, 22),
                    })),
                    then: arena.alloc(Node::Expr(Expr::Block {
                        expr: vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                            stmt: arena.alloc(Node::Expr(Expr::Return {
                                expr: arena.alloc(Node::Expr(Expr::Ident {
                                    expr: "a",
                                    pos: CodePlace::new(1, 37)
                                })),
                                pos: CodePlace::new(1, 30),
                            })),
                            pos: CodePlace::new(1, 30)
                        }))],
                        pos: CodePlace::new(1, 30)
                    })),
                    elsebranch: Some(arena.alloc(Node::Expr(Expr::Block {
                        expr: vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                            stmt: arena.alloc(Node::Expr(Expr::Return {
                                expr: arena.alloc(Node::Expr(Expr::Ident {
                                    expr: "b",
                                    pos: CodePlace::new(1, 54)
                                })),
                                pos: CodePlace::new(1, 47),
                            })),
                            pos: CodePlace::new(1, 47)
                        }))],
                        pos: CodePlace::new(1, 47)
                    }))),
                    pos: CodePlace::new(1, 18),
                }))),
                ispublic: false,
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_struct_test1() {
        let arena = Arena::new();

        let tokens = lexer(b"struct X {a: i32; pub b: i32; c: i32;}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Struct {
                name: "X",
                fields: vec![
                    (
                        "a",
                        Type::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 14)
                        },
                        false
                    ),
                    (
                        "b",
                        Type::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 26)
                        },
                        true
                    ),
                    (
                        "c",
                        Type::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 34)
                        },
                        false
                    )
                ],
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: false,
                generics: Vec::new(),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_struct_test2() {
        let arena = Arena::new();

        let tokens = lexer(b"struct X {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Struct {
                name: "X",
                fields: Vec::new(),
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: false,
                generics: Vec::new(),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_struct_test3() {
        let arena = Arena::new();

        let tokens = lexer(b"pub struct X {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Struct {
                name: "X",
                fields: Vec::new(),
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: true,
                generics: Vec::new(),
                pos: CodePlace::new(1, 5),
            }))]
        );
    }

    #[test]
    fn parse_struct_test4() {
        let arena = Arena::new();

        let tokens = lexer(b"struct X {pub fn shift_x(self*) {}}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Struct {
                name: "X",
                fields: Vec::new(),
                methods: vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                    name: "shift_x",
                    arguments: vec![(
                        "self",
                        Type::Pointer {
                            ty: Box::new(Type::Normal {
                                name: "self",
                                pos: CodePlace::new(1, 26)
                            }),
                            pos: CodePlace::new(1, 26)
                        }
                    )],
                    returntype: None,
                    body: arena.alloc(Node::Expr(Expr::Block {
                        expr: Vec::new(),
                        pos: CodePlace::new(1, 34)
                    })),
                    ispublic: true,
                    generics: Vec::new(),
                    pos: CodePlace::new(1, 15),
                }))],
                overloads: Vec::new(),
                ispublic: false,
                generics: Vec::new(),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_struct_test5() {
        let arena = Arena::new();

        let tokens = lexer(b"struct X {pub operator +(self, other: X) -> X {return X;} pub operator --(self) -> X {return X;}}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Struct {
                name: "X",
                fields: Vec::new(),
                methods: Vec::new(),
                overloads: vec![
                    arena.alloc(Node::Stmt(Stmt::Overload {
                        op: "+",
                        selfarg: Type::Normal {
                            name: "self",
                            pos: CodePlace::new(1, 26)
                        },
                        other: Some((
                            "other",
                            Type::Normal {
                                name: "X",
                                pos: CodePlace::new(1, 39)
                            }
                        )),
                        returntype: Some(Type::Normal {
                            name: "X",
                            pos: CodePlace::new(1, 45)
                        }),
                        block: arena.alloc(Node::Expr(Expr::Block {
                            expr: vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                                stmt: arena.alloc(Node::Expr(Expr::Return {
                                    expr: arena.alloc(Node::Expr(Expr::Ident {
                                        expr: "X",
                                        pos: CodePlace::new(1, 55)
                                    })),
                                    pos: CodePlace::new(1, 48)
                                })),
                                pos: CodePlace::new(1, 48)
                            }))],
                            pos: CodePlace::new(1, 48)
                        })),
                        ispublic: true,
                        pos: CodePlace::new(1, 24),
                    })),
                    arena.alloc(Node::Stmt(Stmt::Overload {
                        op: "--",
                        selfarg: Type::Normal {
                            name: "self",
                            pos: CodePlace::new(1, 75)
                        },
                        other: None,
                        returntype: Some(Type::Normal {
                            name: "X",
                            pos: CodePlace::new(1, 84)
                        }),
                        block: arena.alloc(Node::Expr(Expr::Block {
                            expr: vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                                stmt: arena.alloc(Node::Expr(Expr::Return {
                                    expr: arena.alloc(Node::Expr(Expr::Ident {
                                        expr: "X",
                                        pos: CodePlace::new(1, 94)
                                    })),
                                    pos: CodePlace::new(1, 87)
                                })),
                                pos: CodePlace::new(1, 87)
                            }))],
                            pos: CodePlace::new(1, 87)
                        })),
                        ispublic: true,
                        pos: CodePlace::new(1, 72),
                    }))
                ],
                ispublic: false,
                generics: Vec::new(),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_struct_test6() {
        let arena = Arena::new();

        let tokens = lexer(b"struct X generic T {}").unwrap();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.unwrap().0,
            vec![arena.alloc(Node::Stmt(Stmt::Struct {
                name: "X",
                fields: Vec::new(),
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: false,
                generics: vec![("T", Vec::new()),],
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_type_test1() {
        let tokens = lexer(b"i32").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Normal {
                name: "i32",
                pos: CodePlace::new(1, 1)
            },
        );
    }

    #[test]
    fn parse_type_test2() {
        let tokens = lexer(b"vec<i32>").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Generic {
                genericname: "vec",
                generictype: vec![Box::new(Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 5)
                })],
                pos: CodePlace::new(1, 1),
            },
        );
    }

    #[test]
    fn parse_type_test3() {
        let tokens = lexer(b"(i32, vec<i32>)").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Tuple {
                ty: vec![
                    Box::new(Type::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 2)
                    }),
                    Box::new(Type::Generic {
                        genericname: "vec",
                        generictype: vec![Box::new(Type::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 11)
                        })],
                        pos: CodePlace::new(1, 7),
                    }),
                ],
                pos: CodePlace::new(1, 1)
            },
        );
    }

    #[test]
    fn parse_type_test4() {
        let tokens = lexer(b"()").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Unit(CodePlace::new(1, 1)),
        );
    }

    #[test]
    fn parse_type_test5() {
        let tokens = lexer(b"[10]i32").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Array {
                size: Some(arena.alloc(Node::Expr(Expr::Number {
                    expr: 10,
                    pos: CodePlace::new(1, 2)
                }))),
                arrtype: Box::new(Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 5)
                }),
                pos: CodePlace::new(1, 1),
            },
        );
    }

    #[test]
    fn parse_type_test6() {
        let tokens = lexer(b"[:]i32").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Slice {
                slicetype: Box::new(Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 4)
                }),
                pos: CodePlace::new(1, 1),
            },
        );
    }

    #[test]
    fn parse_type_test7() {
        let tokens = lexer(b"[_]i32").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Array {
                size: None,
                arrtype: Box::new(Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 4)
                }),
                pos: CodePlace::new(1, 1),
            },
        );
    }

    #[test]
    fn parse_type_test8() {
        let tokens = lexer(b"type<i32, i32, (i32, i32)>").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Generic {
                genericname: "type",
                generictype: vec![
                    Box::new(Type::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 6)
                    }),
                    Box::new(Type::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 11)
                    }),
                    Box::new(Type::Tuple {
                        ty: vec![
                            Box::new(Type::Normal {
                                name: "i32",
                                pos: CodePlace::new(1, 17)
                            }),
                            Box::new(Type::Normal {
                                name: "i32",
                                pos: CodePlace::new(1, 22)
                            }),
                        ],
                        pos: CodePlace::new(1, 16)
                    }),
                ],
                pos: CodePlace::new(1, 1),
            }
        );
    }

    #[test]
    fn parse_type_test9() {
        let tokens = lexer(b"type<i32, i32, (i32, i32)>**").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Pointer {
                ty: Box::new(Type::Pointer {
                    ty: Box::new(Type::Generic {
                        genericname: "type",
                        generictype: vec![
                            Box::new(Type::Normal {
                                name: "i32",
                                pos: CodePlace::new(1, 6)
                            }),
                            Box::new(Type::Normal {
                                name: "i32",
                                pos: CodePlace::new(1, 11)
                            }),
                            Box::new(Type::Tuple {
                                ty: vec![
                                    Box::new(Type::Normal {
                                        name: "i32",
                                        pos: CodePlace::new(1, 17)
                                    }),
                                    Box::new(Type::Normal {
                                        name: "i32",
                                        pos: CodePlace::new(1, 22)
                                    }),
                                ],
                                pos: CodePlace::new(1, 16)
                            }),
                        ],
                        pos: CodePlace::new(1, 1),
                    }),
                    pos: CodePlace::new(1, 1)
                }),
                pos: CodePlace::new(1, 1)
            }
        );
    }

    #[test]
    fn parse_type_test10() {
        let tokens = lexer(b"util.Point*").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Pointer {
                ty: Box::new(Type::Module {
                    modtype: Box::new(Type::Normal {
                        name: "util",
                        pos: CodePlace::new(1, 1)
                    }),
                    modfield: "Point",
                    pos: CodePlace::new(1, 1),
                }),
                pos: CodePlace::new(1, 1)
            }
        );
    }

    #[test]
    fn parse_type_test11() {
        let tokens = lexer(b"util.structs.Point*").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Pointer {
                ty: Box::new(Type::Module {
                    modtype: Box::new(Type::Module {
                        modtype: Box::new(Type::Normal {
                            name: "util",
                            pos: CodePlace::new(1, 1)
                        }),
                        modfield: "structs",
                        pos: CodePlace::new(1, 1),
                    }),
                    modfield: "Point",
                    pos: CodePlace::new(1, 1),
                }),
                pos: CodePlace::new(1, 1)
            }
        );
    }

    #[test]
    fn parse_type_test12() {
        let tokens = lexer(b"i32?").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Optional {
                ty: Box::new(Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 1)
                }),
                pos: CodePlace::new(1, 1)
            }
        );
    }

    #[test]
    fn parse_type_test13() {
        let tokens = lexer(b"never").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Never(CodePlace::new(1, 1))
        );
    }

    #[test]
    fn parse_type_test14() {
        let tokens = lexer(b"fn<i32(u32, u64)>").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::FunctionPointer {
                returntype: Box::new(Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 4),
                }),
                parameters: vec![
                    Type::Normal {
                        name: "u32",
                        pos: CodePlace::new(1, 8),
                    },
                    Type::Normal {
                        name: "u64",
                        pos: CodePlace::new(1, 13),
                    }
                ],
                pos: CodePlace::new(1, 1),
            },
        );
    }

    #[test]
    fn parse_type_test15() {
        let tokens = lexer(b"fn<()()>*?").unwrap();

        let arena = Arena::new();

        let output = parse_type(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            Type::Optional {
                ty: Box::new(Type::Pointer {
                    ty: Box::new(Type::FunctionPointer {
                        returntype: Box::new(Type::Unit(CodePlace::new(1, 4))),
                        parameters: Vec::new(),
                        pos: CodePlace::new(1, 1),
                    }),
                    pos: CodePlace::new(1, 1),
                }),
                pos: CodePlace::new(1, 1),
            }
        );
    }

    #[test]
    fn parse_return_test() {
        let tokens = lexer(b"return 314;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Return {
                    expr: arena.alloc(Node::Expr(Expr::Number {
                        expr: 314,
                        pos: CodePlace::new(1, 8)
                    })),
                    pos: CodePlace::new(1, 1)
                })),
                pos: CodePlace::new(1, 1)
            }))]
        );
    }

    #[test]
    fn parse_memalloc_test1() {
        let tokens = lexer(b"new i32").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason."),
            (
                &*arena.alloc(Node::Expr(Expr::New {
                    islocal: false,
                    ty: Either::Left(Type::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 5)
                    }),
                    pos: CodePlace::new(1, 1)
                })),
                2
            )
        );
    }

    #[test]
    fn parse_memalloc_test2() {
        let tokens = lexer(b"local new i32").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason."),
            (
                &*arena.alloc(Node::Expr(Expr::New {
                    islocal: true,
                    ty: Either::Left(Type::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 11)
                    }),
                    pos: CodePlace::new(1, 1),
                })),
                3
            )
        );
    }

    #[test]
    fn parse_memalloc_test3() {
        let tokens = lexer(b"mut x: [_]i32 = new [3]i32;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Mut {
                name: "x",
                vartype: Type::Array {
                    size: None,
                    arrtype: Box::new(Type::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 11)
                    }),
                    pos: CodePlace::new(1, 8),
                },
                value: Some(arena.alloc(Node::Expr(Expr::New {
                    islocal: false,
                    ty: Either::Left(Type::Array {
                        size: Some(arena.alloc(Node::Expr(Expr::Number {
                            expr: 3,
                            pos: CodePlace::new(1, 22)
                        }))),
                        arrtype: Box::new(Type::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 24)
                        }),
                        pos: CodePlace::new(1, 21),
                    }),
                    pos: CodePlace::new(1, 17),
                }))),
                ispublic: false,
                pos: CodePlace::new(1, 1),
            }))],
        );
    }

    #[test]
    fn parse_memalloc_test4() {
        let tokens = lexer(b"mut x: Container = new Container {a: b};").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Mut {
                name: "x",
                vartype: Type::Normal {
                    name: "Container",
                    pos: CodePlace::new(1, 8)
                },
                value: Some(arena.alloc(Node::Expr(Expr::New {
                    islocal: false,
                    ty: Either::Right(arena.alloc(Node::Expr(Expr::StructObj {
                        structobj: arena.alloc(Node::Expr(Expr::Ident {
                            expr: "Container",
                            pos: CodePlace::new(1, 24)
                        })),
                        fields: vec![(
                            "a",
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "b",
                                pos: CodePlace::new(1, 38)
                            }))
                        )],
                        pos: CodePlace::new(1, 34)
                    }))),
                    pos: CodePlace::new(1, 20)
                }))),
                ispublic: false,
                pos: CodePlace::new(1, 1),
            }))],
        );
    }

    #[test]
    fn parse_memalloc_test5() {
        let tokens = lexer(b"mut x: Container = new utils.Container {a: b};").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Mut {
                name: "x",
                vartype: Type::Normal {
                    name: "Container",
                    pos: CodePlace::new(1, 8)
                },
                value: Some(arena.alloc(Node::Expr(Expr::New {
                    islocal: false,
                    ty: Either::Right(arena.alloc(Node::Expr(Expr::StructObj {
                        structobj: arena.alloc(Node::Expr(Expr::Member {
                            obj: arena.alloc(Node::Expr(Expr::Ident {
                                expr: "utils",
                                pos: CodePlace::new(1, 24)
                            })),
                            field: "Container",
                            dereferencing: false,
                            pos: CodePlace::new(1, 30)
                        })),
                        fields: vec![(
                            "a",
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "b",
                                pos: CodePlace::new(1, 44)
                            }))
                        )],
                        pos: CodePlace::new(1, 40),
                    }))),
                    pos: CodePlace::new(1, 20),
                }))),
                ispublic: false,
                pos: CodePlace::new(1, 1),
            }))],
        );
    }

    #[test]
    fn parse_structinit_test1() {
        let tokens = lexer(b"Container {id: id, data: new vec<string>}").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::StructObj {
                structobj: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "Container",
                    pos: CodePlace::new(1, 1)
                })),
                fields: vec![
                    (
                        "id",
                        arena.alloc(Node::Expr(Expr::Ident {
                            expr: "id",
                            pos: CodePlace::new(1, 16)
                        }))
                    ),
                    (
                        "data",
                        arena.alloc(Node::Expr(Expr::New {
                            islocal: false,
                            ty: Either::Left(Type::Generic {
                                genericname: "vec",
                                generictype: vec![Box::new(Type::Normal {
                                    name: "string",
                                    pos: CodePlace::new(1, 34)
                                })],
                                pos: CodePlace::new(1, 30),
                            }),
                            pos: CodePlace::new(1, 26),
                        }))
                    )
                ],
                pos: CodePlace::new(1, 11),
            }))
        );
    }

    #[test]
    fn parse_structinit_test2() {
        let tokens = lexer(b"Container {}").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::StructObj {
                structobj: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "Container",
                    pos: CodePlace::new(1, 1)
                })),
                fields: vec![],
                pos: CodePlace::new(1, 11)
            }))
        );
    }

    #[test]
    fn parse_structinit_test3() {
        let tokens = lexer(b"utils.Container {}").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::StructObj {
                structobj: arena.alloc(Node::Expr(Expr::Member {
                    obj: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "utils",
                        pos: CodePlace::new(1, 1)
                    })),
                    field: "Container",
                    dereferencing: false,
                    pos: CodePlace::new(1, 7),
                })),
                fields: vec![],
                pos: CodePlace::new(1, 17),
            }))
        );
    }

    #[test]
    fn parse_member_access_test1() {
        let tokens = lexer(b"structobj.fielda").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Member {
                obj: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "structobj",
                    pos: CodePlace::new(1, 1)
                })),
                field: "fielda",
                dereferencing: false,
                pos: CodePlace::new(1, 11),
            }))
        );
    }

    #[test]
    fn parse_member_access_test2() {
        let tokens = lexer(b"const x: i32 = structobj.fielda.fieldb;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);
        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Const {
                name: "x",
                vartype: Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10)
                },
                value: Some(arena.alloc(Node::Expr(Expr::Member {
                    obj: arena.alloc(Node::Expr(Expr::Member {
                        obj: arena.alloc(Node::Expr(Expr::Ident {
                            expr: "structobj",
                            pos: CodePlace::new(1, 16)
                        })),
                        field: "fielda",
                        dereferencing: false,
                        pos: CodePlace::new(1, 26)
                    })),
                    field: "fieldb",
                    dereferencing: false,
                    pos: CodePlace::new(1, 33),
                }))),
                ispublic: false,
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_member_access_test3() {
        let tokens = lexer(b"structobj->fielda").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Member {
                obj: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "structobj",
                    pos: CodePlace::new(1, 1)
                })),
                field: "fielda",
                dereferencing: true,
                pos: CodePlace::new(1, 12),
            }))
        );
    }

    #[test]
    fn parse_increment_postfix_test() {
        let tokens = lexer(b"i++").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::IncrementPostfix {
                expr: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "i",
                    pos: CodePlace::new(1, 1)
                })),
                pos: CodePlace::new(1, 2)
            }))
        );
    }

    #[test]
    fn parse_increment_prefix_test() {
        let tokens = lexer(b"++i").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::IncrementPrefix {
                expr: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "i",
                    pos: CodePlace::new(1, 3)
                })),
                pos: CodePlace::new(1, 1)
            }))
        );
    }

    #[test]
    fn parse_decrement_postfix_test() {
        let tokens = lexer(b"i--").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::DecrementPostfix {
                expr: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "i",
                    pos: CodePlace::new(1, 1)
                })),
                pos: CodePlace::new(1, 2)
            }))
        );
    }

    #[test]
    fn parse_decrement_prefix_test() {
        let tokens = lexer(b"--i").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::DecrementPrefix {
                expr: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "i",
                    pos: CodePlace::new(1, 3)
                })),
                pos: CodePlace::new(1, 1)
            }))
        );
    }

    #[test]
    fn parse_postfix_test() {
        let tokens = lexer(b"const x: i32 = i++;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Const {
                name: "x",
                vartype: Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10)
                },
                value: Some(arena.alloc(Node::Expr(Expr::IncrementPostfix {
                    expr: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "i",
                        pos: CodePlace::new(1, 16)
                    })),
                    pos: CodePlace::new(1, 17)
                }))),
                ispublic: false,
                pos: CodePlace::new(1, 1)
            }))]
        );
    }

    #[test]
    fn parse_array_test() {
        let tokens = lexer(b"[1, 2, 3]").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Array {
                expr: vec![
                    arena.alloc(Node::Expr(Expr::Number {
                        expr: 1,
                        pos: CodePlace::new(1, 2)
                    })),
                    arena.alloc(Node::Expr(Expr::Number {
                        expr: 2,
                        pos: CodePlace::new(1, 5)
                    })),
                    arena.alloc(Node::Expr(Expr::Number {
                        expr: 3,
                        pos: CodePlace::new(1, 8)
                    }))
                ],
                pos: CodePlace::new(1, 1)
            }))
        );
    }

    #[test]
    fn parse_move_test() {
        let tokens = lexer(b"const x: Container* = move contobj;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Const {
                name: "x",
                vartype: Type::Pointer {
                    ty: Box::new(Type::Normal {
                        name: "Container",
                        pos: CodePlace::new(1, 10)
                    }),
                    pos: CodePlace::new(1, 10)
                },
                value: Some(arena.alloc(Node::Expr(Expr::Move {
                    expr: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "contobj",
                        pos: CodePlace::new(1, 28)
                    })),
                    pos: CodePlace::new(1, 23)
                }))),
                ispublic: false,
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_defer_test1() {
        let tokens = lexer(b"defer x = 1;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Defer {
                stmt: arena.alloc(Node::Expr(Expr::Binary {
                    op: Cow::Borrowed("="),
                    left: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "x",
                        pos: CodePlace::new(1, 7),
                    })),
                    right: arena.alloc(Node::Expr(Expr::Number {
                        expr: 1,
                        pos: CodePlace::new(1, 11)
                    })),
                    pos: CodePlace::new(1, 7),
                })),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_defer_test2() {
        let tokens = lexer(b"defer {x = 1; y = 2;}").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Defer {
                stmt: arena.alloc(Node::Expr(Expr::Block {
                    expr: vec![
                        arena.alloc(Node::Stmt(Stmt::ExprStmt {
                            stmt: arena.alloc(Node::Expr(Expr::Binary {
                                op: Cow::Borrowed("="),
                                left: arena.alloc(Node::Expr(Expr::Ident {
                                    expr: "x",
                                    pos: CodePlace::new(1, 8)
                                })),
                                right: arena.alloc(Node::Expr(Expr::Number {
                                    expr: 1,
                                    pos: CodePlace::new(1, 12)
                                })),
                                pos: CodePlace::new(1, 8),
                            })),
                            pos: CodePlace::new(1, 8)
                        })),
                        arena.alloc(Node::Stmt(Stmt::ExprStmt {
                            stmt: arena.alloc(Node::Expr(Expr::Binary {
                                op: Cow::Borrowed("="),
                                left: arena.alloc(Node::Expr(Expr::Ident {
                                    expr: "y",
                                    pos: CodePlace::new(1, 15)
                                })),
                                right: arena.alloc(Node::Expr(Expr::Number {
                                    expr: 2,
                                    pos: CodePlace::new(1, 19)
                                })),
                                pos: CodePlace::new(1, 15),
                            })),
                            pos: CodePlace::new(1, 15)
                        }))
                    ],
                    pos: CodePlace::new(1, 8)
                })),
                pos: CodePlace::new(1, 1)
            }))]
        );
    }

    #[test]
    fn parse_free_test() {
        let tokens = lexer(b"free x;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Free {
                    expr: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "x",
                        pos: CodePlace::new(1, 6)
                    })),
                    pos: CodePlace::new(1, 1)
                })),
                pos: CodePlace::new(1, 1)
            }))],
        );
    }

    #[test]
    fn parse_index_test() {
        let tokens = lexer(b"const x: i32 = a[1 + 2];").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Const {
                name: "x",
                vartype: Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10)
                },
                value: Some(arena.alloc(Node::Expr(Expr::Index {
                    obj: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "a",
                        pos: CodePlace::new(1, 16)
                    })),
                    index: arena.alloc(Node::Expr(Expr::Binary {
                        op: Cow::Borrowed("+"),
                        left: arena.alloc(Node::Expr(Expr::Number {
                            expr: 1,
                            pos: CodePlace::new(1, 18)
                        })),
                        right: arena.alloc(Node::Expr(Expr::Number {
                            expr: 2,
                            pos: CodePlace::new(1, 22)
                        })),
                        pos: CodePlace::new(1, 18),
                    })),
                    pos: CodePlace::new(1, 18),
                }))),
                ispublic: false,
                pos: CodePlace::new(1, 1),
            }))],
        );
    }

    #[test]
    fn parse_slice_test1() {
        let tokens = lexer(b"const x: i32 = a[1..2]; const x: i32 = a[1..=2]; const x: i32 = a[..2]; const x: i32 = a[..=2]; const x: i32 = a[1..];").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        let mut asts = Vec::new();

        let starts = [
            Some(&*arena.alloc(Node::Expr(Expr::Number {
                expr: 1,
                pos: CodePlace::new(1, 18),
            }))),
            Some(&*arena.alloc(Node::Expr(Expr::Number {
                expr: 1,
                pos: CodePlace::new(1, 42),
            }))),
            None,
            None,
            Some(&*arena.alloc(Node::Expr(Expr::Number {
                expr: 1,
                pos: CodePlace::new(1, 114),
            }))),
        ];
        let ends = [
            Some(&*arena.alloc(Node::Expr(Expr::Number {
                expr: 2,
                pos: CodePlace::new(1, 21),
            }))),
            Some(&*arena.alloc(Node::Expr(Expr::Number {
                expr: 2,
                pos: CodePlace::new(1, 46),
            }))),
            Some(&*arena.alloc(Node::Expr(Expr::Number {
                expr: 2,
                pos: CodePlace::new(1, 69),
            }))),
            Some(&*arena.alloc(Node::Expr(Expr::Number {
                expr: 2,
                pos: CodePlace::new(1, 93),
            }))),
            None,
        ];
        let indexpos = [21, 46, 70, 94, 115];
        let varpos = [1, 25, 50, 73, 97];
        let identpos = [16, 40, 65, 88, 112];
        let typos = [10, 34, 59, 82, 106];
        let inclusives = [false, true, false, true, false];

        for i in 0..5 {
            asts.push(arena.alloc(Node::Stmt(Stmt::Const {
                name: "x",
                vartype: Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, typos[i]),
                },
                value: Some(arena.alloc(Node::Expr(Expr::Slice {
                    obj: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "a",
                        pos: CodePlace::new(1, identpos[i]),
                    })),
                    start: starts[i],
                    end: ends[i],
                    inclusive: inclusives[i],
                    pos: CodePlace::new(1, indexpos[i]),
                }))),
                ispublic: false,
                pos: CodePlace::new(1, varpos[i]),
            })));
        }

        assert_eq!(output.expect("Function failed for no reason.").0, asts,);
    }

    #[test]
    fn parse_dereference_test1() {
        let tokens = lexer(b"*pointer").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Dereference {
                expr: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "pointer",
                    pos: CodePlace::new(1, 2)
                })),
                pos: CodePlace::new(1, 1)
            })),
        );
    }

    #[test]
    fn parse_dereference_test2() {
        let tokens = lexer(b"**doublepointer").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Dereference {
                expr: arena.alloc(Node::Expr(Expr::Dereference {
                    expr: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "doublepointer",
                        pos: CodePlace::new(1, 3)
                    })),
                    pos: CodePlace::new(1, 2)
                })),
                pos: CodePlace::new(1, 1)
            })),
        );
    }

    #[test]
    fn parse_attempt_test1() {
        let tokens = lexer(
            b"attempt (maybeval) {
    value(val) => {},
    null => {},
}",
        )
        .unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Attempt {
                    value: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "maybeval",
                        pos: CodePlace::new(1, 10)
                    })),
                    attempts: vec![
                        (
                            AttemptType::ValueMatch(Some("val")),
                            arena.alloc(Node::Expr(Expr::Block {
                                expr: Vec::new(),
                                pos: CodePlace::new(2, 20)
                            }))
                        ),
                        (
                            AttemptType::NullMatch,
                            arena.alloc(Node::Expr(Expr::Block {
                                expr: Vec::new(),
                                pos: CodePlace::new(3, 14)
                            }))
                        )
                    ],
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1)
            }))],
        );
    }

    #[test]
    fn parse_attempt_test2() {
        let tokens = lexer(
            b"attempt (maybeval) {
    value(val) => {},
    fail(e) => {},
}",
        )
        .unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Attempt {
                    value: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "maybeval",
                        pos: CodePlace::new(1, 10)
                    })),
                    attempts: vec![
                        (
                            AttemptType::ValueMatch(Some("val")),
                            arena.alloc(Node::Expr(Expr::Block {
                                expr: Vec::new(),
                                pos: CodePlace::new(2, 20)
                            })),
                        ),
                        (
                            AttemptType::FailMatch(Some("e")),
                            arena.alloc(Node::Expr(Expr::Block {
                                expr: Vec::new(),
                                pos: CodePlace::new(3, 17)
                            })),
                        ),
                    ],
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1)
            }))],
        );
    }

    #[test]
    fn parse_attempt_test3() {
        let tokens = lexer(
            b"const x: i32 = attempt (maybeval) {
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
                vartype: Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10)
                },
                value: Some(arena.alloc(Node::Expr(Expr::Attempt {
                    value: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "maybeval",
                        pos: CodePlace::new(1, 25)
                    })),
                    attempts: vec![
                        (
                            AttemptType::ValueMatch(Some("val")),
                            arena.alloc(Node::Expr(Expr::Block {
                                expr: Vec::new(),
                                pos: CodePlace::new(2, 20)
                            })),
                        ),
                        (
                            AttemptType::NullMatch,
                            arena.alloc(Node::Expr(Expr::Block {
                                expr: Vec::new(),
                                pos: CodePlace::new(3, 14)
                            })),
                        ),
                    ],
                    pos: CodePlace::new(1, 16),
                }))),
                ispublic: false,
                pos: CodePlace::new(1, 1),
            }))],
        );
    }

    #[test]
    fn parse_yield_test() {
        let tokens = lexer(b"yield 314;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Yield {
                    expr: arena.alloc(Node::Expr(Expr::Number {
                        expr: 314,
                        pos: CodePlace::new(1, 7)
                    })),
                    pos: CodePlace::new(1, 1)
                })),
                pos: CodePlace::new(1, 1)
            }))],
        );
    }

    #[test]
    fn parse_or_test() {
        let tokens = lexer(b"maybe_val or explosionEffectGoesHere").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("or"),
                left: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "maybe_val",
                    pos: CodePlace::new(1, 1)
                })),
                right: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "explosionEffectGoesHere",
                    pos: CodePlace::new(1, 14)
                })),
                pos: CodePlace::new(1, 1),
            })),
        );
    }

    #[test]
    fn parse_panic_test() {
        let tokens = lexer(b"panic \"good panics\";").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Panic {
                    expr: arena.alloc(Node::Expr(Expr::StrLiteral {
                        expr: Cow::Borrowed(b"good panics"),
                        pos: CodePlace::new(1, 7)
                    })),
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1)
            }))],
        );
    }

    #[test]
    fn parse_or_panic_test() {
        let tokens = lexer(b"maybe_val or panic \"good panics\"").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("or"),
                left: arena.alloc(Node::Expr(Expr::Ident {
                    expr: "maybe_val",
                    pos: CodePlace::new(1, 1)
                })),
                right: arena.alloc(Node::Expr(Expr::Panic {
                    expr: arena.alloc(Node::Expr(Expr::StrLiteral {
                        expr: Cow::Borrowed(b"good panics"),
                        pos: CodePlace::new(1, 20)
                    })),
                    pos: CodePlace::new(1, 14),
                })),
                pos: CodePlace::new(1, 1),
            })),
        );
    }

    #[test]
    fn parse_match_test1() {
        let tokens = lexer(b"match (x) { 1 => val, 2 => val2, _ => val3 }").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Match {
                    value: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "x",
                        pos: CodePlace::new(1, 8)
                    })),
                    matches: vec![
                        (
                            MatchType::SingleMatch {
                                matched: arena.alloc(Node::Expr(Expr::Number {
                                    expr: 1,
                                    pos: CodePlace::new(1, 13)
                                })),
                                pos: CodePlace::new(1, 13)
                            },
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "val",
                                pos: CodePlace::new(1, 18)
                            }))
                        ),
                        (
                            MatchType::SingleMatch {
                                matched: arena.alloc(Node::Expr(Expr::Number {
                                    expr: 2,
                                    pos: CodePlace::new(1, 23)
                                })),
                                pos: CodePlace::new(1, 23)
                            },
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "val2",
                                pos: CodePlace::new(1, 28)
                            }))
                        ),
                        (
                            MatchType::AnyMatch(CodePlace::new(1, 34)),
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "val3",
                                pos: CodePlace::new(1, 39)
                            }))
                        ),
                    ],
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1)
            }))]
        );
    }

    #[test]
    fn parse_match_test2() {
        let tokens = lexer(b"match (x) { 1..3 => val, 3..=4 => val2, _ => val3 }").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Match {
                    value: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "x",
                        pos: CodePlace::new(1, 8)
                    })),
                    matches: vec![
                        (
                            MatchType::RangeMatch {
                                begin: Some(arena.alloc(Node::Expr(Expr::Number {
                                    expr: 1,
                                    pos: CodePlace::new(1, 13)
                                }))),
                                end: Some(arena.alloc(Node::Expr(Expr::Number {
                                    expr: 3,
                                    pos: CodePlace::new(1, 16)
                                }))),
                                inclusive: false,
                                pos: CodePlace::new(1, 13),
                            },
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "val",
                                pos: CodePlace::new(1, 21)
                            }))
                        ),
                        (
                            MatchType::RangeMatch {
                                begin: Some(arena.alloc(Node::Expr(Expr::Number {
                                    expr: 3,
                                    pos: CodePlace::new(1, 26)
                                }))),
                                end: Some(arena.alloc(Node::Expr(Expr::Number {
                                    expr: 4,
                                    pos: CodePlace::new(1, 30)
                                }))),
                                inclusive: true,
                                pos: CodePlace::new(1, 26)
                            },
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "val2",
                                pos: CodePlace::new(1, 35)
                            }))
                        ),
                        (
                            MatchType::AnyMatch(CodePlace::new(1, 41)),
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "val3",
                                pos: CodePlace::new(1, 46)
                            }))
                        ),
                    ],
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1)
            }))]
        );
    }

    #[test]
    fn parse_match_test3() {
        let tokens = lexer(b"match (x) { 1.. => val, ..4 => val2, _ => val3 }").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Match {
                    value: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "x",
                        pos: CodePlace::new(1, 8)
                    })),
                    matches: vec![
                        (
                            MatchType::RangeMatch {
                                begin: Some(arena.alloc(Node::Expr(Expr::Number {
                                    expr: 1,
                                    pos: CodePlace::new(1, 13)
                                }))),
                                end: None,
                                inclusive: false,
                                pos: CodePlace::new(1, 13),
                            },
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "val",
                                pos: CodePlace::new(1, 20)
                            }))
                        ),
                        (
                            MatchType::RangeMatch {
                                begin: None,
                                end: Some(arena.alloc(Node::Expr(Expr::Number {
                                    expr: 4,
                                    pos: CodePlace::new(1, 27)
                                }))),
                                inclusive: false,
                                pos: CodePlace::new(1, 25),
                            },
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "val2",
                                pos: CodePlace::new(1, 32)
                            }))
                        ),
                        (
                            MatchType::AnyMatch(CodePlace::new(1, 38)),
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "val3",
                                pos: CodePlace::new(1, 43)
                            }))
                        ),
                    ],
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1)
            }))]
        );
    }

    #[test]
    fn parse_match_test4() {
        let tokens = lexer(b"match (x) { 1, 2 => val, 3, 1..4 => val2, _ => val3 }").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Match {
                    value: arena.alloc(Node::Expr(Expr::Ident {
                        expr: "x",
                        pos: CodePlace::new(1, 8),
                    })),
                    matches: vec![
                        (
                            MatchType::MultipleMatch {
                                matched: vec![
                                    Box::new(MatchType::SingleMatch {
                                        matched: arena.alloc(Node::Expr(Expr::Number {
                                            expr: 1,
                                            pos: CodePlace::new(1, 13)
                                        })),
                                        pos: CodePlace::new(1, 13)
                                    }),
                                    Box::new(MatchType::SingleMatch {
                                        matched: arena.alloc(Node::Expr(Expr::Number {
                                            expr: 2,
                                            pos: CodePlace::new(1, 16)
                                        })),
                                        pos: CodePlace::new(1, 16)
                                    }),
                                ],
                                pos: CodePlace::new(1, 13),
                            },
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "val",
                                pos: CodePlace::new(1, 21),
                            }))
                        ),
                        (
                            MatchType::MultipleMatch {
                                matched: vec![
                                    Box::new(MatchType::SingleMatch {
                                        matched: arena.alloc(Node::Expr(Expr::Number {
                                            expr: 3,
                                            pos: CodePlace::new(1, 26)
                                        })),
                                        pos: CodePlace::new(1, 26)
                                    }),
                                    Box::new(MatchType::RangeMatch {
                                        begin: Some(arena.alloc(Node::Expr(Expr::Number {
                                            expr: 1,
                                            pos: CodePlace::new(1, 29)
                                        }))),
                                        end: Some(arena.alloc(Node::Expr(Expr::Number {
                                            expr: 4,
                                            pos: CodePlace::new(1, 32)
                                        }))),
                                        inclusive: false,
                                        pos: CodePlace::new(1, 29)
                                    }),
                                ],
                                pos: CodePlace::new(1, 26),
                            },
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "val2",
                                pos: CodePlace::new(1, 37),
                            }))
                        ),
                        (
                            MatchType::AnyMatch(CodePlace::new(1, 43)),
                            arena.alloc(Node::Expr(Expr::Ident {
                                expr: "val3",
                                pos: CodePlace::new(1, 48),
                            }))
                        )
                    ],
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1)
            }))]
        );
    }

    #[test]
    fn parse_enum_test1() {
        let tokens = lexer(b"enum State : i32 {OFF = 0, ON, ERROR = 2}").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Enum {
                enumname: "State",
                enumtype: Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 14)
                },
                fields: vec![
                    (
                        "OFF",
                        Some(arena.alloc(Node::Expr(Expr::Number {
                            expr: 0,
                            pos: CodePlace::new(1, 25)
                        })))
                    ),
                    ("ON", None),
                    (
                        "ERROR",
                        Some(arena.alloc(Node::Expr(Expr::Number {
                            expr: 2,
                            pos: CodePlace::new(1, 40)
                        })))
                    ),
                ],
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: false,
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_enum_test2() {
        let tokens = lexer(b"pub enum State:u64 {}").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Enum {
                enumname: "State",
                enumtype: Type::Normal {
                    name: "u64",
                    pos: CodePlace::new(1, 16)
                },
                fields: Vec::new(),
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: true,
                pos: CodePlace::new(1, 5),
            }))]
        );
    }

    #[test]
    fn parse_enum_test3() {
        let tokens =
            lexer(b"pub enum State:u64 {pub fn is_working(self) -> bool {return true;} }").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Enum {
                enumname: "State",
                enumtype: Type::Normal {
                    name: "u64",
                    pos: CodePlace::new(1, 16)
                },
                fields: Vec::new(),
                methods: vec![arena.alloc(Node::Stmt(Stmt::FunctionDefinition {
                    name: "is_working",
                    arguments: vec![(
                        "self",
                        Type::Normal {
                            name: "self",
                            pos: CodePlace::new(1, 39)
                        }
                    )],
                    returntype: Some(Type::Normal {
                        name: "bool",
                        pos: CodePlace::new(1, 48)
                    }),
                    body: arena.alloc(Node::Expr(Expr::Block {
                        expr: vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                            stmt: arena.alloc(Node::Expr(Expr::Return {
                                expr: arena.alloc(Node::Expr(Expr::Boolean {
                                    expr: true,
                                    pos: CodePlace::new(1, 61)
                                })),
                                pos: CodePlace::new(1, 54),
                            })),
                            pos: CodePlace::new(1, 54)
                        }))],
                        pos: CodePlace::new(1, 54)
                    })),
                    ispublic: true,
                    generics: Vec::new(),
                    pos: CodePlace::new(1, 25),
                }))],
                overloads: Vec::new(),
                ispublic: true,
                pos: CodePlace::new(1, 5),
            }))]
        );
    }

    #[test]
    fn parse_enum_test4() {
        let tokens = lexer(
            b"pub enum State:u64 {pub operator +(self, other: State) -> State {return self;} }",
        )
        .unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::Enum {
                enumname: "State",
                enumtype: Type::Normal {
                    name: "u64",
                    pos: CodePlace::new(1, 16)
                },
                fields: Vec::new(),
                methods: Vec::new(),
                overloads: vec![arena.alloc(Node::Stmt(Stmt::Overload {
                    op: "+",
                    selfarg: Type::Normal {
                        name: "self",
                        pos: CodePlace::new(1, 36)
                    },
                    other: Some((
                        "other",
                        Type::Normal {
                            name: "State",
                            pos: CodePlace::new(1, 49)
                        }
                    )),
                    returntype: Some(Type::Normal {
                        name: "State",
                        pos: CodePlace::new(1, 59)
                    }),
                    block: arena.alloc(Node::Expr(Expr::Block {
                        expr: vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                            stmt: arena.alloc(Node::Expr(Expr::Return {
                                expr: arena.alloc(Node::Expr(Expr::Ident {
                                    expr: "self",
                                    pos: CodePlace::new(1, 73)
                                })),
                                pos: CodePlace::new(1, 66)
                            })),
                            pos: CodePlace::new(1, 66)
                        }))],
                        pos: CodePlace::new(1, 66)
                    })),
                    ispublic: true,
                    pos: CodePlace::new(1, 34),
                })),],
                ispublic: true,
                pos: CodePlace::new(1, 5),
            }))]
        );
    }

    #[test]
    fn parse_continue_test() {
        let tokens = lexer(b"continue;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Continue(CodePlace::new(1, 1)))),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_break_test() {
        let tokens = lexer(b"break;").unwrap();

        let arena = Arena::new();

        let output = parse_stmt(&arena, &tokens);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            vec![arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::Break(CodePlace::new(1, 1)))),
                pos: CodePlace::new(1, 1),
            }))]
        );
    }

    #[test]
    fn parse_bool_test() {
        let tokens = lexer(b"false || true").unwrap();

        let arena = Arena::new();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.expect("Function failed for no reason.").0,
            arena.alloc(Node::Expr(Expr::Binary {
                op: Cow::Borrowed("||"),
                left: arena.alloc(Node::Expr(Expr::Boolean {
                    expr: false,
                    pos: CodePlace::new(1, 1)
                })),
                right: arena.alloc(Node::Expr(Expr::Boolean {
                    expr: true,
                    pos: CodePlace::new(1, 10)
                })),
                pos: CodePlace::new(1, 1),
            }))
        );
    }

    #[test]
    fn parse_err_test1() {
        let tokens = lexer(b"const x = 10").unwrap();

        let arena = Arena::new();

        let output = parse(&arena, &tokens);

        assert_eq!(
            output.expect_err("Function didn't fail."),
            vec![
                (ParserError::UnexpectedToken, CodePlace::new(1, 9)),
                (ParserError::UnexpectedToken, CodePlace::new(1, 11)),
                (ParserError::UnexpectedToken, CodePlace::new(1, 11))
            ],
        );
    }

    #[test]
    fn parse_err_test2() {
        let tokens = lexer(b"fn x(a i32) {}").unwrap();

        let arena = Arena::new();

        let output = parse(&arena, &tokens);

        assert_eq!(
            output.expect_err("Function didn't fail."),
            vec![(ParserError::UnexpectedToken, CodePlace::new(1, 8)),],
        );
    }

    #[test]
    fn asttraversal_test1() {
        let tokens = lexer(b"if (x > 5) {} else {}").unwrap();

        let arena = Arena::new();

        let output = parse(&arena, &tokens);

        assert_eq!(
            output.as_ref().expect("Assertion #1 failed."),
            &[arena.alloc(Node::Stmt(Stmt::ExprStmt {
                stmt: arena.alloc(Node::Expr(Expr::If {
                    condition: arena.alloc(Node::Expr(Expr::Binary {
                        op: Cow::Borrowed(">"),
                        left: arena.alloc(Node::Expr(Expr::Ident {
                            expr: "x",
                            pos: CodePlace::new(1, 5)
                        })),
                        right: arena.alloc(Node::Expr(Expr::Number {
                            expr: 5,
                            pos: CodePlace::new(1, 9)
                        })),
                        pos: CodePlace::new(1, 5),
                    })),
                    then: arena.alloc(Node::Expr(Expr::Block {
                        expr: Vec::new(),
                        pos: CodePlace::new(1, 13)
                    })),
                    elsebranch: Some(arena.alloc(Node::Expr(Expr::Block {
                        expr: Vec::new(),
                        pos: CodePlace::new(1, 21)
                    }))),
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1)
            }))],
        );

        let ast = output.unwrap()[0];
        let mut nodecount = 0;
        ast.travel(&mut |_, _, _| nodecount += 1, &mut |_, _, _| true, None, 0);
        assert_eq!(nodecount, 7);
    }

    #[test]
    fn parse_generic_test1() {
        let arena = Arena::new();

        let tokens = lexer(b"generic T").unwrap();

        let output = parse_generic(&arena, &tokens);

        assert_eq!(output.unwrap().0, vec![("T", Vec::new()),],);
    }

    #[test]
    fn parse_generic_test2() {
        let arena = Arena::new();

        let tokens = lexer(b"generic T: i32, f32").unwrap();

        let output = parse_generic(&arena, &tokens);

        assert_eq!(
            output.unwrap().0,
            vec![(
                "T",
                vec![
                    Type::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 12),
                    },
                    Type::Normal {
                        name: "f32",
                        pos: CodePlace::new(1, 17),
                    },
                ]
            ),],
        );
    }

    #[test]
    fn parse_generic_test3() {
        let arena = Arena::new();

        let tokens = lexer(b"generic T, U: i32, f32").unwrap();

        let output = parse_generic(&arena, &tokens);

        assert_eq!(
            output.unwrap().0,
            vec![
                ("T", Vec::new()),
                (
                    "U",
                    vec![
                        Type::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 15),
                        },
                        Type::Normal {
                            name: "f32",
                            pos: CodePlace::new(1, 20),
                        },
                    ]
                ),
            ],
        );
    }

    #[test]
    fn parse_null_test() {
        let arena = Arena::new();

        let tokens = lexer(b"null").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.unwrap().0,
            arena.alloc(Node::Expr(Expr::Null(CodePlace::new(1, 1))))
        );
    }

    #[test]
    fn parse_unit_type_test() {
        let arena = Arena::new();

        let tokens = lexer(b"()").unwrap();

        let output = parse_expr(&arena, &tokens, 0);

        assert_eq!(
            output.unwrap().0,
            arena.alloc(Node::Expr(Expr::Tuple {
                expr: Vec::new(),
                pos: CodePlace::new(1, 2)
            }))
        );
    }
}
