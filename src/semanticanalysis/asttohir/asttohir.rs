use crate::common::Either;
use crate::parser::parser::{AttemptType, Expr, MatchType, Node, Stmt, Type};
use crate::semanticanalysis::symtablegen::symtablegen::{Scope, Symbol, SymbolKind};
use crate::CodePlace;
use std::borrow::Cow;
use typed_arena::Arena;

#[derive(PartialEq, Debug, Clone)]
pub enum HirNode<'hir, 'src> {
    Expr {
        expr: HirExpr<'hir, 'src>,
        pos: CodePlace,
    },
    Stmt {
        stmt: HirStmt<'hir, 'src>,
        pos: CodePlace,
    },
}

#[derive(PartialEq, Debug, Clone)]
pub enum HirStmt<'hir, 'src> {
    ExprStmt(&'hir HirNode<'hir, 'src>),
    Const {
        name: &'src str,
        vartype: HirType<'hir, 'src>,
        value: Option<&'hir HirNode<'hir, 'src>>,
        ispublic: bool,
    },
    Mut {
        name: &'src str,
        vartype: HirType<'hir, 'src>,
        value: Option<&'hir HirNode<'hir, 'src>>,
        ispublic: bool,
    },
    While {
        cond: &'hir HirNode<'hir, 'src>,
        body: &'hir HirNode<'hir, 'src>,
    },
    FunctionDefinition {
        name: &'src str,
        arguments: Vec<(&'src str, HirType<'hir, 'src>)>,
        returntype: Option<HirType<'hir, 'src>>,
        body: &'hir HirNode<'hir, 'src>,
        ispublic: bool,
        generics: Vec<(&'src str, Vec<HirType<'hir, 'src>>)>,
    },
    Struct {
        name: &'src str,
        fields: Vec<(&'src str, HirType<'hir, 'src>, bool)>,
        methods: Vec<&'hir HirNode<'hir, 'src>>,
        overloads: Vec<&'hir HirNode<'hir, 'src>>,
        ispublic: bool,
        generics: Vec<(&'src str, Vec<HirType<'hir, 'src>>)>,
    },
    Defer(&'hir HirNode<'hir, 'src>),
    Enum {
        enumname: &'src str,
        enumtype: HirType<'hir, 'src>,
        fields: Vec<(&'src str, Option<&'hir HirNode<'hir, 'src>>)>,
        methods: Vec<&'hir HirNode<'hir, 'src>>,
        overloads: Vec<&'hir HirNode<'hir, 'src>>,
        ispublic: bool,
    },
    Overload {
        op: &'src str,
        selfarg: HirType<'hir, 'src>,
        other: Option<(&'src str, HirType<'hir, 'src>)>,
        returntype: Option<HirType<'hir, 'src>>,
        block: &'hir HirNode<'hir, 'src>,
        ispublic: bool,
    },
}

#[derive(PartialEq, Debug, Clone)]
pub enum HirExpr<'hir, 'src> {
    Number(u64),
    FloatingPoint(f64),
    StrLiteral(Cow<'src, [u8]>),
    Boolean(bool),
    CharLiteral(u8),
    Variable(usize),
    Tuple(Vec<&'hir HirNode<'hir, 'src>>),
    Assign {
        lhs: &'hir HirNode<'hir, 'src>,
        rhs: &'hir HirNode<'hir, 'src>,
    },
    Binary {
        op: String,
        left: &'hir HirNode<'hir, 'src>,
        right: &'hir HirNode<'hir, 'src>,
    },
    Unary {
        op: String,
        expr: &'hir HirNode<'hir, 'src>,
    },
    If {
        condition: &'hir HirNode<'hir, 'src>,
        then: &'hir HirNode<'hir, 'src>,
        elsebranch: Option<&'hir HirNode<'hir, 'src>>,
    },
    Block(Vec<&'hir HirNode<'hir, 'src>>),
    Call {
        func: &'hir HirNode<'hir, 'src>,
        args: Vec<&'hir HirNode<'hir, 'src>>,
    },
    New {
        islocal: bool,
        ty: Either<HirType<'hir, 'src>, &'hir HirNode<'hir, 'src>>,
    },
    StructObj {
        structobj: usize,
        fields: Vec<(&'src str, &'hir HirNode<'hir, 'src>)>,
    },
    Member {
        obj: &'hir HirNode<'hir, 'src>,
        field: &'src str,
        dereferencing: bool,
    },
    IncrementPrefix(&'hir HirNode<'hir, 'src>),
    IncrementPostfix(&'hir HirNode<'hir, 'src>),
    DecrementPrefix(&'hir HirNode<'hir, 'src>),
    DecrementPostfix(&'hir HirNode<'hir, 'src>),
    Array(Vec<&'hir HirNode<'hir, 'src>>),
    Move(&'hir HirNode<'hir, 'src>),
    Index {
        obj: &'hir HirNode<'hir, 'src>,
        index: &'hir HirNode<'hir, 'src>,
    },
    Slice {
        obj: &'hir HirNode<'hir, 'src>,
        start: Option<&'hir HirNode<'hir, 'src>>,
        end: Option<&'hir HirNode<'hir, 'src>>,
        inclusive: bool,
    },
    Dereference(&'hir HirNode<'hir, 'src>),
    Attempt {
        value: &'hir HirNode<'hir, 'src>,
        attempts: Vec<(HirAttemptType<'src>, &'hir HirNode<'hir, 'src>)>,
    },
    Return(&'hir HirNode<'hir, 'src>),
    Panic(&'hir HirNode<'hir, 'src>),
    Match {
        value: &'hir HirNode<'hir, 'src>,
        matches: Vec<(HirMatchType<'hir, 'src>, &'hir HirNode<'hir, 'src>)>,
    },
    Free(&'hir HirNode<'hir, 'src>),
    Yield(&'hir HirNode<'hir, 'src>),
    Continue,
    Break,
    Null,
}

#[derive(PartialEq, Debug, Clone)]
pub enum HirType<'hir, 'src> {
    Normal {
        name: &'src str,
        pos: CodePlace,
    },
    Generic {
        genericname: &'src str,
        generictype: Vec<Box<HirType<'hir, 'src>>>,
        pos: CodePlace,
    },
    Tuple {
        ty: Vec<Box<HirType<'hir, 'src>>>,
        pos: CodePlace,
    },
    Array {
        size: Option<&'hir HirNode<'hir, 'src>>,
        arrtype: Box<HirType<'hir, 'src>>,
        pos: CodePlace,
    },
    Slice {
        slicetype: Box<HirType<'hir, 'src>>,
        pos: CodePlace,
    },
    Pointer {
        ty: Box<HirType<'hir, 'src>>,
        pos: CodePlace,
    },
    Module {
        modtype: Box<HirType<'hir, 'src>>,
        modfield: &'src str,
        pos: CodePlace,
    },
    Optional {
        ty: Box<HirType<'hir, 'src>>,
        pos: CodePlace,
    },
    FunctionPointer {
        returntype: Box<HirType<'hir, 'src>>,
        parameters: Vec<HirType<'hir, 'src>>,
        pos: CodePlace,
    },
    Unit(CodePlace),
    Never(CodePlace),
}

#[derive(PartialEq, Debug, Clone)]
pub enum HirMatchType<'hir, 'src> {
    SingleMatch {
        matched: &'hir HirNode<'hir, 'src>,
        pos: CodePlace,
    },
    MultipleMatch {
        matched: Vec<HirMatchType<'hir, 'src>>,
        pos: CodePlace,
    },
    RangeMatch {
        begin: Option<&'hir HirNode<'hir, 'src>>,
        end: Option<&'hir HirNode<'hir, 'src>>,
        inclusive: bool,
        pos: CodePlace,
    },
    AnyMatch(CodePlace),
}

#[derive(PartialEq, Debug, Clone)]
pub enum HirAttemptType<'src> {
    ValueMatch(Option<&'src str>),
    FailMatch(Option<&'src str>),
    NullMatch,
    AnyMatch,
}

#[derive(Hash, PartialEq, Debug, Clone, Copy, Eq)]
pub enum AstToHirLoweringError<'src> {
    SymbolNotFound(&'src str),
}

fn lower_attempt_type<'src>(attempttype: &AttemptType<'src>) -> HirAttemptType<'src> {
    match attempttype {
        AttemptType::ValueMatch(s) => HirAttemptType::ValueMatch(*s),
        AttemptType::FailMatch(s) => HirAttemptType::FailMatch(*s),
        AttemptType::NullMatch => HirAttemptType::NullMatch,
        AttemptType::AnyMatch => HirAttemptType::AnyMatch,
    }
}

fn lowermatch<'ast, 'hir, 'src, 'sym, 'symhir>(
    arena: &'hir Arena<HirNode<'hir, 'src>>,
    matches: &'ast MatchType<'ast, 'src>,
    symtable: &'sym mut Vec<Scope>,
    definitions: &'sym Vec<Option<&'ast Node<'ast, 'src>>>,
    scopes: &'sym Vec<Option<&'ast Node<'ast, 'src>>>,
    hirdefinitions: &'symhir mut Vec<Option<&'hir HirNode<'hir, 'src>>>,
    hirscopes: &'symhir mut Vec<Option<&'hir HirNode<'hir, 'src>>>,
    lowercontinueto: Option<&'hir HirNode<'hir, 'src>>,
    level: usize,
) -> Result<HirMatchType<'hir, 'src>, Vec<(AstToHirLoweringError<'src>, CodePlace)>> {
    let mut errs: Vec<(AstToHirLoweringError<'src>, CodePlace)> = Vec::new();
    let lowered = match matches {
        MatchType::SingleMatch { matched, pos } => HirMatchType::SingleMatch {
            matched: {
                let lowered = lowertohir(
                    arena,
                    matched,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                );
                if let Err(e) = lowered {
                    return Err(e);
                }
                lowered.unwrap()
            },
            pos: *pos,
        },
        MatchType::MultipleMatch { matched, pos } => HirMatchType::MultipleMatch {
            matched: matched
                .iter()
                .map(|p| {
                    let lowered = lowermatch(
                        arena,
                        &**p,
                        symtable,
                        definitions,
                        scopes,
                        hirdefinitions,
                        hirscopes,
                        lowercontinueto,
                        level,
                    );
                    if let Ok(l) = lowered {
                        Some(l)
                    } else {
                        errs.extend(lowered.as_ref().unwrap_err());
                        None
                    }
                })
                .filter(|x| x.is_some())
                .map(|x| x.unwrap())
                .collect(),
            pos: *pos,
        },
        MatchType::RangeMatch {
            begin,
            end,
            inclusive,
            pos,
        } => HirMatchType::RangeMatch {
            begin: {
                match begin {
                    Some(b) => lowertohir(
                        arena,
                        b,
                        symtable,
                        definitions,
                        scopes,
                        hirdefinitions,
                        hirscopes,
                        lowercontinueto,
                        level,
                    )
                    .inspect_err(|e| errs.extend(e))
                    .ok(),

                    None => None,
                }
            },
            end: {
                match end {
                    Some(e) => lowertohir(
                        arena,
                        e,
                        symtable,
                        definitions,
                        scopes,
                        hirdefinitions,
                        hirscopes,
                        lowercontinueto,
                        level,
                    )
                    .inspect_err(|e| errs.extend(e))
                    .ok(),
                    None => None,
                }
            },
            inclusive: *inclusive,
            pos: *pos,
        },
        MatchType::AnyMatch(pos) => HirMatchType::AnyMatch(*pos),
    };

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok(lowered)
    }
}

fn lower_type<'ast, 'hir, 'src, 'sym, 'symhir>(
    arena: &'hir Arena<HirNode<'hir, 'src>>,
    ty: &Type<'ast, 'src>,
    symtable: &'sym mut Vec<Scope>,
    definitions: &'sym Vec<Option<&'ast Node<'ast, 'src>>>,
    scopes: &'sym Vec<Option<&'ast Node<'ast, 'src>>>,
    hirdefinitions: &'symhir mut Vec<Option<&'hir HirNode<'hir, 'src>>>,
    hirscopes: &'symhir mut Vec<Option<&'hir HirNode<'hir, 'src>>>,
    lowercontinueto: Option<&'hir HirNode<'hir, 'src>>,
    level: usize,
) -> Result<HirType<'hir, 'src>, Vec<(AstToHirLoweringError<'src>, CodePlace)>> {
    let mut errs: Vec<(AstToHirLoweringError, CodePlace)> = Vec::new();
    let hirtype = match ty {
        Type::Normal { name, pos } => HirType::Normal {
            name: name,
            pos: *pos,
        },
        Type::Generic {
            genericname,
            generictype,
            pos,
        } => HirType::Generic {
            genericname: genericname,
            generictype: {
                generictype
                    .iter()
                    .map(|x| {
                        let lowered = lower_type(
                            arena,
                            &*x,
                            symtable,
                            definitions,
                            scopes,
                            hirdefinitions,
                            hirscopes,
                            lowercontinueto,
                            level,
                        );
                        if lowered.is_err() {
                            errs.extend(lowered.as_ref().unwrap_err().iter().copied());
                            None
                        } else {
                            Some(Box::new(lowered.unwrap()))
                        }
                    })
                    .filter(|x| x.is_some())
                    .map(|x| x.unwrap())
                    .collect()
            },
            pos: *pos,
        },
        Type::Tuple { ty: tys, pos } => HirType::Tuple {
            ty: tys
                .iter()
                .map(|x| {
                    let lowered = lower_type(
                        arena,
                        &*x,
                        symtable,
                        definitions,
                        scopes,
                        hirdefinitions,
                        hirscopes,
                        lowercontinueto,
                        level,
                    );
                    if lowered.is_err() {
                        errs.extend(lowered.as_ref().unwrap_err().iter().copied());
                        None
                    } else {
                        Some(Box::new(lowered.unwrap()))
                    }
                })
                .filter(|x| x.is_some())
                .map(|x| x.unwrap())
                .collect(),
            pos: *pos,
        },
        Type::Array { size, arrtype, pos } => HirType::Array {
            size: {
                if let Some(s) = size {
                    let lowered = lowertohir(
                        arena,
                        s,
                        symtable,
                        definitions,
                        scopes,
                        hirdefinitions,
                        hirscopes,
                        lowercontinueto,
                        level,
                    );
                    match lowered {
                        Ok(l) => Some(l),
                        Err(e) => {
                            errs.extend(e);
                            None
                        }
                    }
                } else {
                    None
                }
            },
            arrtype: {
                let lowered = lower_type(
                    arena,
                    arrtype,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                );
                if lowered.is_ok() {
                    Box::new(lowered.unwrap())
                } else {
                    errs.extend(lowered.as_ref().unwrap_err().iter().copied());
                    return Err(errs);
                }
            },
            pos: *pos,
        },
        Type::Slice { slicetype, pos } => HirType::Slice {
            slicetype: Box::new(
                lower_type(
                    arena,
                    slicetype,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| HirType::Normal {
                    name: "",
                    pos: *pos,
                }),
            ),
            pos: *pos,
        },
        Type::Pointer { ty: pointedty, pos } => HirType::Pointer {
            ty: Box::new(
                lower_type(
                    arena,
                    pointedty,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| HirType::Normal {
                    name: "",
                    pos: *pos,
                }),
            ),
            pos: *pos,
        },
        Type::Module {
            modtype,
            modfield,
            pos,
        } => HirType::Module {
            modtype: Box::new(
                lower_type(
                    arena,
                    modtype,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| HirType::Normal {
                    name: "",
                    pos: *pos,
                }),
            ),
            modfield: modfield,
            pos: *pos,
        },
        Type::Optional {
            ty: optionalty,
            pos,
        } => HirType::Optional {
            ty: Box::new(
                lower_type(
                    arena,
                    optionalty,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| HirType::Normal {
                    name: "",
                    pos: *pos,
                }),
            ),
            pos: *pos,
        },
        Type::FunctionPointer {
            returntype,
            parameters,
            pos,
        } => HirType::FunctionPointer {
            returntype: Box::new(
                lower_type(
                    arena,
                    returntype,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| HirType::Normal {
                    name: "",
                    pos: *pos,
                }),
            ),
            parameters: {
                let mut lowered_params = Vec::new();

                for param in parameters {
                    lowered_params.push(
                        lower_type(
                            arena,
                            param,
                            symtable,
                            definitions,
                            scopes,
                            hirdefinitions,
                            hirscopes,
                            lowercontinueto,
                            level,
                        )
                        .inspect_err(|e| errs.extend(e))
                        .unwrap_or_else(|_| HirType::Normal {
                            name: "",
                            pos: *pos,
                        }),
                    );
                }

                lowered_params
            },
            pos: *pos,
        },
        Type::Unit(pos) => HirType::Unit(*pos),
        Type::Never(pos) => HirType::Never(*pos),
    };

    if errs.len() == 0 {
        Ok(hirtype)
    } else {
        Err(errs)
    }
}

fn findsym<'symhir, 'sym, 'ast, 'hir, 'src>(
    symtable: &'sym mut Vec<Scope>,
    hirdefinitions: &'symhir mut Vec<Option<&'hir HirNode<'hir, 'src>>>,
    varname: &'src str,
    level: usize,
    pos: CodePlace,
) -> Result<(&'sym Symbol, usize), Vec<(AstToHirLoweringError<'src>, CodePlace)>> {
    let mut searchlevel = level;
    let mut symbol: Option<&Symbol>;
    loop {
        symbol = symtable[searchlevel]
            .symbols
            .iter()
            .filter(|&x| &x.name == varname)
            .filter(|&x| {
                !(x.kind == SymbolKind::Const || x.kind == SymbolKind::Mut)
                    || hirdefinitions[x.id].is_some()
            })
            .last();
        if symbol.is_some() {
            break;
        }

        if searchlevel != 0 {
            searchlevel -= 1;
        } else {
            symbol = None;
            break;
        }
    }

    if symbol.is_none() {
        return Err(vec![(AstToHirLoweringError::SymbolNotFound(varname), pos)]);
    }

    Ok((symbol.unwrap(), searchlevel))
}

fn lowertohir<'ast, 'hir, 'src, 'sym, 'symhir>(
    arena: &'hir Arena<HirNode<'hir, 'src>>,
    astnode: &'ast Node<'ast, 'src>,
    symtable: &'sym mut Vec<Scope>,
    definitions: &'sym Vec<Option<&'ast Node<'ast, 'src>>>,
    scopes: &'sym Vec<Option<&'ast Node<'ast, 'src>>>,
    hirdefinitions: &'symhir mut Vec<Option<&'hir HirNode<'hir, 'src>>>,
    hirscopes: &'symhir mut Vec<Option<&'hir HirNode<'hir, 'src>>>,
    lowercontinueto: Option<&'hir HirNode<'hir, 'src>>,
    level: usize,
) -> Result<&'hir HirNode<'hir, 'src>, Vec<(AstToHirLoweringError<'src>, CodePlace)>> {
    let mut i;
    let mut errs: Vec<(AstToHirLoweringError<'src>, CodePlace)> = Vec::new();
    let lowered = match astnode {
        Node::Expr(Expr::Number { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Number(*expr),
            pos: *pos,
        }),
        Node::Expr(Expr::FloatingPoint { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::FloatingPoint(*expr),
            pos: *pos,
        }),
        Node::Expr(Expr::StrLiteral { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::StrLiteral(expr.clone()),
            pos: *pos,
        }),
        Node::Expr(Expr::Boolean { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Boolean(*expr),
            pos: *pos,
        }),
        Node::Expr(Expr::CharLiteral { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::CharLiteral(*expr),
            pos: *pos,
        }),
        Node::Expr(Expr::Ident { expr, pos }) => {
            let sym = findsym(symtable, hirdefinitions, expr, level, *pos)?.0;
            arena.alloc(HirNode::Expr {
                expr: HirExpr::Variable(sym.id),
                pos: *pos,
            })
        }
        Node::Expr(Expr::Tuple { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Tuple(
                expr.iter()
                    .map(|n| {
                        let hir = lowertohir(
                            arena,
                            n,
                            symtable,
                            definitions,
                            scopes,
                            hirdefinitions,
                            hirscopes,
                            lowercontinueto,
                            level,
                        );
                        if let Ok(l) = hir {
                            Some(l)
                        } else {
                            errs.extend(hir.as_ref().unwrap_err());
                            None
                        }
                    })
                    .filter(|x| x.is_some())
                    .map(|x| x.unwrap())
                    .collect(),
            ),
            pos: *pos,
        }),
        Node::Expr(Expr::Binary {
            op,
            left,
            right,
            pos,
        }) => match op.as_ref() {
            "=" => arena.alloc(HirNode::Expr {
                expr: HirExpr::Assign {
                    lhs: lowertohir(
                        arena,
                        left,
                        symtable,
                        definitions,
                        scopes,
                        hirdefinitions,
                        hirscopes,
                        lowercontinueto,
                        level,
                    )
                    .inspect_err(|e| errs.extend(e))
                    .unwrap_or_else(|_| {
                        arena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(0),
                            pos: *pos,
                        })
                    }),
                    rhs: lowertohir(
                        arena,
                        right,
                        symtable,
                        definitions,
                        scopes,
                        hirdefinitions,
                        hirscopes,
                        lowercontinueto,
                        level,
                    )
                    .inspect_err(|e| errs.extend(e))
                    .unwrap_or_else(|_| {
                        arena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(0),
                            pos: *pos,
                        })
                    }),
                },
                pos: *pos,
            }),
            _ if op.as_ref().ends_with("=")
                && op != "<="
                && op != ">="
                && op != "=="
                && op != "!=" =>
            {
                let lhs = lowertohir(
                    arena,
                    left,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                });
                arena.alloc(HirNode::Expr {
                    expr: HirExpr::Assign {
                        lhs: lhs,
                        rhs: arena.alloc(HirNode::Expr {
                            expr: HirExpr::Binary {
                                op: op.as_ref().trim_end_matches('=').to_string(),
                                left: lhs,
                                right: lowertohir(
                                    arena,
                                    right,
                                    symtable,
                                    definitions,
                                    scopes,
                                    hirdefinitions,
                                    hirscopes,
                                    lowercontinueto,
                                    level,
                                )
                                .inspect_err(|e| errs.extend(e))
                                .unwrap_or_else(|_| {
                                    arena.alloc(HirNode::Expr {
                                        expr: HirExpr::Number(0),
                                        pos: *pos,
                                    })
                                }),
                            },
                            pos: *pos,
                        }),
                    },
                    pos: *pos,
                })
            }
            _ => arena.alloc(HirNode::Expr {
                expr: HirExpr::Binary {
                    op: op.as_ref().to_string(),
                    left: lowertohir(
                        arena,
                        left,
                        symtable,
                        definitions,
                        scopes,
                        hirdefinitions,
                        hirscopes,
                        lowercontinueto,
                        level,
                    )
                    .inspect_err(|e| errs.extend(e))
                    .unwrap_or_else(|_| {
                        arena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(0),
                            pos: *pos,
                        })
                    }),
                    right: lowertohir(
                        arena,
                        right,
                        symtable,
                        definitions,
                        scopes,
                        hirdefinitions,
                        hirscopes,
                        lowercontinueto,
                        level,
                    )
                    .inspect_err(|e| errs.extend(e))
                    .unwrap_or_else(|_| {
                        arena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(0),
                            pos: *pos,
                        })
                    }),
                },
                pos: *pos,
            }),
        },
        Node::Expr(Expr::Unary { op, expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Unary {
                op: op.to_string(),
                expr: lowertohir(
                    arena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            },
            pos: *pos,
        }),
        Node::Expr(Expr::If {
            condition,
            then,
            elsebranch,
            pos,
        }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::If {
                condition: lowertohir(
                    arena,
                    condition,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
                then: lowertohir(
                    arena,
                    then,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
                elsebranch: {
                    match elsebranch {
                        Some(b) => Some(
                            lowertohir(
                                arena,
                                b,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        ),
                        None => None,
                    }
                },
            },
            pos: *pos,
        }),
        Node::Expr(Expr::Call { func, args, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Call {
                func: lowertohir(
                    arena,
                    func,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
                args: {
                    let mut hirargs: Vec<&'hir HirNode<'hir, 'src>> = Vec::new();

                    for arg in args {
                        hirargs.push(
                            lowertohir(
                                arena,
                                arg,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        );
                    }

                    hirargs
                },
            },
            pos: *pos,
        }),
        Node::Expr(Expr::New { islocal, ty, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::New {
                islocal: *islocal,
                ty: match ty {
                    Either::Left(n) => Either::Left(
                        lower_type(
                            arena,
                            n,
                            symtable,
                            definitions,
                            scopes,
                            hirdefinitions,
                            hirscopes,
                            lowercontinueto,
                            level,
                        )
                        .inspect_err(|e| errs.extend(e))
                        .unwrap_or_else(|_| HirType::Normal {
                            name: "",
                            pos: *pos,
                        }),
                    ),
                    Either::Right(n) => Either::Right(
                        lowertohir(
                            arena,
                            n,
                            symtable,
                            definitions,
                            scopes,
                            hirdefinitions,
                            hirscopes,
                            lowercontinueto,
                            level,
                        )
                        .inspect_err(|e| errs.extend(e))
                        .unwrap_or_else(|_| {
                            arena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(0),
                                pos: *pos,
                            })
                        }),
                    ),
                },
            },
            pos: *pos,
        }),
        Node::Expr(Expr::StructObj {
            structobj,
            fields,
            pos,
        }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::StructObj {
                structobj: match structobj {
                    Node::Expr(Expr::Member { field, pos, .. })
                    | Node::Expr(Expr::Ident { expr: field, pos }) => {
                        findsym(symtable, hirdefinitions, field, level, *pos)?.0.id
                    }
                    _ => unreachable!(),
                },
                fields: fields
                    .into_iter()
                    .map(|field| {
                        let lowered = lowertohir(
                            arena,
                            field.1,
                            symtable,
                            definitions,
                            scopes,
                            hirdefinitions,
                            hirscopes,
                            lowercontinueto,
                            level,
                        );
                        if let Ok(hir) = lowered {
                            Some((field.0, hir))
                        } else {
                            None
                        }
                    })
                    .filter(|x| x.is_some())
                    .map(|x| x.unwrap())
                    .collect(),
            },
            pos: *pos,
        }),
        Node::Expr(Expr::Member {
            obj,
            field,
            dereferencing,
            pos,
        }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Member {
                obj: lowertohir(
                    arena,
                    obj,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
                field: field,
                dereferencing: *dereferencing,
            },
            pos: *pos,
        }),
        Node::Expr(Expr::IncrementPrefix { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::IncrementPrefix(
                lowertohir(
                    arena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            ),
            pos: *pos,
        }),
        Node::Expr(Expr::IncrementPostfix { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::IncrementPostfix(
                lowertohir(
                    arena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            ),
            pos: *pos,
        }),
        Node::Expr(Expr::DecrementPrefix { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::DecrementPrefix(
                lowertohir(
                    arena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            ),
            pos: *pos,
        }),
        Node::Expr(Expr::DecrementPostfix { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::DecrementPostfix(
                lowertohir(
                    arena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            ),
            pos: *pos,
        }),
        Node::Expr(Expr::Array { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Array(
                expr.iter()
                    .map(|n| {
                        let hir = lowertohir(
                            arena,
                            n,
                            symtable,
                            definitions,
                            scopes,
                            hirdefinitions,
                            hirscopes,
                            lowercontinueto,
                            level,
                        );
                        if let Ok(l) = hir {
                            Some(l)
                        } else {
                            errs.extend(hir.as_ref().unwrap_err());
                            None
                        }
                    })
                    .filter(|x| x.is_some())
                    .map(|x| x.unwrap())
                    .collect(),
            ),
            pos: *pos,
        }),
        Node::Expr(Expr::Move { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Move(
                lowertohir(
                    arena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            ),
            pos: *pos,
        }),
        Node::Expr(Expr::Slice {
            obj,
            start,
            end,
            inclusive,
            pos,
        }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Slice {
                obj: lowertohir(
                    arena,
                    obj,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
                start: {
                    match start {
                        Some(s) => Some(
                            lowertohir(
                                arena,
                                s,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        ),
                        None => None,
                    }
                },
                end: {
                    match end {
                        Some(s) => Some(
                            lowertohir(
                                arena,
                                s,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        ),
                        None => None,
                    }
                },
                inclusive: *inclusive,
            },
            pos: *pos,
        }),
        Node::Expr(Expr::Dereference { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Dereference(
                lowertohir(
                    arena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            ),
            pos: *pos,
        }),
        Node::Expr(Expr::Block { expr, pos }) => {
            let mut nodes: Vec<&'hir HirNode<'hir, 'src>> = Vec::new();

            for node in expr {
                nodes.push(
                    lowertohir(
                        arena,
                        node,
                        symtable,
                        definitions,
                        scopes,
                        hirdefinitions,
                        hirscopes,
                        lowercontinueto,
                        level + 1,
                    )
                    .inspect_err(|e| errs.extend(e))
                    .unwrap_or_else(|_| {
                        arena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(0),
                            pos: *pos,
                        })
                    }),
                );
            }

            arena.alloc(HirNode::Expr {
                expr: HirExpr::Block(nodes),
                pos: *pos,
            })
        }
        Node::Expr(Expr::Index { obj, index, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Index {
                obj: lowertohir(
                    arena,
                    obj,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
                index: lowertohir(
                    arena,
                    index,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            },
            pos: *pos,
        }),
        Node::Expr(Expr::Attempt {
            value,
            attempts,
            pos,
        }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Attempt {
                value: lowertohir(
                    arena,
                    value,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
                attempts: {
                    let mut hirattempts: Vec<(HirAttemptType<'src>, &'hir HirNode<'hir, 'src>)> =
                        Vec::new();
                    for attempt in attempts {
                        hirattempts.push((
                            lower_attempt_type(&attempt.0),
                            lowertohir(
                                arena,
                                attempt.1,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level + 1,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        ));
                    }

                    hirattempts
                },
            },
            pos: *pos,
        }),
        Node::Expr(Expr::Return { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Return(
                lowertohir(
                    arena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            ),
            pos: *pos,
        }),
        Node::Expr(Expr::Panic { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Panic(
                lowertohir(
                    arena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            ),
            pos: *pos,
        }),
        Node::Expr(Expr::Match {
            value,
            matches,
            pos,
        }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Match {
                value: lowertohir(
                    arena,
                    value,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
                matches: {
                    let mut hirmatches: Vec<(HirMatchType<'hir, 'src>, &'hir HirNode<'hir, 'src>)> =
                        Vec::new();
                    for matched in matches {
                        hirmatches.push((
                            lowermatch(
                                arena,
                                &(matched.0),
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                HirMatchType::SingleMatch {
                                    matched: arena.alloc(HirNode::Expr {
                                        expr: HirExpr::Number(0),
                                        pos: *pos,
                                    }),
                                    pos: *pos,
                                }
                            }),
                            lowertohir(
                                arena,
                                matched.1,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        ));
                    }

                    hirmatches
                },
            },
            pos: *pos,
        }),
        Node::Expr(Expr::Free { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Free(
                lowertohir(
                    arena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            ),
            pos: *pos,
        }),
        Node::Expr(Expr::Yield { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Yield(
                lowertohir(
                    arena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            ),
            pos: *pos,
        }),
        Node::Expr(Expr::Continue(pos)) if lowercontinueto.is_none() => {
            arena.alloc(HirNode::Expr {
                expr: HirExpr::Continue,
                pos: *pos,
            })
        }
        Node::Expr(Expr::Continue(pos)) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![
                lowercontinueto.unwrap(),
                arena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(arena.alloc(HirNode::Expr {
                        expr: HirExpr::Continue,
                        pos: *pos,
                    })),
                    pos: *pos,
                }),
            ]),
            pos: *pos,
        }),
        Node::Expr(Expr::Break(pos)) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Break,
            pos: *pos,
        }),
        Node::Expr(Expr::Null(pos)) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Null,
            pos: *pos,
        }),
        Node::Stmt(Stmt::ExprStmt { stmt, pos }) => arena.alloc(HirNode::Stmt {
            stmt: HirStmt::ExprStmt(
                lowertohir(
                    arena,
                    stmt,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            ),
            pos: *pos,
        }),
        Node::Stmt(Stmt::Const {
            name,
            vartype,
            value,
            ispublic,
            pos,
        }) => arena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: name,
                vartype: lower_type(
                    arena,
                    vartype,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| HirType::Normal {
                    name: "",
                    pos: *pos,
                }),
                value: {
                    if let Some(s) = value {
                        Some(
                            lowertohir(
                                arena,
                                s,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        )
                    } else {
                        None
                    }
                },
                ispublic: *ispublic,
            },
            pos: *pos,
        }),
        Node::Stmt(Stmt::Mut {
            name,
            vartype,
            value,
            ispublic,
            pos,
        }) => arena.alloc(HirNode::Stmt {
            stmt: HirStmt::Mut {
                name: name,
                vartype: lower_type(
                    arena,
                    vartype,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| HirType::Normal {
                    name: "",
                    pos: *pos,
                }),
                value: {
                    if let Some(s) = value {
                        Some(
                            lowertohir(
                                arena,
                                s,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        )
                    } else {
                        None
                    }
                },
                ispublic: *ispublic,
            },
            pos: *pos,
        }),
        Node::Stmt(Stmt::While { cond, body, pos }) => arena.alloc(HirNode::Stmt {
            stmt: HirStmt::While {
                cond: lowertohir(
                    arena,
                    cond,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
                body: lowertohir(
                    arena,
                    body,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            },
            pos: *pos,
        }),
        Node::Stmt(Stmt::For {
            init,
            cond,
            update,
            body,
            pos,
        }) => arena.alloc(HirNode::Stmt {
            stmt: HirStmt::ExprStmt(arena.alloc(HirNode::Expr {
                expr: HirExpr::Block({
                    let mut stmts: Vec<&'hir HirNode<'hir, 'src>> = Vec::new();

                    if let Some(s) = init {
                        stmts.push(
                            arena.alloc(HirNode::Stmt {
                                stmt: HirStmt::ExprStmt(
                                    lowertohir(
                                        arena,
                                        s,
                                        symtable,
                                        definitions,
                                        scopes,
                                        hirdefinitions,
                                        hirscopes,
                                        lowercontinueto,
                                        level,
                                    )
                                    .inspect_err(|e| errs.extend(e))
                                    .unwrap_or_else(|_| {
                                        arena.alloc(HirNode::Expr {
                                            expr: HirExpr::Number(0),
                                            pos: *pos,
                                        })
                                    }),
                                ),
                                pos: *pos,
                            }),
                        );
                    }

                    stmts.push(arena.alloc(HirNode::Stmt {
                        stmt: HirStmt::While {
                            cond: {
                                if let Some(s) = cond {
                                    lowertohir(
                                        arena,
                                        s,
                                        symtable,
                                        definitions,
                                        scopes,
                                        hirdefinitions,
                                        hirscopes,
                                        lowercontinueto,
                                        level,
                                    )
                                    .inspect_err(|e| errs.extend(e))
                                    .unwrap_or_else(|_| {
                                        arena.alloc(HirNode::Expr {
                                            expr: HirExpr::Number(0),
                                            pos: *pos,
                                        })
                                    })
                                } else {
                                    arena.alloc(HirNode::Expr {
                                        expr: HirExpr::Boolean(true),
                                        pos: *pos,
                                    })
                                }
                            },
                            body: {
                                let mut bodyhir: Vec<&'hir HirNode<'hir, 'src>> = Vec::new();
                                let (bodystmts, exprpos) = match body {
                                    Node::Expr(Expr::Block { expr, pos }) => (expr, pos),
                                    _ => unreachable!(),
                                };
                                let loweredupdate =
                                    if update.is_some() {
                                        Some(
                                            lowertohir(
                                                arena,
                                                update.unwrap(),
                                                symtable,
                                                definitions,
                                                scopes,
                                                hirdefinitions,
                                                hirscopes,
                                                lowercontinueto,
                                                level + 1,
                                            )
                                            .inspect_err(|e| errs.extend(e))
                                            .unwrap_or_else(|_| {
                                                arena.alloc(HirNode::Expr {
                                                    expr: HirExpr::Number(0),
                                                    pos: *pos,
                                                })
                                            }),
                                        )
                                    } else {
                                        None
                                    };
                                for statement in bodystmts {
                                    bodyhir.push(match statement {
                                        Node::Stmt(Stmt::ExprStmt {
                                            stmt: Node::Expr(Expr::Continue(_)),
                                            pos: stmtpos,
                                        }) if loweredupdate.is_some() => {
                                            arena.alloc(HirNode::Stmt {
                                                stmt: HirStmt::ExprStmt(arena.alloc(
                                                    HirNode::Expr {
                                                        expr: HirExpr::Block(vec![
                                                            arena.alloc(HirNode::Stmt {
                                                                stmt: HirStmt::ExprStmt(
                                                                    loweredupdate.unwrap(),
                                                                ),
                                                                pos: *stmtpos,
                                                            }),
                                                            arena.alloc(HirNode::Stmt {
                                                                stmt: HirStmt::ExprStmt(
                                                                    arena.alloc(HirNode::Expr {
                                                                        expr: HirExpr::Continue,
                                                                        pos: *stmtpos,
                                                                    }),
                                                                ),
                                                                pos: *stmtpos,
                                                            }),
                                                        ]),
                                                        pos: *stmtpos,
                                                    },
                                                )),
                                                pos: *exprpos,
                                            })
                                        }
                                        _ => lowertohir(
                                            arena,
                                            &statement,
                                            symtable,
                                            definitions,
                                            scopes,
                                            hirdefinitions,
                                            hirscopes,
                                            Some(arena.alloc(HirNode::Stmt {
                                                stmt: HirStmt::ExprStmt(loweredupdate.unwrap()),
                                                pos: *pos,
                                            })),
                                            level,
                                        )
                                        .inspect_err(|e| errs.extend(e))
                                        .unwrap_or_else(|_| {
                                            arena.alloc(HirNode::Expr {
                                                expr: HirExpr::Number(0),
                                                pos: *pos,
                                            })
                                        }),
                                    })
                                }

                                bodyhir.push(arena.alloc(HirNode::Stmt {
                                    stmt: HirStmt::ExprStmt(arena.alloc(HirNode::Expr {
                                        expr: HirExpr::Block(vec![arena.alloc(HirNode::Stmt {
                                            stmt: HirStmt::ExprStmt(loweredupdate.unwrap()),
                                            pos: *pos,
                                        })]),
                                        pos: *pos,
                                    })),
                                    pos: *pos,
                                }));

                                let forblock = arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Block(bodyhir),
                                    pos: *pos,
                                });

                                i = 0;
                                for scope in &*scopes {
                                    if let Some(astscope) = scope {
                                        if std::ptr::eq(*body, *astscope) {
                                            hirscopes[i] = Some(forblock);
                                        }
                                    }
                                    i += 1;
                                }
                                forblock
                            },
                        },
                        pos: *pos,
                    }));
                    stmts
                }),
                pos: *pos,
            })),
            pos: *pos,
        }),
        Node::Stmt(Stmt::Foreach {
            variable,
            vartype,
            iter,
            body,
            pos,
        }) => {
            let stepvar = arena.alloc(HirNode::Stmt {
                stmt: HirStmt::Mut {
                    name: variable,
                    vartype: lower_type(
                        arena,
                        vartype,
                        symtable,
                        definitions,
                        scopes,
                        hirdefinitions,
                        hirscopes,
                        lowercontinueto,
                        level,
                    )
                    .inspect_err(|e| errs.extend(e))
                    .unwrap_or_else(|_| HirType::Normal {
                        name: "",
                        pos: *pos,
                    }),
                    value: None,
                    ispublic: false,
                },
                pos: *pos,
            });
            hirdefinitions[{
                let mut scope = symtable.iter_mut().find(|x| x.scopeid.scopenum == level);
                let mut symopt = scope
                    .as_mut()
                    .unwrap()
                    .symbols
                    .iter_mut()
                    .find(|x| x.kind == SymbolKind::ForeachLoop);
                let sym = symopt.as_mut().unwrap();
                sym.kind = SymbolKind::Mut;
                sym.name = variable.to_string();
                sym.id
            }] = Some(
                stepvar
            );

            let varsym = findsym(symtable, hirdefinitions, variable, level, *pos)?.0;
            let varsymsymid = varsym.id;
            let lowerediter = lowertohir(
                arena,
                iter,
                symtable,
                definitions,
                scopes,
                hirdefinitions,
                hirscopes,
                lowercontinueto,
                level + 1,
            )?;
            let foreachblock = arena.alloc(HirNode::Expr {
                expr: HirExpr::Block({
                    let mut stmts: Vec<&'hir HirNode<'hir, 'src>> = Vec::new();
                    let block = match body {
                        Node::Expr(Expr::Block { expr, .. }) => expr,
                        _ => unreachable!(),
                    };
                    let newcontinue = Some(
                        &*arena.alloc(HirNode::Stmt {
                            stmt: HirStmt::ExprStmt(
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Assign {
                                        lhs: arena.alloc(HirNode::Expr {
                                            expr: HirExpr::Variable(varsymsymid),
                                            pos: *pos,
                                        }),
                                        rhs: arena.alloc(HirNode::Expr {
                                            expr: HirExpr::Call {
                                                func: arena.alloc(HirNode::Expr {
                                                    expr: HirExpr::Member {
                                                        obj: lowertohir(
                                                            arena,
                                                            iter,
                                                            symtable,
                                                            definitions,
                                                            scopes,
                                                            hirdefinitions,
                                                            hirscopes,
                                                            lowercontinueto,
                                                            level + 2,
                                                        )
                                                        .inspect_err(|e| errs.extend(e))
                                                        .unwrap_or_else(|_| {
                                                            arena.alloc(HirNode::Expr {
                                                                expr: HirExpr::Number(0),
                                                                pos: *pos,
                                                            })
                                                        }),
                                                        field: "next",
                                                        dereferencing: false,
                                                    },
                                                    pos: *pos,
                                                }),
                                                args: Vec::new(),
                                            },
                                            pos: *pos,
                                        }),
                                    },
                                    pos: *pos,
                                }),
                            ),
                            pos: *pos,
                        }),
                    );
                    for stmt in block {
                        stmts.push(
                            lowertohir(
                                arena,
                                stmt,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                newcontinue,
                                level + 1,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        );
                    }
                    stmts.push(arena.alloc(HirNode::Stmt {
                        stmt: HirStmt::ExprStmt(arena.alloc(HirNode::Expr {
                            expr: HirExpr::Block(vec![arena.alloc(HirNode::Stmt {
                                stmt: HirStmt::ExprStmt(arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Assign {
                                        lhs: arena.alloc(HirNode::Expr {
                                            expr: HirExpr::Variable(varsymsymid),
                                            pos: *pos,
                                        }),
                                        rhs: arena.alloc(HirNode::Expr {
                                            expr: HirExpr::Call {
                                                func: arena.alloc(HirNode::Expr {
                                                    expr: HirExpr::Member {
                                                        obj: lowertohir(
                                                            arena,
                                                            iter,
                                                            symtable,
                                                            definitions,
                                                            scopes,
                                                            hirdefinitions,
                                                            hirscopes,
                                                            lowercontinueto,
                                                            level + 2,
                                                        ).inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
                                                        field: "next",
                                                        dereferencing: false,
                                                    },
                                                    pos: *pos,
                                                }),
                                                args: Vec::new(),
                                            },
                                            pos: *pos,
                                        }),
                                    },
                                    pos: *pos,
                                })),
                                pos: *pos,
                            })]),
                            pos: *pos,
                        })),
                        pos: *pos,
                    }));

                    stmts
                }),
                pos: *pos,
            });

            i = 0;
            for scope in scopes {
                if let Some(astscope) = scope {
                    if hirscopes[i].is_none() && std::ptr::eq(*body, *astscope) {
                        hirscopes[i] = Some(foreachblock);
                    }
                }
                i += 1;
            }

            arena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(arena.alloc(HirNode::Expr {
                    expr: HirExpr::Block(vec![
                        stepvar,
                        arena.alloc(HirNode::Stmt {
                            stmt: HirStmt::ExprStmt(arena.alloc(HirNode::Expr {
                                expr: HirExpr::Assign {
                                    lhs: arena.alloc(HirNode::Expr {
                                        expr: HirExpr::Variable(varsymsymid),
                                        pos: *pos,
                                    }),
                                    rhs: arena.alloc(HirNode::Expr {
                                        expr: HirExpr::Call {
                                            func: arena.alloc(HirNode::Expr {
                                                expr: HirExpr::Member {
                                                    obj: lowerediter,
                                                    field: "next",
                                                    dereferencing: false,
                                                },
                                                pos: *pos,
                                            }),
                                            args: Vec::new(),
                                        },
                                        pos: *pos,
                                    }),
                                },
                                pos: *pos,
                            })),
                            pos: *pos,
                        }),
                        arena.alloc(HirNode::Stmt {
                            stmt: HirStmt::While {
                                cond: arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Binary {
                                        op: "!=".to_string(),
                                        left: arena.alloc(HirNode::Expr {
                                            expr: HirExpr::Variable(varsymsymid),
                                            pos: *pos,
                                        }),
                                        right: arena.alloc(HirNode::Expr {
                                            expr: HirExpr::Null,
                                            pos: *pos,
                                        }),
                                    },
                                    pos: *pos,
                                }),
                                body: foreachblock,
                            },
                            pos: *pos,
                        }),
                    ]),
                    pos: *pos,
                })),
                pos: *pos,
            })
        }
        Node::Stmt(Stmt::FunctionDefinition {
            name,
            arguments,
            returntype,
            body,
            ispublic,
            generics,
            pos,
        }) => arena.alloc(HirNode::Stmt {
            stmt: HirStmt::FunctionDefinition {
                name: name,
                arguments: {
                    let mut hirarguments: Vec<(&'src str, HirType<'hir, 'src>)> = Vec::new();
                    for argument in arguments {
                        hirarguments.push((
                            argument.0,
                            lower_type(
                                arena,
                                &argument.1,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| HirType::Normal {
                                name: "",
                                pos: *pos,
                            }),
                        ));
                    }

                    hirarguments
                },
                returntype: {
                    if let Some(s) = returntype {
                        Some(
                            lower_type(
                                arena,
                                s,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| HirType::Normal {
                                name: "",
                                pos: *pos,
                            }),
                        )
                    } else {
                        None
                    }
                },
                body: lowertohir(
                    arena,
                    body,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
                ispublic: *ispublic,
                generics: {
                    let mut hirgenerics: Vec<(&'src str, Vec<HirType<'hir, 'src>>)> = Vec::new();
                    for generic in generics {
                        let mut generictypes: Vec<HirType<'hir, 'src>> = Vec::new();
                        for generictype in &(generic.1) {
                            generictypes.push(
                                lower_type(
                                    arena,
                                    generictype,
                                    symtable,
                                    definitions,
                                    scopes,
                                    hirdefinitions,
                                    hirscopes,
                                    lowercontinueto,
                                    level,
                                )
                                .inspect_err(|e| errs.extend(e))
                                .unwrap_or_else(|_| {
                                    HirType::Normal {
                                        name: "",
                                        pos: *pos,
                                    }
                                }),
                            );
                        }
                        hirgenerics.push((generic.0, generictypes));
                    }

                    hirgenerics
                },
            },
            pos: *pos,
        }),
        Node::Stmt(Stmt::Struct {
            name,
            fields,
            methods,
            overloads,
            ispublic,
            generics,
            pos,
        }) => arena.alloc(HirNode::Stmt {
            stmt: HirStmt::Struct {
                name: name,
                fields: {
                    let mut hirfields: Vec<(&'src str, HirType<'hir, 'src>, bool)> = Vec::new();
                    for field in fields {
                        hirfields.push((
                            field.0,
                            lower_type(
                                arena,
                                &field.1,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| HirType::Normal {
                                name: "",
                                pos: *pos,
                            }),
                            field.2,
                        ));
                    }

                    hirfields
                },
                methods: {
                    let mut hirmethods: Vec<&'hir HirNode<'hir, 'src>> = Vec::new();
                    for method in methods {
                        hirmethods.push(
                            lowertohir(
                                arena,
                                method,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level + 1,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        );
                    }

                    hirmethods
                },
                overloads: {
                    let mut hiroverloads: Vec<&'hir HirNode<'hir, 'src>> = Vec::new();
                    for overload in overloads {
                        hiroverloads.push(
                            lowertohir(
                                arena,
                                overload,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level + 1,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        );
                    }

                    hiroverloads
                },
                ispublic: *ispublic,
                generics: {
                    let mut hirgenerics: Vec<(&'src str, Vec<HirType<'hir, 'src>>)> = Vec::new();
                    for generic in generics {
                        let mut generictypes: Vec<HirType<'hir, 'src>> = Vec::new();
                        for generictype in &generic.1 {
                            generictypes.push(
                                lower_type(
                                    arena,
                                    &generictype,
                                    symtable,
                                    definitions,
                                    scopes,
                                    hirdefinitions,
                                    hirscopes,
                                    lowercontinueto,
                                    level,
                                )
                                .inspect_err(|e| errs.extend(e))
                                .unwrap_or_else(|_| {
                                    HirType::Normal {
                                        name: "",
                                        pos: *pos,
                                    }
                                }),
                            );
                        }
                        hirgenerics.push((generic.0, generictypes));
                    }

                    hirgenerics
                },
            },
            pos: *pos,
        }),
        Node::Stmt(Stmt::Defer { stmt, pos }) => arena.alloc(HirNode::Stmt {
            stmt: HirStmt::Defer(
                lowertohir(
                    arena,
                    stmt,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
            ),
            pos: *pos,
        }),
        Node::Stmt(Stmt::Enum {
            enumname,
            enumtype,
            fields,
            methods,
            overloads,
            ispublic,
            pos,
        }) => arena.alloc(HirNode::Stmt {
            stmt: HirStmt::Enum {
                enumname: enumname,
                enumtype: lower_type(
                    arena,
                    enumtype,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| HirType::Normal {
                    name: "",
                    pos: *pos,
                }),
                fields: {
                    let mut enumfields: Vec<(&'src str, Option<&'hir HirNode<'hir, 'src>>)> =
                        Vec::new();
                    for field in fields {
                        enumfields.push((field.0, {
                            if let Some(s) = field.1 {
                                Some(
                                    lowertohir(
                                        arena,
                                        s,
                                        symtable,
                                        definitions,
                                        scopes,
                                        hirdefinitions,
                                        hirscopes,
                                        lowercontinueto,
                                        level,
                                    )
                                    .inspect_err(|e| errs.extend(e))
                                    .unwrap_or_else(|_| {
                                        arena.alloc(HirNode::Expr {
                                            expr: HirExpr::Number(0),
                                            pos: *pos,
                                        })
                                    }),
                                )
                            } else {
                                None
                            }
                        }))
                    }

                    enumfields
                },
                methods: {
                    let mut hirmethods: Vec<&'hir HirNode<'hir, 'src>> = Vec::new();
                    for method in methods {
                        hirmethods.push(
                            lowertohir(
                                arena,
                                method,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level + 1,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        );
                    }

                    hirmethods
                },
                overloads: {
                    let mut hiroverloads: Vec<&'hir HirNode<'hir, 'src>> = Vec::new();
                    for overload in overloads {
                        hiroverloads.push(
                            lowertohir(
                                arena,
                                overload,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level + 1,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| {
                                arena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(0),
                                    pos: *pos,
                                })
                            }),
                        );
                    }

                    hiroverloads
                },
                ispublic: *ispublic,
            },
            pos: *pos,
        }),
        Node::Stmt(Stmt::Overload {
            op,
            selfarg,
            other,
            returntype,
            block,
            ispublic,
            pos,
        }) => arena.alloc(HirNode::Stmt {
            stmt: HirStmt::Overload {
                op: op,
                selfarg: lower_type(
                    arena,
                    selfarg,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level + 1,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| HirType::Normal {
                    name: "",
                    pos: *pos,
                }),
                other: {
                    if let Some(o) = other {
                        Some((
                            o.0,
                            lower_type(
                                arena,
                                &o.1,
                                symtable,
                                definitions,
                                scopes,
                                hirdefinitions,
                                hirscopes,
                                lowercontinueto,
                                level + 1,
                            )
                            .inspect_err(|e| errs.extend(e))
                            .unwrap_or_else(|_| HirType::Normal {
                                name: "",
                                pos: *pos,
                            }),
                        ))
                    } else {
                        None
                    }
                },
                returntype: match returntype {
                    Some(r) => Some(
                        lower_type(
                            arena,
                            r,
                            symtable,
                            definitions,
                            scopes,
                            hirdefinitions,
                            hirscopes,
                            lowercontinueto,
                            level + 1,
                        )
                        .inspect_err(|e| errs.extend(e))
                        .unwrap_or_else(|_| HirType::Normal {
                            name: "",
                            pos: *pos,
                        }),
                    ),
                    None => None,
                },
                block: lowertohir(
                    arena,
                    block,
                    symtable,
                    definitions,
                    scopes,
                    hirdefinitions,
                    hirscopes,
                    lowercontinueto,
                    level + 1,
                )
                .inspect_err(|e| errs.extend(e))
                .unwrap_or_else(|_| {
                    arena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(0),
                        pos: *pos,
                    })
                }),
                ispublic: *ispublic,
            },
            pos: *pos,
        }),
    };

    i = 0;
    for definition in definitions {
        if let Some(def) = definition {
            if hirdefinitions[i].is_none() && std::ptr::eq(astnode, *def) {
                hirdefinitions[i] = Some(lowered);
            }
        }
        i += 1;
    }

    i = 0;
    for scope in scopes {
        if let Some(astscope) = scope {
            if hirscopes[i].is_none() && std::ptr::eq(astnode, *astscope) {
                hirscopes[i] = Some(lowered);
            }
        }
        i += 1;
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok(lowered)
    }
}

pub fn asttohir<'sym, 'ast, 'hir, 'src>(
    arena: &'hir Arena<HirNode<'hir, 'src>>,
    asts: &[&'ast Node<'ast, 'src>],
    symtable: &'sym mut Vec<Scope>,
    definitions: &'sym mut Vec<Option<&'ast Node<'ast, 'src>>>,
    scopes: &'sym mut Vec<Option<&'ast Node<'ast, 'src>>>,
) -> Result<
    (
        Vec<&'hir HirNode<'hir, 'src>>,
        Vec<Option<&'hir HirNode<'hir, 'src>>>,
        Vec<Option<&'hir HirNode<'hir, 'src>>>,
    ),
    Vec<(AstToHirLoweringError<'src>, CodePlace)>,
> {
    let mut hirs: Vec<&'hir HirNode<'hir, 'src>> = Vec::new();
    let mut hirdefinitions: Vec<Option<&'hir HirNode<'hir, 'src>>> = vec![None; definitions.len()];
    let mut hirscopes: Vec<Option<&'hir HirNode<'hir, 'src>>> = vec![None; scopes.len()];
    let mut errs: Vec<(AstToHirLoweringError<'src>, CodePlace)> = Vec::new();

    for ast in asts {
        let loweredast = lowertohir(
            arena,
            ast,
            symtable,
            definitions,
            scopes,
            &mut hirdefinitions,
            &mut hirscopes,
            None,
            0,
        );

        if let Err(e) = loweredast {
            errs.extend(e);
            continue;
        }

        hirs.push(loweredast.unwrap());
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((hirs, hirdefinitions, hirscopes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lexer::lexer;
    use crate::parser::parser::parse;
    use crate::semanticanalysis::symtablegen::symtablegen::gensymtable;
    use pretty_assertions::assert_eq;

    #[test]
    fn type_lowering_test1() {
        let arena = Arena::new();
        let lowered = lower_type(
            &arena,
            &Type::Normal {
                name: "i32",
                pos: CodePlace::new(1, 1),
            },
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            None,
            0,
        );
        assert_eq!(
            lowered.unwrap(),
            HirType::Normal {
                name: "i32",
                pos: CodePlace::new(1, 1)
            }
        );
    }

    #[test]
    fn type_lowering_test2() {
        let arena = Arena::new();
        let lowered = lower_type(
            &arena,
            &Type::Generic {
                genericname: "vec",
                generictype: vec![
                    Box::new(Type::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 5),
                    }),
                    Box::new(Type::Unit(CodePlace::new(1, 5))),
                ],
                pos: CodePlace::new(1, 1),
            },
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            None,
            0,
        );
        assert_eq!(
            lowered.unwrap(),
            HirType::Generic {
                genericname: "vec",
                generictype: vec![
                    Box::new(HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 5)
                    }),
                    Box::new(HirType::Unit(CodePlace::new(1, 5))),
                ],
                pos: CodePlace::new(1, 1)
            }
        );
    }

    #[test]
    fn type_lowering_test3() {
        let arena = Arena::new();
        let lowered = lower_type(
            &arena,
            &Type::Optional {
                ty: Box::new(Type::Module {
                    modtype: Box::new(Type::Slice {
                        slicetype: Box::new(Type::Normal {
                            name: "utils",
                            pos: CodePlace::new(1, 1),
                        }),
                        pos: CodePlace::new(1, 1),
                    }),
                    modfield: "Point",
                    pos: CodePlace::new(1, 1),
                }),
                pos: CodePlace::new(1, 1),
            },
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            None,
            0,
        );
        assert_eq!(
            lowered.unwrap(),
            HirType::Optional {
                ty: Box::new(HirType::Module {
                    modtype: Box::new(HirType::Slice {
                        slicetype: Box::new(HirType::Normal {
                            name: "utils",
                            pos: CodePlace::new(1, 1),
                        }),
                        pos: CodePlace::new(1, 1),
                    }),
                    modfield: "Point",
                    pos: CodePlace::new(1, 1),
                }),
                pos: CodePlace::new(1, 1),
            }
        );
    }

    #[test]
    fn type_lowering_test4() {
        let arena = Arena::new();
        let lowered = lower_type(
            &arena,
            &Type::Never(CodePlace::new(1, 1)),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            None,
            0,
        );
        assert_eq!(lowered.unwrap(), HirType::Never(CodePlace::new(1, 1)));
    }

    #[test]
    fn type_lowering_test5() {
        let arena = Arena::new();
        let lowered = lower_type(
            &arena,
            &Type::FunctionPointer {
                returntype: Box::new(Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 4),
                }),
                parameters: vec![Type::Normal {
                    name: "u64",
                    pos: CodePlace::new(1, 9),
                }],
                pos: CodePlace::new(1, 1),
            },
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            &mut Vec::new(),
            None,
            0,
        );
        assert_eq!(
            lowered.unwrap(),
            HirType::FunctionPointer {
                returntype: Box::new(HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 4),
                }),
                parameters: vec![HirType::Normal {
                    name: "u64",
                    pos: CodePlace::new(1, 9),
                }],
                pos: CodePlace::new(1, 1),
            }
        );
    }

    #[test]
    fn ast_to_hir_lowering_test1() {
        let tokens = lexer(b"const x: i32 = 5;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Number(5),
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let correcthir = (vec![vardecl], vec![Some(vardecl)], vec![None]);
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir,);
    }

    #[test]
    fn ast_to_hir_lowering_test2() {
        let tokens = lexer(b"const x: i32 = 5; const y: i32 = x;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl1 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Number(5),
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let vardecl2 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "y",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 28),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Variable(0),
                    pos: CodePlace::new(1, 34),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 19),
        });
        let correcthir = (
            vec![vardecl1, vardecl2],
            vec![Some(vardecl1), Some(vardecl2)],
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir,);
    }

    #[test]
    fn ast_to_hir_lowering_test3() {
        let tokens = lexer(b"const x: i32 = 1 + 2 + 3;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Binary {
                        op: "+".to_string(),
                        left: &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Binary {
                                op: "+".to_string(),
                                left: &*hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(1),
                                    pos: CodePlace::new(1, 16),
                                }),
                                right: &*hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(2),
                                    pos: CodePlace::new(1, 20),
                                }),
                            },
                            pos: CodePlace::new(1, 16),
                        }),
                        right: &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(3),
                            pos: CodePlace::new(1, 24),
                        }),
                    },
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let correcthir = (vec![vardecl], vec![Some(vardecl)], vec![None]);
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir,);
    }

    #[test]
    fn ast_to_hir_lowering_test4() {
        let tokens = lexer(b"1 + 1;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let correcthir = (
            vec![&*hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Binary {
                        op: "+".to_string(),
                        left: &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(1),
                            pos: CodePlace::new(1, 1),
                        }),
                        right: &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(1),
                            pos: CodePlace::new(1, 5),
                        }),
                    },
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1),
            })],
            Vec::new(),
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir,);
    }

    #[test]
    fn ast_to_hir_lowering_test5() {
        let tokens = lexer(b"1 = 2; 1 += 3;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let correcthir = (
            vec![
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Assign {
                            lhs: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(1),
                                pos: CodePlace::new(1, 1),
                            }),
                            rhs: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(2),
                                pos: CodePlace::new(1, 5),
                            }),
                        },
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                }),
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Assign {
                            lhs: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(1),
                                pos: CodePlace::new(1, 8),
                            }),
                            rhs: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Binary {
                                    op: "+".to_string(),
                                    left: &*hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Number(1),
                                        pos: CodePlace::new(1, 8),
                                    }),
                                    right: &*hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Number(3),
                                        pos: CodePlace::new(1, 13),
                                    }),
                                },
                                pos: CodePlace::new(1, 8),
                            }),
                        },
                        pos: CodePlace::new(1, 8),
                    })),
                    pos: CodePlace::new(1, 8),
                }),
            ],
            Vec::new(),
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test6() {
        let tokens = lexer(b"mut x: i32 = 5;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Mut {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 8),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Number(5),
                    pos: CodePlace::new(1, 14),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let correcthir = (vec![vardecl], vec![Some(vardecl)], vec![None]);
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir,);
    }

    #[test]
    fn ast_to_hir_lowering_test7() {
        let tokens = lexer(b"{mut x: i32 = 5; x = 314;}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Mut {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 9),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Number(5),
                    pos: CodePlace::new(1, 15),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 2),
        });
        let blockdecl = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![
                vardecl,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Assign {
                            lhs: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Variable(0),
                                pos: CodePlace::new(1, 18),
                            }),
                            rhs: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(314),
                                pos: CodePlace::new(1, 22),
                            }),
                        },
                        pos: CodePlace::new(1, 18),
                    })),
                    pos: CodePlace::new(1, 18),
                }),
            ]),
            pos: CodePlace::new(1, 2),
        });
        let correcthir = (
            vec![&*hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(blockdecl),
                pos: CodePlace::new(1, 1),
            })],
            vec![Some(vardecl)],
            vec![None, Some(blockdecl)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test8() {
        let tokens = lexer(b"pub fn x(a: T) -> i32 generic T {}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let funcbody = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 34),
        });
        let funcdecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::FunctionDefinition {
                name: "x",
                arguments: vec![(
                    "a",
                    HirType::Normal {
                        name: "T",
                        pos: CodePlace::new(1, 13),
                    },
                )],
                returntype: Some(HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 19),
                }),
                body: funcbody,
                ispublic: true,
                generics: vec![("T", Vec::new())],
            },
            pos: CodePlace::new(1, 5),
        });
        let correcthir = (
            vec![funcdecl],
            vec![Some(funcdecl), Some(funcdecl)],
            vec![None, Some(funcdecl), Some(funcbody)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir,);
    }

    #[test]
    fn ast_to_hir_lowering_test9() {
        let tokens = lexer(b"struct X { a: i32; }").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let structdecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Struct {
                name: "X",
                fields: vec![(
                    "a",
                    HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 15),
                    },
                    false,
                )],
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: false,
                generics: Vec::new(),
            },
            pos: CodePlace::new(1, 1),
        });
        let correcthir = (vec![structdecl], vec![Some(structdecl)], vec![None]);
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir,);
    }

    #[test]
    fn ast_to_hir_lowering_test10() {
        let tokens = lexer(b"enum X: i32 { a = 0, b }").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let enumdecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Enum {
                enumname: "X",
                enumtype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 9),
                },
                fields: vec![
                    (
                        "a",
                        Some(&*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(0),
                            pos: CodePlace::new(1, 19),
                        })),
                    ),
                    ("b", None),
                ],
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let correcthir = (vec![enumdecl], vec![Some(enumdecl)], vec![None]);
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test11() {
        let tokens =
            lexer(b"struct X { operator +(self*, other: X) -> X {mut a: X = other;}}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitons, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Mut {
                name: "a",
                vartype: HirType::Normal {
                    name: "X",
                    pos: CodePlace::new(1, 53),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Variable(3),
                    pos: CodePlace::new(1, 57),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 46),
        });
        let overloadbody = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![vardecl]),
            pos: CodePlace::new(1, 46),
        });
        let overload = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Overload {
                op: "+",
                selfarg: HirType::Pointer {
                    ty: Box::new(HirType::Normal {
                        name: "self",
                        pos: CodePlace::new(1, 23),
                    }),
                    pos: CodePlace::new(1, 23),
                },
                other: Some((
                    "other",
                    HirType::Normal {
                        name: "X",
                        pos: CodePlace::new(1, 37),
                    },
                )),
                returntype: Some(HirType::Normal {
                    name: "X",
                    pos: CodePlace::new(1, 43),
                }),
                block: overloadbody,
                ispublic: false,
            },
            pos: CodePlace::new(1, 21),
        });
        let structdecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Struct {
                name: "X",
                fields: Vec::new(),
                methods: Vec::new(),
                overloads: vec![overload],
                ispublic: false,
                generics: Vec::new(),
            },
            pos: CodePlace::new(1, 1),
        });
        let correcthir = (
            vec![structdecl],
            vec![
                Some(structdecl),
                Some(overload),
                Some(overload),
                Some(overload),
                Some(vardecl),
            ],
            vec![None, Some(overload), Some(overload), Some(overloadbody)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitons,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test12() {
        let tokens = lexer(b"continue;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let correcthir = (
            vec![&*hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Continue,
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1),
            })],
            Vec::new(),
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir,);
    }

    #[test]
    fn ast_to_hir_lowering_test13() {
        let tokens = lexer(b"break;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let correcthir = (
            vec![&*hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Break,
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1),
            })],
            Vec::new(),
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test14() {
        let tokens = lexer(b"while (10 > 5) {}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let body = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 17),
        });
        let correcthir = (
            vec![&*hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::While {
                    cond: &*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Binary {
                            op: ">".to_string(),
                            left: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(10),
                                pos: CodePlace::new(1, 8),
                            }),
                            right: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(5),
                                pos: CodePlace::new(1, 13),
                            }),
                        },
                        pos: CodePlace::new(1, 8),
                    }),
                    body: body,
                },
                pos: CodePlace::new(1, 1),
            })],
            Vec::new(),
            vec![None, Some(body)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test15() {
        let tokens = lexer(b"mut x: i32; for(x = 1; x <= 100; x += 1;) {}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Mut {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 8),
                },
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let whilebody = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![&*hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Block(vec![&*hirarena.alloc(HirNode::Stmt {
                        stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Assign {
                                lhs: &*hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Variable(0),
                                    pos: CodePlace::new(1, 34),
                                }),
                                rhs: &*hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Binary {
                                        op: "+".to_string(),
                                        left: &*hirarena.alloc(HirNode::Expr {
                                            expr: HirExpr::Variable(0),
                                            pos: CodePlace::new(1, 34),
                                        }),
                                        right: &*hirarena.alloc(HirNode::Expr {
                                            expr: HirExpr::Number(1),
                                            pos: CodePlace::new(1, 39),
                                        }),
                                    },
                                    pos: CodePlace::new(1, 34),
                                }),
                            },
                            pos: CodePlace::new(1, 34),
                        })),
                        pos: CodePlace::new(1, 13),
                    })]),
                    pos: CodePlace::new(1, 13),
                })),
                pos: CodePlace::new(1, 13),
            })]),
            pos: CodePlace::new(1, 13),
        });
        let correcthir = (
            vec![
                vardecl,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Block(vec![
                            &*hirarena.alloc(HirNode::Stmt {
                                stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Assign {
                                        lhs: &*hirarena.alloc(HirNode::Expr {
                                            expr: HirExpr::Variable(0),
                                            pos: CodePlace::new(1, 17),
                                        }),
                                        rhs: &*hirarena.alloc(HirNode::Expr {
                                            expr: HirExpr::Number(1),
                                            pos: CodePlace::new(1, 21),
                                        }),
                                    },
                                    pos: CodePlace::new(1, 17),
                                })),
                                pos: CodePlace::new(1, 13),
                            }),
                            &*hirarena.alloc(HirNode::Stmt {
                                stmt: HirStmt::While {
                                    cond: &*hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Binary {
                                            op: "<=".to_string(),
                                            left: &*hirarena.alloc(HirNode::Expr {
                                                expr: HirExpr::Variable(0),
                                                pos: CodePlace::new(1, 24),
                                            }),
                                            right: &*hirarena.alloc(HirNode::Expr {
                                                expr: HirExpr::Number(100),
                                                pos: CodePlace::new(1, 29),
                                            }),
                                        },
                                        pos: CodePlace::new(1, 24),
                                    }),
                                    body: whilebody,
                                },
                                pos: CodePlace::new(1, 13),
                            }),
                        ]),
                        pos: CodePlace::new(1, 13),
                    })),
                    pos: CodePlace::new(1, 13),
                }),
            ],
            vec![Some(vardecl)],
            vec![None, Some(whilebody)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test16() {
        let tokens = lexer(b"mut x: i32 = 0; for(;; x += 1;) {continue;}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Mut {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 8),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Number(0),
                    pos: CodePlace::new(1, 14),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let assignhir = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                expr: HirExpr::Assign {
                    lhs: &*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Variable(0),
                        pos: CodePlace::new(1, 24),
                    }),
                    rhs: &*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Binary {
                            op: "+".to_string(),
                            left: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Variable(0),
                                pos: CodePlace::new(1, 24),
                            }),
                            right: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(1),
                                pos: CodePlace::new(1, 29),
                            }),
                        },
                        pos: CodePlace::new(1, 24),
                    }),
                },
                pos: CodePlace::new(1, 24),
            })),
            pos: CodePlace::new(1, 34),
        });
        let forblockcontinue = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![
                assignhir,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Continue,
                        pos: CodePlace::new(1, 34),
                    })),
                    pos: CodePlace::new(1, 34),
                }),
            ]),
            pos: CodePlace::new(1, 34),
        });
        let forblock = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(forblockcontinue),
                    pos: CodePlace::new(1, 34),
                }),
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Block(vec![&*hirarena.alloc(HirNode::Stmt {
                            stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Assign {
                                    lhs: &*hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Variable(0),
                                        pos: CodePlace::new(1, 24),
                                    }),
                                    rhs: &*hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Binary {
                                            op: "+".to_string(),
                                            left: &*hirarena.alloc(HirNode::Expr {
                                                expr: HirExpr::Variable(0),
                                                pos: CodePlace::new(1, 24),
                                            }),
                                            right: &*hirarena.alloc(HirNode::Expr {
                                                expr: HirExpr::Number(1),
                                                pos: CodePlace::new(1, 29),
                                            }),
                                        },
                                        pos: CodePlace::new(1, 24),
                                    }),
                                },
                                pos: CodePlace::new(1, 24),
                            })),
                            pos: CodePlace::new(1, 17),
                        })]),
                        pos: CodePlace::new(1, 17),
                    })),
                    pos: CodePlace::new(1, 17),
                }),
            ]),
            pos: CodePlace::new(1, 17),
        });
        let correcthir = (
            vec![
                vardecl,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Block(vec![&*hirarena.alloc(HirNode::Stmt {
                            stmt: HirStmt::While {
                                cond: &*hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Boolean(true),
                                    pos: CodePlace::new(1, 17),
                                }),
                                body: forblock,
                            },
                            pos: CodePlace::new(1, 17),
                        })]),
                        pos: CodePlace::new(1, 17),
                    })),
                    pos: CodePlace::new(1, 17),
                }),
            ],
            vec![Some(vardecl)],
            vec![None, Some(forblock)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir,);
    }

    #[test]
    fn ast_to_hir_lowering_test17() {
        let tokens = lexer(b"const list: [3]i32; foreach(step: i32 in list) {}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "list",
                vartype: HirType::Array {
                    size: Some(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(3),
                        pos: CodePlace::new(1, 14),
                    })),
                    arrtype: Box::new(HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 16),
                    }),
                    pos: CodePlace::new(1, 13),
                },
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let assignhir = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                expr: HirExpr::Assign {
                    lhs: &*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Variable(1),
                        pos: CodePlace::new(1, 21),
                    }),
                    rhs: &*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Call {
                            func: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Member {
                                    obj: &*hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Variable(0),
                                        pos: CodePlace::new(1, 42),
                                    }),
                                    field: "next",
                                    dereferencing: false,
                                },
                                pos: CodePlace::new(1, 21),
                            }),
                            args: Vec::new(),
                        },
                        pos: CodePlace::new(1, 21),
                    }),
                },
                pos: CodePlace::new(1, 21),
            })),
            pos: CodePlace::new(1, 21),
        });
        let foreachbody = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![&*hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Block(vec![assignhir]),
                    pos: CodePlace::new(1, 21),
                })),
                pos: CodePlace::new(1, 21),
            })]),
            pos: CodePlace::new(1, 21),
        });
        let stepdecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Mut {
                name: "step",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 35),
                },
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 21),
        });
        let foreachblock = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                expr: HirExpr::Block(vec![
                    stepdecl,
                    assignhir,
                    &*hirarena.alloc(HirNode::Stmt {
                        stmt: HirStmt::While {
                            cond: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Binary {
                                    op: "!=".to_string(),
                                    left: &*hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Variable(1),
                                        pos: CodePlace::new(1, 21),
                                    }),
                                    right: &*hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Null,
                                        pos: CodePlace::new(1, 21),
                                    }),
                                },
                                pos: CodePlace::new(1, 21),
                            }),
                            body: foreachbody,
                        },
                        pos: CodePlace::new(1, 21),
                    }),
                ]),
                pos: CodePlace::new(1, 21),
            })),
            pos: CodePlace::new(1, 21),
        });
        let correcthir = (
            vec![vardecl, foreachblock],
            vec![
                Some(vardecl),
                Some(stepdecl),
            ],
            vec![None, Some(foreachblock), Some(foreachbody)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test18() {
        let tokens = lexer(b"const pi: f64 = 3.14; const txt: string = \"Hello, world!\"; const boolean: bool = true; const character: u8 = 'A';").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl1 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "pi",
                vartype: HirType::Normal {
                    name: "f64",
                    pos: CodePlace::new(1, 11),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::FloatingPoint(3.14),
                    pos: CodePlace::new(1, 17),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let vardecl2 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "txt",
                vartype: HirType::Normal {
                    name: "string",
                    pos: CodePlace::new(1, 34),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::StrLiteral(Cow::Borrowed(b"Hello, world!")),
                    pos: CodePlace::new(1, 43),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 23),
        });
        let vardecl3 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "boolean",
                vartype: HirType::Normal {
                    name: "bool",
                    pos: CodePlace::new(1, 75),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Boolean(true),
                    pos: CodePlace::new(1, 82),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 60),
        });
        let vardecl4 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "character",
                vartype: HirType::Normal {
                    name: "u8",
                    pos: CodePlace::new(1, 105),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::CharLiteral(b'A'),
                    pos: CodePlace::new(1, 110),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 88),
        });
        let correcthir = (
            vec![vardecl1, vardecl2, vardecl3, vardecl4],
            vec![
                Some(vardecl1),
                Some(vardecl2),
                Some(vardecl3),
                Some(vardecl4),
            ],
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test19() {
        let tokens = lexer(b"const box: i32 = -123; const newowner: i32 = move *box;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl1 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "box",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 12),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Unary {
                        op: "-".to_string(),
                        expr: &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(123),
                            pos: CodePlace::new(1, 19),
                        }),
                    },
                    pos: CodePlace::new(1, 18),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let vardecl2 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "newowner",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 40),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Move(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Dereference(&*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Variable(0),
                            pos: CodePlace::new(1, 52),
                        })),
                        pos: CodePlace::new(1, 51),
                    })),
                    pos: CodePlace::new(1, 46),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 24),
        });
        let correcthir = (
            vec![vardecl1, vardecl2],
            vec![Some(vardecl1), Some(vardecl2)],
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test20() {
        let tokens = lexer(b"const box: i32; const bit: u32 = box.bits[0];").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl1 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "box",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 12),
                },
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let vardecl2 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "bit",
                vartype: HirType::Normal {
                    name: "u32",
                    pos: CodePlace::new(1, 28),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Index {
                        obj: &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Member {
                                obj: &*hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Variable(0),
                                    pos: CodePlace::new(1, 34),
                                }),
                                field: "bits",
                                dereferencing: false,
                            },
                            pos: CodePlace::new(1, 38),
                        }),
                        index: &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(0),
                            pos: CodePlace::new(1, 43),
                        }),
                    },
                    pos: CodePlace::new(1, 43),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 17),
        });
        let correcthir = (
            vec![vardecl1, vardecl2],
            vec![Some(vardecl1), Some(vardecl2)],
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test21() {
        let tokens = lexer(b"fn x(a: i32) {} x(314);").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let fncbody = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 15),
        });
        let fncdecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::FunctionDefinition {
                name: "x",
                arguments: vec![(
                    "a",
                    HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 9),
                    },
                )],
                returntype: None,
                body: fncbody,
                ispublic: false,
                generics: Vec::new(),
            },
            pos: CodePlace::new(1, 1),
        });
        let correcthir = (
            vec![
                fncdecl,
                &*&*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Call {
                            func: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Variable(0),
                                pos: CodePlace::new(1, 17),
                            }),
                            args: vec![&*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(314),
                                pos: CodePlace::new(1, 19),
                            })],
                        },
                        pos: CodePlace::new(1, 18),
                    })),
                    pos: CodePlace::new(1, 17),
                }),
            ],
            vec![Some(&*fncdecl), Some(&*fncdecl)],
            vec![None, Some(&*fncdecl), Some(&*fncbody)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test22() {
        let tokens = lexer(b"struct X { a: i32; } X { a: 314, };").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let structdecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Struct {
                name: "X",
                fields: vec![(
                    "a",
                    HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 15),
                    },
                    false,
                )],
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: false,
                generics: Vec::new(),
            },
            pos: CodePlace::new(1, 1),
        });
        let correcthir = (
            vec![
                structdecl,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::StructObj {
                            structobj: 0,
                            fields: vec![(
                                "a",
                                hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(314),
                                    pos: CodePlace::new(1, 29),
                                }),
                            )],
                        },
                        pos: CodePlace::new(1, 24),
                    })),
                    pos: CodePlace::new(1, 22),
                }),
            ],
            vec![Some(structdecl)],
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test23() {
        let tokens = lexer(b"struct X { a: i32; } new X { a: 5 }; local new i32;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let structdecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Struct {
                name: "X",
                fields: vec![(
                    "a",
                    HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 15),
                    },
                    false,
                )],
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: false,
                generics: Vec::new(),
            },
            pos: CodePlace::new(1, 1),
        });
        let correcthir = (
            vec![
                structdecl,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::New {
                            islocal: false,
                            ty: Either::Right(&*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::StructObj {
                                    structobj: 0,
                                    fields: vec![(
                                        "a",
                                        &*hirarena.alloc(HirNode::Expr {
                                            expr: HirExpr::Number(5),
                                            pos: CodePlace::new(1, 33),
                                        }),
                                    )],
                                },
                                pos: CodePlace::new(1, 28),
                            })),
                        },
                        pos: CodePlace::new(1, 22),
                    })),
                    pos: CodePlace::new(1, 22),
                }),
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::New {
                            islocal: true,
                            ty: Either::Left(HirType::Normal {
                                name: "i32",
                                pos: CodePlace::new(1, 48),
                            }),
                        },
                        pos: CodePlace::new(1, 38),
                    })),
                    pos: CodePlace::new(1, 38),
                }),
            ],
            vec![Some(structdecl)],
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test24() {
        let tokens =
            lexer(b"const x: [_]i32 = [1, 2, 3]; const y: (i32, i32) = (314, 271);").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl1 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "x",
                vartype: HirType::Array {
                    size: None,
                    arrtype: Box::new(HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 13),
                    }),
                    pos: CodePlace::new(1, 10),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Array(vec![
                        &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(1),
                            pos: CodePlace::new(1, 20),
                        }),
                        &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(2),
                            pos: CodePlace::new(1, 23),
                        }),
                        &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(3),
                            pos: CodePlace::new(1, 26),
                        }),
                    ]),
                    pos: CodePlace::new(1, 19),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let vardecl2 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "y",
                vartype: HirType::Tuple {
                    ty: vec![
                        Box::new(HirType::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 40),
                        }),
                        Box::new(HirType::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 45),
                        }),
                    ],
                    pos: CodePlace::new(1, 39),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Tuple(vec![
                        &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(314),
                            pos: CodePlace::new(1, 53),
                        }),
                        &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(271),
                            pos: CodePlace::new(1, 58),
                        }),
                    ]),
                    pos: CodePlace::new(1, 53),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 30),
        });
        let correcthir = (
            vec![vardecl1, vardecl2],
            vec![Some(vardecl1), Some(vardecl2)],
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test25() {
        let tokens = lexer(b"if (true) {} else {} if (true) {}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let scope1 = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 12),
        });
        let scope2 = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 20),
        });
        let scope3 = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 33),
        });
        let correcthir = (
            vec![
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::If {
                            condition: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Boolean(true),
                                pos: CodePlace::new(1, 5),
                            }),
                            then: scope1,
                            elsebranch: Some(scope2),
                        },
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                }),
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::If {
                            condition: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Boolean(true),
                                pos: CodePlace::new(1, 26),
                            }),
                            then: scope3,
                            elsebranch: None,
                        },
                        pos: CodePlace::new(1, 22),
                    })),
                    pos: CodePlace::new(1, 22),
                }),
            ],
            Vec::new(),
            vec![None, Some(scope1), Some(scope2), Some(scope3)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test26() {
        let tokens = lexer(
            b"const x: i32 = 5; match (x) { 12 => {}, 5, 6, 7 => {}, 27..=36 => {}, _ => {}}",
        )
        .unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let scope1 = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 38),
        });
        let scope2 = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 53),
        });
        let scope3 = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 68),
        });
        let scope4 = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 77),
        });
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Number(5),
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let correcthir = (
            vec![
                vardecl,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Match {
                            value: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Variable(0),
                                pos: CodePlace::new(1, 26),
                            }),
                            matches: vec![
                                (
                                    HirMatchType::SingleMatch {
                                        matched: &*hirarena.alloc(HirNode::Expr {
                                            expr: HirExpr::Number(12),
                                            pos: CodePlace::new(1, 31),
                                        }),
                                        pos: CodePlace::new(1, 31),
                                    },
                                    scope1,
                                ),
                                (
                                    HirMatchType::MultipleMatch {
                                        matched: vec![
                                            HirMatchType::SingleMatch {
                                                matched: &*hirarena.alloc(HirNode::Expr {
                                                    expr: HirExpr::Number(5),
                                                    pos: CodePlace::new(1, 41),
                                                }),
                                                pos: CodePlace::new(1, 41),
                                            },
                                            HirMatchType::SingleMatch {
                                                matched: &*hirarena.alloc(HirNode::Expr {
                                                    expr: HirExpr::Number(6),
                                                    pos: CodePlace::new(1, 44),
                                                }),
                                                pos: CodePlace::new(1, 44),
                                            },
                                            HirMatchType::SingleMatch {
                                                matched: &*hirarena.alloc(HirNode::Expr {
                                                    expr: HirExpr::Number(7),
                                                    pos: CodePlace::new(1, 47),
                                                }),
                                                pos: CodePlace::new(1, 47),
                                            },
                                        ],
                                        pos: CodePlace::new(1, 41),
                                    },
                                    scope2,
                                ),
                                (
                                    HirMatchType::RangeMatch {
                                        begin: Some(&*hirarena.alloc(HirNode::Expr {
                                            expr: HirExpr::Number(27),
                                            pos: CodePlace::new(1, 56),
                                        })),
                                        end: Some(&*hirarena.alloc(HirNode::Expr {
                                            expr: HirExpr::Number(36),
                                            pos: CodePlace::new(1, 61),
                                        })),
                                        inclusive: true,
                                        pos: CodePlace::new(1, 56),
                                    },
                                    scope3,
                                ),
                                (HirMatchType::AnyMatch(CodePlace::new(1, 71)), scope4),
                            ],
                        },
                        pos: CodePlace::new(1, 19),
                    })),
                    pos: CodePlace::new(1, 19),
                }),
            ],
            vec![Some(vardecl)],
            vec![None, Some(scope1), Some(scope2), Some(scope3), Some(scope4)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test27() {
        let tokens =
            lexer(b"const x: i32 = 5; attempt (x) { value(s) => {}, null => {}, _ => {}}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let scope1 = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 46),
        });
        let scope2 = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 58),
        });
        let scope3 = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 67),
        });
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Number(5),
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let attempt = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Attempt {
                value: &*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Variable(0),
                    pos: CodePlace::new(1, 28),
                }),
                attempts: vec![
                    (HirAttemptType::ValueMatch(Some("s")), scope1),
                    (HirAttemptType::NullMatch, scope2),
                    (HirAttemptType::AnyMatch, scope3),
                ],
            },
            pos: CodePlace::new(1, 19),
        });
        let correcthir = (
            vec![
                vardecl,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(attempt),
                    pos: CodePlace::new(1, 19),
                }),
            ],
            vec![Some(vardecl), Some(attempt)],
            vec![None, Some(attempt), Some(attempt), Some(attempt), Some(scope1), Some(scope2), Some(scope3)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test28() {
        let tokens = lexer(b"mut x: i32 = 5; x++; x--; ++x; --x;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Mut {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 8),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Number(5),
                    pos: CodePlace::new(1, 14),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let correcthir = (
            vec![
                vardecl,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::IncrementPostfix(&*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Variable(0),
                            pos: CodePlace::new(1, 17),
                        })),
                        pos: CodePlace::new(1, 18),
                    })),
                    pos: CodePlace::new(1, 17),
                }),
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::DecrementPostfix(&*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Variable(0),
                            pos: CodePlace::new(1, 22),
                        })),
                        pos: CodePlace::new(1, 23),
                    })),
                    pos: CodePlace::new(1, 22),
                }),
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::IncrementPrefix(&*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Variable(0),
                            pos: CodePlace::new(1, 29),
                        })),
                        pos: CodePlace::new(1, 27),
                    })),
                    pos: CodePlace::new(1, 27),
                }),
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::DecrementPrefix(&*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Variable(0),
                            pos: CodePlace::new(1, 34),
                        })),
                        pos: CodePlace::new(1, 32),
                    })),
                    pos: CodePlace::new(1, 32),
                }),
            ],
            vec![Some(vardecl)],
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test29() {
        let tokens = lexer(b"null;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let correcthir = (
            vec![&*hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Null,
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1),
            })],
            Vec::new(),
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test30() {
        let tokens = lexer(b"yield 10; free 10; return 10; panic 10;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let correcthir = (
            vec![
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Yield(&*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(10),
                            pos: CodePlace::new(1, 7),
                        })),
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                }),
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Free(&*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(10),
                            pos: CodePlace::new(1, 16),
                        })),
                        pos: CodePlace::new(1, 11),
                    })),
                    pos: CodePlace::new(1, 11),
                }),
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Return(&*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(10),
                            pos: CodePlace::new(1, 27),
                        })),
                        pos: CodePlace::new(1, 20),
                    })),
                    pos: CodePlace::new(1, 20),
                }),
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Panic(&*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(10),
                            pos: CodePlace::new(1, 37),
                        })),
                        pos: CodePlace::new(1, 31),
                    })),
                    pos: CodePlace::new(1, 31),
                }),
            ],
            Vec::new(),
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test31() {
        let tokens = lexer(b"mut x: i32 = 0; for(;; x += 1;) {if (true) {continue;}}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Mut {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 8),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Number(0),
                    pos: CodePlace::new(1, 14),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let assignhir = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                expr: HirExpr::Assign {
                    lhs: &*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Variable(0),
                        pos: CodePlace::new(1, 24),
                    }),
                    rhs: &*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Binary {
                            op: "+".to_string(),
                            left: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Variable(0),
                                pos: CodePlace::new(1, 24),
                            }),
                            right: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(1),
                                pos: CodePlace::new(1, 29),
                            }),
                        },
                        pos: CodePlace::new(1, 24),
                    }),
                },
                pos: CodePlace::new(1, 24),
            })),
            pos: CodePlace::new(1, 17),
        });
        let forblockcontinue = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![
                assignhir,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Continue,
                        pos: CodePlace::new(1, 45),
                    })),
                    pos: CodePlace::new(1, 45),
                }),
            ]),
            pos: CodePlace::new(1, 45),
        });
        let ifthen = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![&*hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(forblockcontinue),
                pos: CodePlace::new(1, 45),
            })]),
            pos: CodePlace::new(1, 45),
        });
        let forblock = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::If {
                            condition: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Boolean(true),
                                pos: CodePlace::new(1, 38),
                            }),
                            then: ifthen,
                            elsebranch: None,
                        },
                        pos: CodePlace::new(1, 34),
                    })),
                    pos: CodePlace::new(1, 34),
                }),
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Block(vec![&*hirarena.alloc(HirNode::Stmt {
                            stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Assign {
                                    lhs: &*hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Variable(0),
                                        pos: CodePlace::new(1, 24),
                                    }),
                                    rhs: &*hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Binary {
                                            op: "+".to_string(),
                                            left: &*hirarena.alloc(HirNode::Expr {
                                                expr: HirExpr::Variable(0),
                                                pos: CodePlace::new(1, 24),
                                            }),
                                            right: &*hirarena.alloc(HirNode::Expr {
                                                expr: HirExpr::Number(1),
                                                pos: CodePlace::new(1, 29),
                                            }),
                                        },
                                        pos: CodePlace::new(1, 24),
                                    }),
                                },
                                pos: CodePlace::new(1, 24),
                            })),
                            pos: CodePlace::new(1, 17),
                        })]),
                        pos: CodePlace::new(1, 17),
                    })),
                    pos: CodePlace::new(1, 17),
                }),
            ]),
            pos: CodePlace::new(1, 17),
        });
        let correcthir = (
            vec![
                vardecl,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Block(vec![&*hirarena.alloc(HirNode::Stmt {
                            stmt: HirStmt::While {
                                cond: &*hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Boolean(true),
                                    pos: CodePlace::new(1, 17),
                                }),
                                body: forblock,
                            },
                            pos: CodePlace::new(1, 17),
                        })]),
                        pos: CodePlace::new(1, 17),
                    })),
                    pos: CodePlace::new(1, 17),
                }),
            ],
            vec![Some(vardecl)],
            vec![None, Some(forblock), Some(ifthen)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test32() {
        let tokens = lexer(b"const x: i32 = 5; attempt (x) { fail(s) => {} }").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let scope1 = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(Vec::new()),
            pos: CodePlace::new(1, 45),
        });
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Number(5),
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let attempt = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Attempt {
                value: &*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Variable(0),
                    pos: CodePlace::new(1, 28),
                }),
                attempts: vec![(HirAttemptType::FailMatch(Some("s")), scope1)],
            },
            pos: CodePlace::new(1, 19),
        });
        let correcthir = (
            vec![
                vardecl,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(attempt),
                    pos: CodePlace::new(1, 19),
                }),
            ],
            vec![Some(vardecl), Some(attempt)],
            vec![None, Some(attempt), Some(scope1)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test33() {
        let tokens = lexer(b"defer panic 10;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let correcthir = (
            vec![&*hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::Defer(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Panic(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(10),
                        pos: CodePlace::new(1, 13),
                    })),
                    pos: CodePlace::new(1, 7),
                })),
                pos: CodePlace::new(1, 1),
            })],
            Vec::new(),
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test34() {
        let tokens = lexer(b"x = 5;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let correcterr = vec![(
            AstToHirLoweringError::SymbolNotFound("x"),
            CodePlace::new(1, 1),
        )];
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap_err();

        assert_eq!(hir, correcterr);
    }

    #[test]
    fn ast_to_hir_lowering_test36() {
        let tokens = lexer(b"const x: i32 = 5; x; mut x: u64 = 10; x;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl1 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Number(5),
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let vardecl2 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Mut {
                name: "x",
                vartype: HirType::Normal {
                    name: "u64",
                    pos: CodePlace::new(1, 29),
                },
                value: Some(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Number(10),
                    pos: CodePlace::new(1, 35),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 22),
        });
        let correcthir = (
            vec![
                vardecl1,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Variable(0),
                        pos: CodePlace::new(1, 19),
                    })),
                    pos: CodePlace::new(1, 19),
                }),
                vardecl2,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Variable(1),
                        pos: CodePlace::new(1, 39),
                    })),
                    pos: CodePlace::new(1, 39),
                }),
            ],
            vec![Some(vardecl1), Some(vardecl2)],
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test37() {
        let tokens = lexer(b"x; const x: i32 = 5;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let correcterr = vec![(
            AstToHirLoweringError::SymbolNotFound("x"),
            CodePlace::new(1, 1),
        )];
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap_err();

        assert_eq!(hir, correcterr);
    }

    #[test]
    fn ast_to_hir_lowering_test38() {
        let tokens = lexer(b"const x: i32; x[1..2];").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let vardecl1 = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "x",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 10),
                },
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let correcthir = (
            vec![
                vardecl1,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Slice {
                            obj: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Variable(0),
                                pos: CodePlace::new(1, 15),
                            }),
                            start: Some(&*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(1),
                                pos: CodePlace::new(1, 17),
                            })),
                            end: Some(&*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(2),
                                pos: CodePlace::new(1, 20),
                            })),
                            inclusive: false,
                        },
                        pos: CodePlace::new(1, 20),
                    })),
                    pos: CodePlace::new(1, 15),
                }),
            ],
            vec![Some(vardecl1)],
            vec![None],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }

    #[test]
    fn ast_to_hir_lowering_test39() {
        let tokens = lexer(b"{const list: [3]i32; foreach(step: i32 in list) {}}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopes) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let stepdecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Mut {
                name: "step",
                vartype: HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 36),
                },
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 22),
        });
        let vardecl = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::Const {
                name: "list",
                vartype: HirType::Array {
                    size: Some(&*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(3),
                        pos: CodePlace::new(1, 15),
                    })),
                    arrtype: Box::new(HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 17),
                    }),
                    pos: CodePlace::new(1, 14),
                },
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 2),
        });
        let assignhir = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                expr: HirExpr::Assign {
                    lhs: &*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Variable(1),
                        pos: CodePlace::new(1, 22),
                    }),
                    rhs: &*hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Call {
                            func: &*hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Member {
                                    obj: &*hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Variable(0),
                                        pos: CodePlace::new(1, 43),
                                    }),
                                    field: "next",
                                    dereferencing: false,
                                },
                                pos: CodePlace::new(1, 22),
                            }),
                            args: Vec::new(),
                        },
                        pos: CodePlace::new(1, 22),
                    }),
                },
                pos: CodePlace::new(1, 22),
            })),
            pos: CodePlace::new(1, 22),
        });
        let foreachbody = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![&*hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(&*hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Block(vec![assignhir]),
                    pos: CodePlace::new(1, 22),
                })),
                pos: CodePlace::new(1, 22),
            })]),
            pos: CodePlace::new(1, 22),
        });
        let foreachblockinside = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![
                stepdecl,
                assignhir,
                &*hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::While {
                        cond: &*hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Binary {
                                op: "!=".to_string(),
                                left: &*hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Variable(1),
                                    pos: CodePlace::new(1, 22),
                                }),
                                right: &*hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Null,
                                    pos: CodePlace::new(1, 22),
                                }),
                            },
                            pos: CodePlace::new(1, 22),
                        }),
                        body: foreachbody,
                    },
                    pos: CodePlace::new(1, 22),
                }),
            ]),
            pos: CodePlace::new(1, 22),
        });
        let foreachblock = &*hirarena.alloc(HirNode::Stmt {
            stmt: HirStmt::ExprStmt(foreachblockinside),
            pos: CodePlace::new(1, 22),
        });
        let finalblock = &*hirarena.alloc(HirNode::Expr {
            expr: HirExpr::Block(vec![vardecl, foreachblock]),
            pos: CodePlace::new(1, 2),
        });
        let correcthir = (
            vec![&*hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(finalblock),
                pos: CodePlace::new(1, 1),
            })],
            vec![
                Some(vardecl),
                Some(stepdecl),
            ],
            vec![None, Some(finalblock), Some(foreachbody), Some(foreachbody)],
        );
        let hir = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopes,
        )
        .unwrap();

        assert_eq!(hir, correcthir);
    }
}
