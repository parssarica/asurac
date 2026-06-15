use crate::common::Either;
use crate::parser::parser::{Expr, Node, Stmt, Type};
use crate::symtablegen::symtablegen::{Scope, ScopeId, Symbol, SymbolKind};
use crate::CodePlace;
use std::borrow::Cow;
use typed_arena::Arena;

#[derive(PartialEq, Debug, Clone)]
pub enum HirNode<'ast, 'hir, 'src> {
    Expr {
        expr: HirExpr<'ast, 'hir, 'src>,
        pos: CodePlace,
    },
    Stmt {
        stmt: HirStmt<'ast, 'hir, 'src>,
        pos: CodePlace,
    },
}

#[derive(PartialEq, Debug, Clone)]
pub enum HirStmt<'ast, 'hir, 'src> {
    ExprStmt(&'hir HirNode<'ast, 'hir, 'src>),
    Const {
        name: &'src str,
        vartype: HirType<'ast, 'hir, 'src>,
        value: Option<&'hir HirNode<'ast, 'hir, 'src>>,
        ispublic: bool,
    },
    Mut {
        name: &'src str,
        vartype: HirType<'ast, 'hir, 'src>,
        value: Option<&'hir HirNode<'ast, 'hir, 'src>>,
        ispublic: bool,
    },
    While {
        cond: &'hir HirNode<'ast, 'hir, 'src>,
        body: &'hir HirNode<'ast, 'hir, 'src>,
    },
    Foreach {
        variable: &'src str,
        vartype: &'hir HirType<'ast, 'hir, 'src>,
        iter: &'hir HirNode<'ast, 'hir, 'src>,
        body: &'hir HirNode<'ast, 'hir, 'src>,
    },
    FunctionDefinition {
        name: &'src str,
        arguments: Vec<(&'src str, HirType<'ast, 'hir, 'src>)>,
        returntype: Option<HirType<'ast, 'hir, 'src>>,
        body: &'hir HirNode<'ast, 'hir, 'src>,
        ispublic: bool,
        generics: Vec<(&'src str, Vec<HirType<'ast, 'hir, 'src>>)>,
    },
    Struct {
        name: &'src str,
        fields: Vec<(&'src str, HirType<'ast, 'hir, 'src>, bool)>,
        methods: Vec<&'hir HirNode<'ast, 'hir, 'src>>,
        overloads: Vec<&'hir HirNode<'ast, 'hir, 'src>>,
        ispublic: bool,
        generics: Vec<(&'src str, Vec<HirType<'ast, 'hir, 'src>>)>,
    },
    Defer(&'hir HirNode<'ast, 'hir, 'src>),
    Enum {
        enumname: &'src str,
        enumtype: HirType<'ast, 'hir, 'src>,
        fields: Vec<(&'src str, Option<&'hir HirNode<'ast, 'hir, 'src>>)>,
        methods: Vec<&'hir HirNode<'ast, 'hir, 'src>>,
        overloads: Vec<&'hir HirNode<'ast, 'hir, 'src>>,
        ispublic: bool,
    },
    Overload {
        op: &'src str,
        selfarg: HirType<'ast, 'hir, 'src>,
        othername: &'src str,
        othertype: HirType<'ast, 'hir, 'src>,
        returntype: HirType<'ast, 'hir, 'src>,
        block: &'hir HirNode<'ast, 'hir, 'src>,
        ispublic: bool,
    },
}

#[derive(PartialEq, Debug, Clone)]
pub enum HirExpr<'ast, 'hir, 'src> {
    Number(u64),
    FloatingPoint(f64),
    StrLiteral(Cow<'src, [u8]>),
    Boolean(bool),
    CharLiteral(u8),
    Variable(&'ast Symbol<'hir, 'src>),
    Tuple(Vec<&'hir HirNode<'ast, 'hir, 'src>>),
    Assign {
        lhs: &'hir HirNode<'ast, 'hir, 'src>,
        rhs: &'hir HirNode<'ast, 'hir, 'src>,
    },
    Binary {
        op: String,
        left: &'hir HirNode<'ast, 'hir, 'src>,
        right: &'hir HirNode<'ast, 'hir, 'src>,
    },
    Unary {
        op: &'src str,
        expr: &'hir HirNode<'ast, 'hir, 'src>,
    },
    If {
        condition: &'hir HirNode<'ast, 'hir, 'src>,
        then: &'hir HirNode<'ast, 'hir, 'src>,
        elsebranch: Option<&'hir HirNode<'ast, 'hir, 'src>>,
    },
    Block(Vec<&'hir HirNode<'ast, 'hir, 'src>>),
    Call {
        func: &'hir HirNode<'ast, 'hir, 'src>,
        args: Vec<&'hir HirNode<'ast, 'hir, 'src>>,
    },
    New {
        islocal: bool,
        ty: Either<HirType<'ast, 'hir, 'src>, &'hir HirNode<'ast, 'hir, 'src>>,
    },
    StructObj {
        structobj: &'hir Symbol<'hir, 'src>,
        fields: Vec<(&'src str, &'hir HirNode<'ast, 'hir, 'src>)>,
    },
    Member {
        obj: &'hir HirNode<'ast, 'hir, 'src>,
        field: &'src str,
        dereferencing: bool,
    },
    IncrementPrefix(&'hir HirNode<'ast, 'hir, 'src>),
    IncrementPostfix(&'hir HirNode<'ast, 'hir, 'src>),
    DecrementPrefix(&'hir HirNode<'ast, 'hir, 'src>),
    DecrementPostfix(&'hir HirNode<'ast, 'hir, 'src>),
    Array(&'hir HirNode<'ast, 'hir, 'src>),
    Move(&'hir HirNode<'ast, 'hir, 'src>),
    Index {
        obj: &'hir HirNode<'ast, 'hir, 'src>,
        index: &'hir HirNode<'ast, 'hir, 'src>,
    },
    Dereference(&'hir HirNode<'ast, 'hir, 'src>),
    Attempt {
        value: &'hir HirNode<'ast, 'hir, 'src>,
        valuename: Option<&'hir Symbol<'hir, 'src>>,
        valueexpr: &'hir HirNode<'ast, 'hir, 'src>,
        isnull: bool,
        failname: Option<&'hir Symbol<'hir, 'src>>,
        nullfailexpr: &'hir HirNode<'ast, 'hir, 'src>,
    },
    Default(&'hir HirNode<'ast, 'hir, 'src>),
    Return(&'hir HirNode<'ast, 'hir, 'src>),
    Panic(&'hir HirNode<'ast, 'hir, 'src>),
    Match(&'hir HirNode<'ast, 'hir, 'src>),
    Free(&'hir HirNode<'ast, 'hir, 'src>),
    Yield(&'hir HirNode<'ast, 'hir, 'src>),
    Continue,
    Break,
}

#[derive(PartialEq, Debug, Clone)]
pub enum HirType<'ast, 'hir, 'src> {
    Normal {
        name: &'src str,
        pos: CodePlace,
    },
    Generic {
        genericname: &'src str,
        generictype: Vec<Box<HirType<'ast, 'hir, 'src>>>,
        pos: CodePlace,
    },
    Tuple {
        ty: Vec<Box<HirType<'ast, 'hir, 'src>>>,
        pos: CodePlace,
    },
    Array {
        size: Option<&'hir HirNode<'ast, 'hir, 'src>>,
        arrtype: Box<HirType<'ast, 'hir, 'src>>,
        pos: CodePlace,
    },
    Slice {
        slicetype: Box<HirType<'ast, 'hir, 'src>>,
        pos: CodePlace,
    },
    Pointer {
        ty: Box<HirType<'ast, 'hir, 'src>>,
        pos: CodePlace,
    },
    Module {
        modtype: Box<HirType<'ast, 'hir, 'src>>,
        modfield: &'src str,
        pos: CodePlace,
    },
    Optional {
        ty: Box<HirType<'ast, 'hir, 'src>>,
        pos: CodePlace,
    },
    Unit(CodePlace),
}

#[derive(PartialEq, Debug, Clone)]
pub enum MatchType<'ast, 'hir, 'src> {
    SingleMatch {
        matched: &'hir HirNode<'ast, 'hir, 'src>,
        pos: CodePlace,
    },
    MultipleMatch {
        matched: Vec<Box<MatchType<'ast, 'hir, 'src>>>,
        pos: CodePlace,
    },
    RangeMatch {
        begin: Option<&'hir HirNode<'ast, 'hir, 'src>>,
        end: Option<&'hir HirNode<'ast, 'hir, 'src>>,
        inclusive: bool,
        pos: CodePlace,
    },
    AnyMatch(CodePlace),
}

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum AstToHirLoweringError<'src> {
    SymbolNotFound(&'src str),
}

fn lower_type<'ast, 'hir, 'src>(
    arena: &'hir Arena<HirNode<'ast, 'hir, 'src>>,
    ty: &Type<'ast, 'src>,
    symtable: &'ast [Scope<'ast, 'src>],
) -> Result<HirType<'ast, 'hir, 'src>, Vec<(AstToHirLoweringError<'src>, CodePlace)>> {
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
                        let lowered = lower_type(arena, &*x, symtable);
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
                    let lowered = lower_type(arena, &*x, symtable);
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
                    Some(lowertohir(arena, s, symtable, 0)?)
                } else {
                    None
                }
            },
            arrtype: {
                let lowered = lower_type(arena, arrtype, symtable);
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
            slicetype: Box::new(lower_type(arena, slicetype, symtable)?),
            pos: *pos,
        },
        Type::Pointer { ty: pointedty, pos } => HirType::Pointer {
            ty: Box::new(lower_type(arena, pointedty, symtable)?),
            pos: *pos,
        },
        Type::Module {
            modtype,
            modfield,
            pos,
        } => HirType::Module {
            modtype: Box::new(lower_type(arena, modtype, symtable)?),
            modfield: modfield,
            pos: *pos,
        },
        Type::Optional {
            ty: optionalty,
            pos,
        } => HirType::Optional {
            ty: Box::new(lower_type(arena, optionalty, symtable)?),
            pos: *pos,
        },
        Type::Unit(pos) => HirType::Unit(*pos),
    };

    if errs.len() == 0 {
        Ok(hirtype)
    } else {
        Err(errs)
    }
}

fn lowertohir<'ast, 'hir, 'src>(
    arena: &'hir Arena<HirNode<'ast, 'hir, 'src>>,
    astnode: &'ast Node<'ast, 'src>,
    symtable: &'ast [Scope<'ast, 'src>],
    level: usize,
) -> Result<&'hir mut HirNode<'ast, 'hir, 'src>, Vec<(AstToHirLoweringError<'src>, CodePlace)>> {
    Ok(match astnode {
        Node::Expr(Expr::Number { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Number(*expr),
            pos: *pos,
        }),
        Node::Expr(Expr::Ident { expr, pos }) => {
            let mut searchlevel = level;
            let mut symbol: Option<&Symbol<'ast, 'src>>;
            loop {
                symbol = symtable[searchlevel]
                    .symbols
                    .iter()
                    .find(|&x| &x.name == expr);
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
                return Err(vec![(AstToHirLoweringError::SymbolNotFound(expr), *pos)]);
            }

            arena.alloc(HirNode::Expr {
                expr: HirExpr::Variable(symbol.unwrap()),
                pos: *pos,
            })
        }
        Node::Expr(Expr::Binary {
            op,
            left,
            right,
            pos,
        }) => match op.as_ref() {
            "=" => arena.alloc(HirNode::Expr {
                expr: HirExpr::Assign {
                    lhs: lowertohir(arena, left, symtable, level)?,
                    rhs: lowertohir(arena, right, symtable, level)?,
                },
                pos: *pos,
            }),
            _ if op.as_ref().ends_with("=") && op != "<=" && op != ">=" && op != "==" => {
                let lhs = lowertohir(arena, left, symtable, level)?;
                arena.alloc(HirNode::Expr {
                    expr: HirExpr::Assign {
                        lhs: lhs,
                        rhs: arena.alloc(HirNode::Expr {
                            expr: HirExpr::Binary {
                                op: op.as_ref().trim_end_matches('=').to_string(),
                                left: lhs,
                                right: lowertohir(arena, right, symtable, level)?,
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
                    left: lowertohir(arena, left, symtable, level)?,
                    right: lowertohir(arena, right, symtable, level)?,
                },
                pos: *pos,
            }),
        },
        Node::Expr(Expr::Block { expr, pos }) => {
            let mut nodes: Vec<&'hir HirNode<'ast, 'hir, 'src>> = Vec::new();

            for node in expr {
                nodes.push(lowertohir(arena, node, symtable, level + 1)?);
            }

            arena.alloc(HirNode::Expr {
                expr: HirExpr::Block(nodes),
                pos: *pos,
            })
        }
        Node::Expr(Expr::Continue(pos)) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Continue,
            pos: *pos,
        }),
        Node::Expr(Expr::Break(pos)) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Break,
            pos: *pos,
        }),
        Node::Stmt(Stmt::ExprStmt { stmt, pos }) => arena.alloc(HirNode::Stmt {
            stmt: HirStmt::ExprStmt(lowertohir(arena, stmt, symtable, level)?),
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
                vartype: lower_type(arena, vartype, symtable)?,
                value: {
                    if let Some(s) = value {
                        Some(lowertohir(arena, s, symtable, level)?)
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
                vartype: lower_type(arena, vartype, symtable)?,
                value: {
                    if let Some(s) = value {
                        Some(lowertohir(arena, s, symtable, level)?)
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
                cond: lowertohir(arena, cond, symtable, level)?,
                body: lowertohir(arena, body, symtable, level)?,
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
                    let mut stmts: Vec<&'hir HirNode<'ast, 'hir, 'src>> = Vec::new();

                    if let Some(s) = init {
                        stmts.push(arena.alloc(HirNode::Stmt {
                            stmt: HirStmt::ExprStmt(lowertohir(arena, s, symtable, level)?),
                            pos: *pos,
                        }));
                    }

                    stmts.push(arena.alloc(HirNode::Stmt {
                        stmt: HirStmt::While {
                            cond: {
                                if let Some(s) = cond {
                                    lowertohir(arena, s, symtable, level)?
                                } else {
                                    arena.alloc(HirNode::Expr {
                                        expr: HirExpr::Boolean(true),
                                        pos: *pos,
                                    })
                                }
                            },
                            body: {
                                let bodyhir = lowertohir(arena, body, symtable, level)?;

                                if let Some(s) = update {
                                    match bodyhir {
                                        HirNode::Expr {
                                            expr: HirExpr::Block(blockstmts),
                                            ..
                                        } => {
                                            let loweredupdate =
                                                lowertohir(arena, s, symtable, level + 1)?;
                                            blockstmts.push(arena.alloc(HirNode::Stmt {
                                                stmt: HirStmt::ExprStmt(loweredupdate),
                                                pos: *pos,
                                            }));

                                            for stmt in blockstmts.iter_mut() {
                                                match stmt {
                                                    HirNode::Stmt {
                                                        stmt:
                                                            HirStmt::ExprStmt(HirNode::Expr {
                                                                expr: HirExpr::Continue,
                                                                ..
                                                            }),
                                                        pos: stmtpos,
                                                    } => {
                                                        *stmt = arena.alloc(HirNode::Stmt {
                                                            stmt: HirStmt::ExprStmt(arena.alloc(HirNode::Expr {
                                                            expr: HirExpr::Block(vec![
                                                                arena.alloc(HirNode::Stmt {
                                                                    stmt: HirStmt::ExprStmt(
                                                                        loweredupdate,
                                                                    ),
                                                                    pos: *stmtpos,
                                                                }),
                                                                &stmt,
                                                            ]),
                                                            pos: *stmtpos,
                                                        })),
                                                            pos: *stmtpos
                                                        });
                                                    }
                                                    _ => (),
                                                }
                                            }
                                        }
                                        _ => unreachable!(),
                                    }
                                }

                                bodyhir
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
                    let mut hirarguments: Vec<(&'src str, HirType<'ast, 'hir, 'src>)> = Vec::new();
                    for argument in arguments {
                        hirarguments.push((argument.0, lower_type(arena, &argument.1, symtable)?));
                    }

                    hirarguments
                },
                returntype: {
                    if let Some(s) = returntype {
                        Some(lower_type(arena, s, symtable)?)
                    } else {
                        None
                    }
                },
                body: lowertohir(arena, body, symtable, level)?,
                ispublic: *ispublic,
                generics: {
                    let mut hirgenerics: Vec<(&'src str, Vec<HirType<'ast, 'hir, 'src>>)> =
                        Vec::new();
                    for generic in generics {
                        let mut generictypes: Vec<HirType<'ast, 'hir, 'src>> = Vec::new();
                        for generictype in &(generic.1) {
                            generictypes.push(lower_type(arena, generictype, symtable)?);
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
                    let mut hirfields: Vec<(&'src str, HirType<'ast, 'hir, 'src>, bool)> =
                        Vec::new();
                    for field in fields {
                        hirfields.push((field.0, lower_type(arena, &field.1, symtable)?, field.2));
                    }

                    hirfields
                },
                methods: {
                    let mut hirmethods: Vec<&'hir HirNode<'ast, 'hir, 'src>> = Vec::new();
                    for method in methods {
                        hirmethods.push(lowertohir(arena, method, symtable, level + 1)?);
                    }

                    hirmethods
                },
                overloads: {
                    let mut hiroverloads: Vec<&'hir HirNode<'ast, 'hir, 'src>> = Vec::new();
                    for overload in overloads {
                        hiroverloads.push(lowertohir(arena, overload, symtable, level + 1)?);
                    }

                    hiroverloads
                },
                ispublic: *ispublic,
                generics: {
                    let mut hirgenerics: Vec<(&'src str, Vec<HirType<'ast, 'hir, 'src>>)> =
                        Vec::new();
                    for generic in generics {
                        let mut generictypes: Vec<HirType<'ast, 'hir, 'src>> = Vec::new();
                        for generictype in &generic.1 {
                            generictypes.push(lower_type(arena, &generictype, symtable)?);
                        }
                        hirgenerics.push((generic.0, generictypes));
                    }

                    hirgenerics
                },
            },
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
                enumtype: lower_type(arena, enumtype, symtable)?,
                fields: {
                    let mut enumfields: Vec<(&'src str, Option<&'hir HirNode<'ast, 'hir, 'src>>)> =
                        Vec::new();
                    for field in fields {
                        enumfields.push((field.0, {
                            if let Some(s) = field.1 {
                                Some(lowertohir(arena, s, symtable, level)?)
                            } else {
                                None
                            }
                        }))
                    }

                    enumfields
                },
                methods: {
                    let mut hirmethods: Vec<&'hir HirNode<'ast, 'hir, 'src>> = Vec::new();
                    for method in methods {
                        hirmethods.push(lowertohir(arena, method, symtable, level + 1)?);
                    }

                    hirmethods
                },
                overloads: {
                    let mut hiroverloads: Vec<&'hir HirNode<'ast, 'hir, 'src>> = Vec::new();
                    for overload in overloads {
                        hiroverloads.push(lowertohir(arena, overload, symtable, level + 1)?);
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
            othername,
            othertype,
            returntype,
            block,
            ispublic,
            pos,
        }) => arena.alloc(HirNode::Stmt {
            stmt: HirStmt::Overload {
                op: op,
                selfarg: lower_type(arena, selfarg, symtable)?,
                othername: othername,
                othertype: lower_type(arena, othertype, symtable)?,
                returntype: lower_type(arena, returntype, symtable)?,
                block: lowertohir(arena, block, symtable, level)?,
                ispublic: *ispublic,
            },
            pos: *pos,
        }),
        _ => todo!(),
    })
}

pub fn asttohir<'ast, 'hir, 'src>(
    arena: &'hir Arena<HirNode<'ast, 'hir, 'src>>,
    asts: &[&'ast Node<'ast, 'src>],
    symtable: &'ast [Scope<'ast, 'src>],
) -> Result<Vec<&'hir HirNode<'ast, 'hir, 'src>>, Vec<(AstToHirLoweringError<'src>, CodePlace)>> {
    let mut hirs: Vec<&'hir HirNode<'ast, 'hir, 'src>> = Vec::new();

    for ast in asts {
        hirs.push(lowertohir(arena, ast, symtable, 0)?);
    }

    Ok(hirs)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lexer::lexer;
    use crate::parser::parser::parse;
    use crate::symtablegen::symtablegen::gensymtable;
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
            &[],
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
                generictype: vec![Box::new(Type::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 5),
                })],
                pos: CodePlace::new(1, 1),
            },
            &[],
        );
        assert_eq!(
            lowered.unwrap(),
            HirType::Generic {
                genericname: "vec",
                generictype: vec![Box::new(HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 5)
                })],
                pos: CodePlace::new(1, 1)
            }
        );
    }

    #[test]
    fn ast_to_hir_lowering_test1() {
        let tokens = lexer(b"const x: i32 = 5;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::Const {
                    name: "x",
                    vartype: HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 10),
                    },
                    value: Some(hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(5),
                        pos: CodePlace::new(1, 16),
                    })),
                    ispublic: false,
                },
                pos: CodePlace::new(1, 1),
            })],
        );
    }

    #[test]
    fn ast_to_hir_lowering_test2() {
        let tokens = lexer(b"const x: i32 = 5; const y: i32 = x;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![
                hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::Const {
                        name: "x",
                        vartype: HirType::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 10),
                        },
                        value: Some(hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(5),
                            pos: CodePlace::new(1, 16),
                        })),
                        ispublic: false,
                    },
                    pos: CodePlace::new(1, 1),
                }),
                hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::Const {
                        name: "y",
                        vartype: HirType::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 28),
                        },
                        value: Some(hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Variable(&(symtable[0].symbols[0])),
                            pos: CodePlace::new(1, 34),
                        })),
                        ispublic: false,
                    },
                    pos: CodePlace::new(1, 19),
                })
            ],
        );
    }

    #[test]
    fn ast_to_hir_lowering_test3() {
        let tokens = lexer(b"const x: i32 = 1 + 2 + 3;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::Const {
                    name: "x",
                    vartype: HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 10),
                    },
                    value: Some(hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Binary {
                            op: "+".to_string(),
                            left: hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Binary {
                                    op: "+".to_string(),
                                    left: hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Number(1),
                                        pos: CodePlace::new(1, 16),
                                    }),
                                    right: hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Number(2),
                                        pos: CodePlace::new(1, 20),
                                    }),
                                },
                                pos: CodePlace::new(1, 20),
                            }),
                            right: hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(3),
                                pos: CodePlace::new(1, 24),
                            })
                        },
                        pos: CodePlace::new(1, 24),
                    })),
                    ispublic: false,
                },
                pos: CodePlace::new(1, 1),
            }),],
        );
    }

    #[test]
    fn ast_to_hir_lowering_test4() {
        let tokens = lexer(b"1 + 1;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Binary {
                        op: "+".to_string(),
                        left: hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(1),
                            pos: CodePlace::new(1, 1),
                        }),
                        right: hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(1),
                            pos: CodePlace::new(1, 5),
                        }),
                    },
                    pos: CodePlace::new(1, 5),
                })),
                pos: CodePlace::new(1, 1),
            }),],
        );
    }

    #[test]
    fn ast_to_hir_lowering_test5() {
        let tokens = lexer(b"1 = 2; 1 += 3;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![
                hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Assign {
                            lhs: hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(1),
                                pos: CodePlace::new(1, 1),
                            }),
                            rhs: hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(2),
                                pos: CodePlace::new(1, 5),
                            }),
                        },
                        pos: CodePlace::new(1, 5),
                    })),
                    pos: CodePlace::new(1, 1),
                }),
                hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Assign {
                            lhs: hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(1),
                                pos: CodePlace::new(1, 8),
                            }),
                            rhs: hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Binary {
                                    op: "+".to_string(),
                                    left: hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Number(1),
                                        pos: CodePlace::new(1, 8)
                                    }),
                                    right: hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Number(3),
                                        pos: CodePlace::new(1, 13)
                                    }),
                                },
                                pos: CodePlace::new(1, 13),
                            }),
                        },
                        pos: CodePlace::new(1, 13),
                    })),
                    pos: CodePlace::new(1, 1),
                })
            ],
        );
    }

    #[test]
    fn ast_to_hir_lowering_test6() {
        let tokens = lexer(b"mut x: i32 = 5;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::Mut {
                    name: "x",
                    vartype: HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 8)
                    },
                    value: Some(hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Number(5),
                        pos: CodePlace::new(1, 14),
                    })),
                    ispublic: false,
                },
                pos: CodePlace::new(1, 1),
            })],
        );
    }

    #[test]
    fn ast_to_hir_lowering_test7() {
        let tokens = lexer(b"{mut x: i32 = 5; x = 314;}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Block(vec![
                        hirarena.alloc(HirNode::Stmt {
                            stmt: HirStmt::Mut {
                                name: "x",
                                vartype: HirType::Normal {
                                    name: "i32",
                                    pos: CodePlace::new(1, 9),
                                },
                                value: Some(hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Number(5),
                                    pos: CodePlace::new(1, 15),
                                })),
                                ispublic: false,
                            },
                            pos: CodePlace::new(1, 2),
                        }),
                        hirarena.alloc(HirNode::Stmt {
                            stmt: HirStmt::ExprStmt(hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Assign {
                                    lhs: hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Variable(&(symtable[1].symbols[0])),
                                        pos: CodePlace::new(1, 18)
                                    }),
                                    rhs: hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Number(314),
                                        pos: CodePlace::new(1, 22)
                                    }),
                                },
                                pos: CodePlace::new(1, 22),
                            })),
                            pos: CodePlace::new(1, 2),
                        })
                    ]),
                    pos: CodePlace::new(1, 2),
                })),
                pos: CodePlace::new(1, 1),
            })]
        );
    }

    #[test]
    fn ast_to_hir_lowering_test8() {
        let tokens = lexer(b"pub fn x(a: T) -> i32 generic T {}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::FunctionDefinition {
                    name: "x",
                    arguments: vec![(
                        "a",
                        HirType::Normal {
                            name: "T",
                            pos: CodePlace::new(1, 13),
                        }
                    )],
                    returntype: Some(HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 19),
                    }),
                    body: hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Block(Vec::new()),
                        pos: CodePlace::new(1, 34),
                    }),
                    ispublic: true,
                    generics: vec![("T", Vec::new()),],
                },
                pos: CodePlace::new(1, 5),
            })]
        );
    }

    #[test]
    fn ast_to_hir_lowering_test9() {
        let tokens = lexer(b"struct X { a: i32; }").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::Struct {
                    name: "X",
                    fields: vec![(
                        "a",
                        HirType::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 15),
                        },
                        false
                    )],
                    methods: Vec::new(),
                    overloads: Vec::new(),
                    ispublic: false,
                    generics: Vec::new(),
                },
                pos: CodePlace::new(1, 1),
            })]
        );
    }

    #[test]
    fn ast_to_hir_lowering_test10() {
        let tokens = lexer(b"enum X: i32 { a = 0, b }").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::Enum {
                    enumname: "X",
                    enumtype: HirType::Normal {
                        name: "i32",
                        pos: CodePlace::new(1, 9),
                    },
                    fields: vec![
                        (
                            "a",
                            Some(hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(0),
                                pos: CodePlace::new(1, 19),
                            })),
                        ),
                        ("b", None,)
                    ],
                    methods: Vec::new(),
                    overloads: Vec::new(),
                    ispublic: false,
                },
                pos: CodePlace::new(1, 1),
            })]
        );
    }

    #[test]
    fn ast_to_hir_lowering_test11() {
        let tokens =
            lexer(b"struct X { operator +(self*, other: X) -> X {mut a: X = other;}}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::Struct {
                    name: "X",
                    fields: Vec::new(),
                    methods: Vec::new(),
                    overloads: vec![hirarena.alloc(HirNode::Stmt {
                        stmt: HirStmt::Overload {
                            op: "+",
                            selfarg: HirType::Pointer {
                                ty: Box::new(HirType::Normal {
                                    name: "self",
                                    pos: CodePlace::new(1, 23),
                                }),
                                pos: CodePlace::new(1, 23),
                            },
                            othername: "other",
                            othertype: HirType::Normal {
                                name: "X",
                                pos: CodePlace::new(1, 37),
                            },
                            returntype: HirType::Normal {
                                name: "X",
                                pos: CodePlace::new(1, 43),
                            },
                            block: hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Block(vec![hirarena.alloc(HirNode::Stmt {
                                    stmt: HirStmt::Mut {
                                        name: "a",
                                        vartype: HirType::Normal {
                                            name: "X",
                                            pos: CodePlace::new(1, 53),
                                        },
                                        value: Some(hirarena.alloc(HirNode::Expr {
                                            expr: HirExpr::Variable(&(symtable[2].symbols[1])),
                                            pos: CodePlace::new(1, 57),
                                        })),
                                        ispublic: false
                                    },
                                    pos: CodePlace::new(1, 46),
                                })]),
                                pos: CodePlace::new(1, 46),
                            }),
                            ispublic: false
                        },
                        pos: CodePlace::new(1, 21),
                    }),],
                    ispublic: false,
                    generics: Vec::new(),
                },
                pos: CodePlace::new(1, 1),
            })]
        );
    }

    #[test]
    fn ast_to_hir_lowering_test12() {
        let tokens = lexer(b"continue;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Continue,
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1),
            })]
        );
    }

    #[test]
    fn ast_to_hir_lowering_test13() {
        let tokens = lexer(b"break;").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::ExprStmt(hirarena.alloc(HirNode::Expr {
                    expr: HirExpr::Break,
                    pos: CodePlace::new(1, 1),
                })),
                pos: CodePlace::new(1, 1),
            })]
        );
    }

    #[test]
    fn ast_to_hir_lowering_test14() {
        let tokens = lexer(b"while (10 > 5) {}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![hirarena.alloc(HirNode::Stmt {
                stmt: HirStmt::While {
                    cond: hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Binary {
                            op: ">".to_string(),
                            left: hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(10),
                                pos: CodePlace::new(1, 8)
                            }),
                            right: hirarena.alloc(HirNode::Expr {
                                expr: HirExpr::Number(5),
                                pos: CodePlace::new(1, 13)
                            }),
                        },
                        pos: CodePlace::new(1, 13),
                    }),
                    body: hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Block(Vec::new()),
                        pos: CodePlace::new(1, 17),
                    }),
                },
                pos: CodePlace::new(1, 1),
            })]
        );
    }

    #[test]
    fn ast_to_hir_lowering_test15() {
        let tokens = lexer(b"mut x: i32; for(x = 1; x <= 100; x += 1;) {}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![
                hirarena.alloc(HirNode::Stmt {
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
                }),
                hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Block(vec![
                            hirarena.alloc(HirNode::Stmt {
                                stmt: HirStmt::ExprStmt(hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Assign {
                                        lhs: hirarena.alloc(HirNode::Expr {
                                            expr: HirExpr::Variable(&(symtable[0].symbols[0])),
                                            pos: CodePlace::new(1, 17)
                                        }),
                                        rhs: hirarena.alloc(HirNode::Expr {
                                            expr: HirExpr::Number(1),
                                            pos: CodePlace::new(1, 21)
                                        }),
                                    },
                                    pos: CodePlace::new(1, 21),
                                })),
                                pos: CodePlace::new(1, 13),
                            }),
                            hirarena.alloc(HirNode::Stmt {
                                stmt: HirStmt::While {
                                    cond: hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Binary {
                                            op: "<=".to_string(),
                                            left: hirarena.alloc(HirNode::Expr {
                                                expr: HirExpr::Variable(&(symtable[0].symbols[0])),
                                                pos: CodePlace::new(1, 24)
                                            }),
                                            right: hirarena.alloc(HirNode::Expr {
                                                expr: HirExpr::Number(100),
                                                pos: CodePlace::new(1, 29)
                                            }),
                                        },
                                        pos: CodePlace::new(1, 29),
                                    }),
                                    body: hirarena.alloc(HirNode::Expr {
                                        expr: HirExpr::Block(vec![hirarena.alloc(HirNode::Stmt {
                                            stmt: HirStmt::ExprStmt(hirarena.alloc(
                                                HirNode::Expr {
                                                    expr: HirExpr::Assign {
                                                        lhs: hirarena.alloc(HirNode::Expr {
                                                            expr: HirExpr::Variable(
                                                                &(symtable[0].symbols[0])
                                                            ),
                                                            pos: CodePlace::new(1, 34)
                                                        }),
                                                        rhs: hirarena.alloc(HirNode::Expr {
                                                            expr: HirExpr::Binary {
                                                                op: "+".to_string(),
                                                                left: hirarena.alloc(
                                                                    HirNode::Expr {
                                                                        expr: HirExpr::Variable(
                                                                            &(symtable[0].symbols
                                                                                [0])
                                                                        ),
                                                                        pos: CodePlace::new(1, 34)
                                                                    }
                                                                ),
                                                                right: hirarena.alloc(
                                                                    HirNode::Expr {
                                                                        expr: HirExpr::Number(1),
                                                                        pos: CodePlace::new(1, 39),
                                                                    }
                                                                )
                                                            },
                                                            pos: CodePlace::new(1, 39),
                                                        })
                                                    },
                                                    pos: CodePlace::new(1, 39),
                                                }
                                            )),
                                            pos: CodePlace::new(1, 13),
                                        })]),
                                        pos: CodePlace::new(1, 44),
                                    }),
                                },
                                pos: CodePlace::new(1, 13),
                            })
                        ]),
                        pos: CodePlace::new(1, 13),
                    })),
                    pos: CodePlace::new(1, 13),
                })
            ]
        );
    }

    #[test]
    fn ast_to_hir_lowering_test16() {
        let tokens = lexer(b"mut x: i32 = 0; for(;; x += 1;) {continue;}").unwrap();
        let arena = Arena::new();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let hir = asttohir(&hirarena, &asts, &symtable).unwrap();

        assert_eq!(
            hir,
            vec![
                hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::Mut {
                        name: "x",
                        vartype: HirType::Normal {
                            name: "i32",
                            pos: CodePlace::new(1, 8),
                        },
                        value: Some(hirarena.alloc(HirNode::Expr {
                            expr: HirExpr::Number(0),
                            pos: CodePlace::new(1, 14),
                        })),
                        ispublic: false,
                    },
                    pos: CodePlace::new(1, 1),
                }),
                hirarena.alloc(HirNode::Stmt {
                    stmt: HirStmt::ExprStmt(hirarena.alloc(HirNode::Expr {
                        expr: HirExpr::Block(vec![hirarena.alloc(HirNode::Stmt {
                            stmt: HirStmt::While {
                                cond: hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Boolean(true),
                                    pos: CodePlace::new(1, 17),
                                }),
                                body: hirarena.alloc(HirNode::Expr {
                                    expr: HirExpr::Block(vec![hirarena.alloc(HirNode::Stmt {
                                        stmt: HirStmt::ExprStmt(hirarena.alloc(HirNode::Expr {
                                            expr: HirExpr::Block(vec![
                                                hirarena.alloc(HirNode::Stmt {
                                                    stmt: HirStmt::ExprStmt(hirarena.alloc(
                                                        HirNode::Expr {
                                                            expr: HirExpr::Assign {
                                                                lhs: hirarena.alloc(HirNode::Expr {
                                                                    expr: HirExpr::Variable(
                                                                        &(symtable[0].symbols[0])
                                                                    ),
                                                                    pos: CodePlace::new(1, 24)
                                                                }),
                                                                rhs: hirarena.alloc(HirNode::Expr {
                                                                    expr: HirExpr::Binary {
                                                                        op: "+".to_string(),
                                                                        left: hirarena.alloc(HirNode::Expr {expr: HirExpr::Variable(
                                                                            &(symtable[0].symbols
                                                                                [0])
                                                                        ), pos: CodePlace::new(1, 24)}),
                                                                        right: hirarena.alloc(HirNode::Expr {expr: HirExpr::Number(1), pos: CodePlace::new(1, 29) }),
                                                                    },
                                                                    pos: CodePlace::new(1, 29)
                                                                }),
                                                            },
                                                            pos: CodePlace::new(1, 29),
                                                        }
                                                    )),
                                                    pos: CodePlace::new(1, 34),
                                                }),
                                                hirarena.alloc(HirNode::Stmt {
                                                    stmt: HirStmt::ExprStmt(hirarena.alloc(
                                                        HirNode::Expr {
                                                            expr: HirExpr::Continue,
                                                            pos: CodePlace::new(1, 34),
                                                        }
                                                    )),
                                                    pos: CodePlace::new(1, 34),
                                                })
                                            ]),
                                            pos: CodePlace::new(1, 34),
                                        })),
                                        pos: CodePlace::new(1, 34),
                                    }), hirarena.alloc(HirNode::Stmt {
                                                    stmt: HirStmt::ExprStmt(hirarena.alloc(
                                                        HirNode::Expr {
                                                            expr: HirExpr::Assign {
                                                                lhs: hirarena.alloc(HirNode::Expr {
                                                                    expr: HirExpr::Variable(
                                                                        &(symtable[0].symbols[0])
                                                                    ),
                                                                    pos: CodePlace::new(1, 24)
                                                                }),
                                                                rhs: hirarena.alloc(HirNode::Expr {
                                                                    expr: HirExpr::Binary {
                                                                        op: "+".to_string(),
                                                                        left: hirarena.alloc(HirNode::Expr {expr: HirExpr::Variable(
                                                                            &(symtable[0].symbols
                                                                                [0])
                                                                        ), pos: CodePlace::new(1, 24)}),
                                                                        right: hirarena.alloc(HirNode::Expr {expr: HirExpr::Number(1), pos: CodePlace::new(1, 29) }),
                                                                    },
                                                                    pos: CodePlace::new(1, 29)
                                                                }),
                                                            },
                                                            pos: CodePlace::new(1, 29),
                                                        }
                                                    )),
                                                    pos: CodePlace::new(1, 17),
                                                })]),
                                    pos: CodePlace::new(1, 34),
                                }),
                            },
                            pos: CodePlace::new(1, 17),
                        })]),
                        pos: CodePlace::new(1, 17),
                    })),
                    pos: CodePlace::new(1, 17),
                })
            ]
        );
    }
}
