use crate::common::Either;
use crate::parser::parser::{Expr, Node, Stmt, Type};
use crate::symtablegen::symtablegen::{Scope, ScopeId, Symbol, SymbolKind};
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
    Foreach {
        variable: &'src str,
        vartype: &'hir HirType<'hir, 'src>,
        iter: &'hir HirNode<'hir, 'src>,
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
        othername: &'src str,
        othertype: HirType<'hir, 'src>,
        returntype: HirType<'hir, 'src>,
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
    Variable(&'hir Symbol<'hir, 'src>),
    Tuple(Vec<&'hir HirNode<'hir, 'src>>),
    Binary {
        op: Cow<'src, str>,
        left: &'hir HirNode<'hir, 'src>,
        right: &'hir HirNode<'hir, 'src>,
    },
    Unary {
        op: Cow<'src, str>,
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
        structobj: &'hir Symbol<'hir, 'src>,
        fields: Vec<(&'src str, &'hir Node<'hir, 'src>)>,
    },
    Member {
        obj: &'hir Node<'hir, 'src>,
        field: &'src str,
        dereferencing: bool,
    },
    IncrementPrefix(&'hir HirNode<'hir, 'src>),
    IncrementPostfix(&'hir HirNode<'hir, 'src>),
    DecrementPrefix(&'hir HirNode<'hir, 'src>),
    DecrementPostfix(&'hir HirNode<'hir, 'src>),
    Array(&'hir HirNode<'hir, 'src>),
    Move(&'hir HirNode<'hir, 'src>),
    Index {
        obj: &'hir HirNode<'hir, 'src>,
        index: &'hir HirNode<'hir, 'src>,
    },
    Dereference(&'hir HirNode<'hir, 'src>),
    Attempt {
        value: &'hir HirNode<'hir, 'src>,
        valuename: Option<&'hir Symbol<'hir, 'src>>,
        valueexpr: &'hir HirNode<'hir, 'src>,
        isnull: bool,
        failname: Option<&'hir Symbol<'hir, 'src>>,
        nullfailexpr: &'hir HirNode<'hir, 'src>,
    },
    Default(&'hir HirNode<'hir, 'src>),
    Return(&'hir HirNode<'hir, 'src>),
    Panic(&'hir HirNode<'hir, 'src>),
    Match(&'hir HirNode<'hir, 'src>),
    Free(&'hir HirNode<'hir, 'src>),
    Yield(&'hir HirNode<'hir, 'src>),
    Continue,
    Break,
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
    Unit(CodePlace),
}

#[derive(PartialEq, Debug, Clone)]
pub enum MatchType<'hir, 'src> {
    SingleMatch {
        matched: &'hir HirNode<'hir, 'src>,
        pos: CodePlace,
    },
    MultipleMatch {
        matched: Vec<Box<MatchType<'hir, 'src>>>,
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

#[derive(PartialEq, Debug, Clone, Copy)]
pub enum AstToHirLoweringError {}

fn lower_type<'ast, 'hir, 'src>(
    arena: &'hir Arena<HirNode<'hir, 'src>>,
    ty: &Type<'ast, 'src>,
    symtable: &[Scope<'ast, 'src>],
) -> Result<HirType<'hir, 'src>, Vec<(AstToHirLoweringError, CodePlace)>> {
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
                    Some(lowertohir(arena, s, symtable)?)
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
    arena: &'hir Arena<HirNode<'hir, 'src>>,
    astnode: &'ast Node<'ast, 'src>,
    symtable: &[Scope<'ast, 'src>],
) -> Result<&'hir HirNode<'hir, 'src>, Vec<(AstToHirLoweringError, CodePlace)>> {
    Ok(match astnode {
        Node::Expr(Expr::Number { expr, pos }) => arena.alloc(HirNode::Expr {
            expr: HirExpr::Number(*expr),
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
                        Some(lowertohir(arena, s, symtable)?)
                    } else {
                        None
                    }
                },
                ispublic: *ispublic,
            },
            pos: *pos,
        }),
        _ => todo!(),
    })
}

pub fn asttohir<'ast, 'hir, 'src>(
    arena: &'hir Arena<HirNode<'hir, 'src>>,
    asts: &[&'ast Node<'ast, 'src>],
    symtable: &[Scope<'ast, 'src>],
) -> Result<Vec<&'hir HirNode<'hir, 'src>>, Vec<(AstToHirLoweringError, CodePlace)>> {
    let mut hirs: Vec<&'hir HirNode<'hir, 'src>> = Vec::new();

    for ast in asts {
        hirs.push(lowertohir(arena, ast, symtable)?);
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
}
