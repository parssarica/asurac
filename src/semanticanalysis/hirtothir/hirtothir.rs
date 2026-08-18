use crate::common::Either;
use crate::semanticanalysis::asttohir::asttohir::{
    HirAttemptType, HirExpr, HirMatchType, HirNode, HirStmt, HirType,
};
use crate::semanticanalysis::symtablegen::symtablegen::{Scope, SymbolKind};
use crate::CodePlace;
use std::borrow::Cow;
use std::fmt::{self, Write};
use typed_arena::Arena;

macro_rules! expecttype {
    ($expected:expr, $found:expr, $tyarena:expr, $errs:expr, $position:expr) => {
        match $found {
            _ if $expected.is_none() => $found,
            _ if $found.coerces_with($expected.unwrap()) => $expected.unwrap(),
            _ => {
                let borrowed = &mut $errs;
                borrowed.push((
                    HirToThirLoweringError::TypeMismatch {
                        expected: format_opt(&$expected),
                        found: format!("{}", $found),
                        secondarypos: $expected.unwrap().pos,
                    },
                    $position,
                ));
                &*$tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Never,
                    pos: $position,
                })
            }
        }
    };
}

#[derive(PartialEq, Debug, Clone)]
pub enum ThirNode<'thir, 'src> {
    Expr {
        expr: ThirExpr<'thir, 'src>,
        ty: &'thir ThirType<'thir, 'src>,
        pos: CodePlace,
    },
    Stmt {
        stmt: ThirStmt<'thir, 'src>,
        pos: CodePlace,
    },
}

#[derive(PartialEq, Debug, Clone)]
pub enum ThirStmt<'thir, 'src> {
    ExprStmt(&'thir ThirNode<'thir, 'src>),
    Const {
        name: &'src str,
        vartype: &'thir ThirType<'thir, 'src>,
        value: Option<&'thir ThirNode<'thir, 'src>>,
        ispublic: bool,
    },
    Mut {
        name: &'src str,
        vartype: &'thir ThirType<'thir, 'src>,
        value: Option<&'thir ThirNode<'thir, 'src>>,
        ispublic: bool,
    },
    While {
        cond: &'thir ThirNode<'thir, 'src>,
        body: &'thir ThirNode<'thir, 'src>,
    },
    FunctionDefinition {
        name: &'src str,
        arguments: Vec<(&'src str, &'thir ThirType<'thir, 'src>)>,
        returntype: &'thir ThirType<'thir, 'src>,
        body: &'thir ThirNode<'thir, 'src>,
        ispublic: bool,
        generics: Vec<(&'src str, Vec<&'thir ThirType<'thir, 'src>>)>,
    },
    Struct {
        name: &'src str,
        fields: Vec<(&'src str, &'thir ThirType<'thir, 'src>, bool)>,
        methods: Vec<&'thir ThirNode<'thir, 'src>>,
        overloads: Vec<&'thir ThirNode<'thir, 'src>>,
        ispublic: bool,
        generics: Vec<(&'src str, Vec<&'thir ThirType<'thir, 'src>>)>,
    },
    Defer(&'thir ThirNode<'thir, 'src>),
    Enum {
        enumname: &'src str,
        enumtype: &'thir ThirType<'thir, 'src>,
        fields: Vec<(&'src str, Option<&'thir ThirNode<'thir, 'src>>)>,
        methods: Vec<&'thir ThirNode<'thir, 'src>>,
        overloads: Vec<&'thir ThirNode<'thir, 'src>>,
        ispublic: bool,
    },
    Overload {
        op: &'src str,
        selfarg: &'thir ThirType<'thir, 'src>,
        other: Option<(&'src str, &'thir ThirType<'thir, 'src>)>,
        returntype: &'thir ThirType<'thir, 'src>,
        block: &'thir ThirNode<'thir, 'src>,
        ispublic: bool,
    },
}

#[derive(PartialEq, Debug, Clone)]
pub enum ThirExpr<'thir, 'src> {
    Number(u64),
    FloatingPoint(f64),
    StrLiteral(Cow<'src, [u8]>),
    Boolean(bool),
    CharLiteral(u8),
    Variable(usize),
    Tuple(Vec<&'thir ThirNode<'thir, 'src>>),
    Assign {
        lhs: &'thir ThirNode<'thir, 'src>,
        rhs: &'thir ThirNode<'thir, 'src>,
    },
    Binary {
        op: String,
        left: &'thir ThirNode<'thir, 'src>,
        right: &'thir ThirNode<'thir, 'src>,
    },
    Unary {
        op: String,
        expr: &'thir ThirNode<'thir, 'src>,
    },
    If {
        condition: &'thir ThirNode<'thir, 'src>,
        then: &'thir ThirNode<'thir, 'src>,
        elsebranch: Option<&'thir ThirNode<'thir, 'src>>,
    },
    Block(Vec<&'thir ThirNode<'thir, 'src>>),
    Call {
        func: &'thir ThirNode<'thir, 'src>,
        args: Vec<&'thir ThirNode<'thir, 'src>>,
    },
    GenericCall {
        func: &'thir ThirNode<'thir, 'src>,
        args: Vec<&'thir ThirNode<'thir, 'src>>,
        generics: Vec<&'thir ThirType<'thir, 'src>>,
    },
    New {
        islocal: bool,
        ty: Either<&'thir ThirType<'thir, 'src>, &'thir ThirNode<'thir, 'src>>,
    },
    StructObj {
        structobj: usize,
        fields: Vec<(&'src str, &'thir ThirNode<'thir, 'src>, Option<usize>)>,
    },
    Member {
        obj: &'thir ThirNode<'thir, 'src>,
        field: &'src str,
        dereferencing: bool,
    },
    IncrementPrefix(&'thir ThirNode<'thir, 'src>),
    IncrementPostfix(&'thir ThirNode<'thir, 'src>),
    DecrementPrefix(&'thir ThirNode<'thir, 'src>),
    DecrementPostfix(&'thir ThirNode<'thir, 'src>),
    Array(Vec<&'thir ThirNode<'thir, 'src>>),
    Move(&'thir ThirNode<'thir, 'src>),
    Index {
        obj: &'thir ThirNode<'thir, 'src>,
        index: &'thir ThirNode<'thir, 'src>,
    },
    Slice {
        obj: &'thir ThirNode<'thir, 'src>,
        start: Option<&'thir ThirNode<'thir, 'src>>,
        end: Option<&'thir ThirNode<'thir, 'src>>,
        inclusive: bool,
    },
    Reference(&'thir ThirNode<'thir, 'src>),
    Dereference(&'thir ThirNode<'thir, 'src>),
    Unwrap(&'thir ThirNode<'thir, 'src>),
    ErrUnwrap(&'thir ThirNode<'thir, 'src>),
    Return(&'thir ThirNode<'thir, 'src>),
    Panic(&'thir ThirNode<'thir, 'src>),
    Match {
        value: &'thir ThirNode<'thir, 'src>,
        matches: Vec<(ThirMatchType<'thir, 'src>, &'thir ThirNode<'thir, 'src>)>,
    },
    Free(&'thir ThirNode<'thir, 'src>),
    Yield(&'thir ThirNode<'thir, 'src>),
    Continue,
    Break,
    Null,
}

#[derive(Debug, Clone)]
pub struct ThirType<'thir, 'src> {
    pub tytype: ThirTypeKind<'thir, 'src>,
    pub pos: CodePlace,
}

#[derive(PartialEq, Debug, Clone)]
pub enum ThirTypeKind<'thir, 'src> {
    Normal(&'src str),
    Generic {
        genericname: &'src str,
        generictype: Vec<&'thir ThirType<'thir, 'src>>,
    },
    Tuple(Vec<&'thir ThirType<'thir, 'src>>),
    Array {
        size: Option<&'thir ThirNode<'thir, 'src>>,
        arrtype: &'thir ThirType<'thir, 'src>,
    },
    Slice(&'thir ThirType<'thir, 'src>),
    Pointer(&'thir ThirType<'thir, 'src>),
    Module {
        modtype: &'thir ThirType<'thir, 'src>,
        modfield: &'src str,
    },
    Optional(&'thir ThirType<'thir, 'src>),
    FunctionPointer {
        returntype: &'thir ThirType<'thir, 'src>,
        parameters: Vec<&'thir ThirType<'thir, 'src>>,
    },
    GenericTypeNum {
        id: usize,
        limits: Vec<&'thir ThirType<'thir, 'src>>,
    },
    Unit,
    Never,
}

#[derive(PartialEq, Debug, Clone)]
pub enum ThirMatchType<'thir, 'src> {
    SingleMatch {
        matched: &'thir ThirNode<'thir, 'src>,
        pos: CodePlace,
    },
    MultipleMatch {
        matched: Vec<ThirMatchType<'thir, 'src>>,
        pos: CodePlace,
    },
    RangeMatch {
        begin: Option<&'thir ThirNode<'thir, 'src>>,
        end: Option<&'thir ThirNode<'thir, 'src>>,
        inclusive: bool,
        pos: CodePlace,
    },
    AnyMatch(CodePlace),
}

#[derive(PartialEq, Debug, Clone, Hash, Eq)]
pub enum HirToThirLoweringError<'src> {
    TypeMismatch {
        expected: String,
        found: String,
        secondarypos: CodePlace,
    },
    BinaryOperationOnUnsupportedTypes {
        lhs: String,
        rhs: String,
        secondarypos: CodePlace,
    },
    AssignmentOnUnsupportedTypes {
        lhs: String,
        rhs: String,
        secondarypos: CodePlace,
    },
    IncrementingOnUnsupportedTypes(String),
    DecrementingOnUnsupportedTypes(String),
    NotExistingFieldInitialization {
        structname: &'src str,
        field: &'src str,
        secondarypos: CodePlace,
    },
    InvalidNumberOfArguments {
        expected: usize,
        found: usize,
        secondarypos: CodePlace,
    },
    CallOfNoncallableType(String),
    UseOfStructAsValue(String),
    UseOfEnumAsValue(String),
    UseOfStatementAsValue,
    TypeAnnotationsRequired,
    ArraySizeMismatch {
        expected: String,
        found: usize,
        secondarypos: CodePlace,
    },
    NonSliceableTypeSliced(String),
    NonIndexableTypeIndexed(String),
    NonDeferenceableTypeDereferenced(String),
    PrimitiveTypeFieldAccessing(String),
    NotAllowedTypeFieldAccessing(String),
    NotExistingFieldAccess {
        structname: &'src str,
        field: &'src str,
        secondarypos: CodePlace,
    },
    OutOfBoundsInTuple {
        totalsize: usize,
        index: usize,
        secondarypos: CodePlace,
    },
    UnaryOperationOnUnsupportedType(String),
    EnumWithNonIntegerType,
    UnevaluatableArraySize,
    NeedMoreContext,
}

impl<'thir, 'src> ThirNode<'thir, 'src> {
    pub fn travel<F>(&self, fnc: &mut F)
    where
        F: FnMut(&Self),
    {
        fnc(self);

        match self {
            ThirNode::Expr { expr, .. } => match expr {
                ThirExpr::Number(_)
                | ThirExpr::FloatingPoint(_)
                | ThirExpr::StrLiteral(_)
                | ThirExpr::Boolean(_)
                | ThirExpr::CharLiteral(_)
                | ThirExpr::Variable(_)
                | ThirExpr::Continue
                | ThirExpr::Break
                | ThirExpr::Null => (),
                ThirExpr::Tuple(n) | ThirExpr::Block(n) | ThirExpr::Array(n) => {
                    for item in n {
                        item.travel(fnc);
                    }
                }
                ThirExpr::Assign { lhs, rhs }
                | ThirExpr::Binary {
                    left: lhs,
                    right: rhs,
                    ..
                }
                | ThirExpr::Index {
                    obj: lhs,
                    index: rhs,
                } => {
                    lhs.travel(fnc);
                    rhs.travel(fnc);
                }
                ThirExpr::Unary { expr, .. }
                | ThirExpr::New {
                    ty: Either::Right(expr),
                    ..
                }
                | ThirExpr::Member { obj: expr, .. } => {
                    expr.travel(fnc);
                }
                ThirExpr::If {
                    condition,
                    then,
                    elsebranch,
                } => {
                    condition.travel(fnc);
                    then.travel(fnc);
                    if let Some(e) = elsebranch {
                        e.travel(fnc);
                    }
                }
                ThirExpr::Call { func, args } | ThirExpr::GenericCall { func, args, .. } => {
                    func.travel(fnc);
                    for arg in args {
                        arg.travel(fnc);
                    }
                }
                ThirExpr::StructObj { fields, .. } => {
                    for field in fields {
                        field.1.travel(fnc);
                    }
                }
                ThirExpr::IncrementPrefix(n)
                | ThirExpr::IncrementPostfix(n)
                | ThirExpr::DecrementPrefix(n)
                | ThirExpr::DecrementPostfix(n)
                | ThirExpr::Move(n)
                | ThirExpr::Reference(n)
                | ThirExpr::Dereference(n)
                | ThirExpr::Unwrap(n)
                | ThirExpr::ErrUnwrap(n)
                | ThirExpr::Return(n)
                | ThirExpr::Panic(n)
                | ThirExpr::Free(n)
                | ThirExpr::Yield(n) => {
                    n.travel(fnc);
                }
                ThirExpr::Slice {
                    obj, start, end, ..
                } => {
                    obj.travel(fnc);
                    if let Some(s) = start {
                        s.travel(fnc);
                    }
                    if let Some(e) = end {
                        e.travel(fnc);
                    }
                }
                ThirExpr::Match { value, matches } => {
                    value.travel(fnc);
                    for matched in matches {
                        matched.1.travel(fnc);
                    }
                }
                ThirExpr::New { .. } => (),
            },
            ThirNode::Stmt { stmt, .. } => match stmt {
                ThirStmt::ExprStmt(n)
                | ThirStmt::Defer(n)
                | ThirStmt::FunctionDefinition { body: n, .. }
                | ThirStmt::Overload { block: n, .. } => n.travel(fnc),
                ThirStmt::Const { value, .. } | ThirStmt::Mut { value, .. } => {
                    if let Some(v) = value {
                        v.travel(fnc);
                    }
                }
                ThirStmt::While { cond, body } => {
                    cond.travel(fnc);
                    body.travel(fnc);
                }
                ThirStmt::Struct {
                    methods, overloads, ..
                }
                | ThirStmt::Enum {
                    methods, overloads, ..
                } => {
                    for method in methods {
                        method.travel(fnc);
                    }
                    for overload in overloads {
                        overload.travel(fnc);
                    }
                }
            },
        }
    }

    pub fn eval(&self) -> Option<f64> {
        match self {
            ThirNode::Expr { expr, .. } => match expr {
                ThirExpr::Number(n) => Some(*n as f64),
                ThirExpr::FloatingPoint(n) => Some(*n),
                ThirExpr::CharLiteral(n) => Some(*n as f64),
                ThirExpr::Binary { op, left, right } => match op.as_str() {
                    "+" => Some(left.eval()? + right.eval()?),
                    "-" => Some(left.eval()? - right.eval()?),
                    "*" => Some(left.eval()? * right.eval()?),
                    "/" => Some(left.eval()? / right.eval()?),
                    "%" => Some(left.eval()? % right.eval()?),
                    _ => None,
                },
                ThirExpr::Unary { op, expr } if op == "-" => Some(-expr.eval()?),
                _ => None,
            },
            _ => None,
        }
    }
}

impl<'thir, 'src> fmt::Display for ThirTypeKind<'thir, 'src> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ThirTypeKind::Normal(n) => write!(f, "{}", n)?,
            ThirTypeKind::Generic {
                genericname,
                generictype,
            } => {
                write!(f, "{}<", genericname)?;
                for (i, ty) in generictype.iter().enumerate() {
                    write!(f, "{}", ty)?;
                    if i + 1 != generictype.len() {
                        write!(f, ", ")?;
                    }
                }
                write!(f, ">")?;
            }
            ThirTypeKind::Tuple(n) => {
                write!(f, "(")?;
                for (i, ty) in n.iter().enumerate() {
                    write!(f, "{}", ty)?;
                    if i != n.len() - 1 {
                        write!(f, ", ")?;
                    }
                }
                write!(f, ")")?;
            }
            ThirTypeKind::Array { arrtype, .. } => write!(f, "[_]{}", arrtype)?,
            ThirTypeKind::Slice(n) => write!(f, "[:]{}", n)?,
            ThirTypeKind::Pointer(n) => write!(f, "{}*", n)?,
            ThirTypeKind::Module { modtype, modfield } => write!(f, "{}.{}", modtype, modfield)?,
            ThirTypeKind::Optional(n) => write!(f, "{}?", n)?,
            ThirTypeKind::FunctionPointer {
                returntype,
                parameters,
            } => {
                write!(f, "fn<{}(", returntype)?;
                for (i, param) in parameters.iter().enumerate() {
                    write!(f, "{}", param)?;
                    if i + 1 != parameters.len() {
                        write!(f, ", ")?;
                    }
                }
                write!(f, ")>")?;
            }
            ThirTypeKind::GenericTypeNum { limits, .. } => {
                write!(f, "generic _: ")?;
                for (i, limit) in limits.iter().enumerate() {
                    write!(f, "{}", limit)?;
                    if i + 1 != limits.len() {
                        write!(f, ", ")?;
                    }
                }
            }
            ThirTypeKind::Unit => write!(f, "()")?,
            ThirTypeKind::Never => write!(f, "never")?,
        }

        Ok(())
    }
}

impl<'thir, 'src> fmt::Display for ThirType<'thir, 'src> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{} at {}", self.tytype, self.pos)
    }
}

fn format_opt<'thir, 'src>(ty: &Option<&'thir ThirType<'thir, 'src>>) -> String {
    ty.map(|x| format!("{}", x)).unwrap_or_else(String::new)
}

fn lower_match<'thir, 'hir, 'sym, 'symhir, 'src>(
    arena: &'thir Arena<ThirNode<'thir, 'src>>,
    tyarena: &'thir Arena<ThirType<'thir, 'src>>,
    ty: &HirMatchType<'hir, 'src>,
    symtable: &'sym [Scope],
    definitions: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    scopes: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    thirdefinitions: &mut [Option<&'thir ThirNode<'thir, 'src>>],
    thirscopes: &mut [Option<&'thir ThirNode<'thir, 'src>>],
    alreadylowered: &mut Vec<(&'hir HirNode<'hir, 'src>, &'thir ThirNode<'thir, 'src>)>,
    expectedtype: Option<&'thir ThirType<'thir, 'src>>,
) -> Result<ThirMatchType<'thir, 'src>, Vec<(HirToThirLoweringError<'src>, CodePlace)>> {
    Ok(match ty {
        HirMatchType::SingleMatch { matched, pos } => ThirMatchType::SingleMatch {
            matched: lowerexpr(
                arena,
                tyarena,
                matched,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                expectedtype,
            )?,
            pos: *pos,
        },
        HirMatchType::MultipleMatch { matched, pos } => ThirMatchType::MultipleMatch {
            matched: {
                let mut errs: Vec<(HirToThirLoweringError<'src>, CodePlace)> = Vec::new();
                let mut lowered: Vec<ThirMatchType<'thir, 'src>> = Vec::new();

                for pattern in matched {
                    match lower_match(
                        arena,
                        tyarena,
                        pattern,
                        symtable,
                        definitions,
                        scopes,
                        thirdefinitions,
                        thirscopes,
                        alreadylowered,
                        expectedtype,
                    ) {
                        Ok(e) => lowered.push(e),
                        Err(e) => errs.extend(e),
                    }
                }

                if !errs.is_empty() {
                    return Err(errs);
                }

                lowered
            },
            pos: *pos,
        },
        HirMatchType::RangeMatch {
            begin,
            end,
            inclusive,
            pos,
        } => ThirMatchType::RangeMatch {
            begin: match begin {
                Some(s) => Some(lowerexpr(
                    arena,
                    tyarena,
                    s,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    expectedtype,
                )?),
                None => None,
            },
            end: match end {
                Some(s) => Some(lowerexpr(
                    arena,
                    tyarena,
                    s,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    expectedtype,
                )?),
                None => None,
            },
            inclusive: *inclusive,
            pos: *pos,
        },
        HirMatchType::AnyMatch(pos) => ThirMatchType::AnyMatch(*pos),
    })
}

fn get_type_name<'thir, 'src>(
    ty: &'thir ThirType<'thir, 'src>,
    field: &'src str,
) -> Result<Option<&'src str>, Vec<(HirToThirLoweringError<'src>, CodePlace)>> {
    Ok(match ty.tytype {
        ThirTypeKind::Normal(n) => Some(n),
        ThirTypeKind::Generic { genericname, .. } => Some(genericname),
        ThirTypeKind::Tuple(_) if field.chars().all(|x| x >= '0' && x <= '9') => None,
        ThirTypeKind::Slice(_) if field == "len" => None,
        ThirTypeKind::Pointer(n) => get_type_name(n, field)?,
        ThirTypeKind::Module { modfield, .. } if modfield == field => None,
        ThirTypeKind::Optional(_) if ["is_some", "is_none"].contains(&field) => None,
        _ => {
            return Err(vec![(
                HirToThirLoweringError::NotAllowedTypeFieldAccessing(format!("{}", ty)),
                ty.pos,
            )])
        }
    })
}

fn convert_to_type<'thir, 'src>(
    obj: &'thir ThirNode<'thir, 'src>,
    tyarena: &'thir Arena<ThirType<'thir, 'src>>,
) -> &'thir ThirType<'thir, 'src> {
    let (name, generics, pos) = match obj {
        ThirNode::Stmt {
            stmt: ThirStmt::Struct { name, generics, .. },
            pos,
        } => (name, generics, pos),
        _ => unreachable!(),
    };

    if generics.is_empty() {
        &*tyarena.alloc(ThirType {
            tytype: ThirTypeKind::Normal(name),
            pos: *pos,
        })
    } else {
        &*tyarena.alloc(ThirType {
            tytype: ThirTypeKind::Generic {
                genericname: name,
                generictype: generics
                    .iter()
                    .map(|x| {
                        &*tyarena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal(x.0),
                            pos: *pos,
                        })
                    })
                    .collect(),
            },
            pos: *pos,
        })
    }
}

fn is_comparison_operator(op: &str) -> bool {
    op == ">"
        || op == "<"
        || op == "!"
        || op == ">="
        || op == "<="
        || op == "=="
        || op == "!="
        || op == "&&"
        || op == "||"
}

fn lowersidetables<'thir, 'symhir, 'hir, 'src>(
    loweredhir: &'hir HirNode<'hir, 'src>,
    lowered: &'thir ThirNode<'thir, 'src>,
    definitions: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    scopes: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    thirdefinitions: &mut [Option<&'thir ThirNode<'thir, 'src>>],
    thirscopes: &mut [Option<&'thir ThirNode<'thir, 'src>>],
) {
    let mut i = 0;

    for definition in definitions {
        if let Some(def) = definition {
            if std::ptr::eq(*def, loweredhir) && thirdefinitions[i].is_none() {
                thirdefinitions[i] = Some(lowered);
            }
        }
        i += 1;
    }

    i = 0;
    for scope in scopes {
        if let Some(hirscope) = scope {
            if std::ptr::eq(*hirscope, loweredhir) && thirscopes[i].is_none() {
                thirscopes[i] = Some(lowered);
            }
        }
        i += 1;
    }
}

fn lowertype<'thir, 'hir, 'sym, 'symhir, 'src>(
    arena: &'thir Arena<ThirNode<'thir, 'src>>,
    tyarena: &'thir Arena<ThirType<'thir, 'src>>,
    hirtype: &HirType<'hir, 'src>,
    symtable: &'sym [Scope],
    definitions: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    scopes: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    thirdefinitions: &mut [Option<&'thir ThirNode<'thir, 'src>>],
    thirscopes: &mut [Option<&'thir ThirNode<'thir, 'src>>],
    alreadylowered: &mut Vec<(&'hir HirNode<'hir, 'src>, &'thir ThirNode<'thir, 'src>)>,
) -> Result<&'thir ThirType<'thir, 'src>, Vec<(HirToThirLoweringError<'src>, CodePlace)>> {
    let mut errs: Vec<(HirToThirLoweringError<'src>, CodePlace)> = Vec::new();

    let lowered = tyarena.alloc(match hirtype {
        HirType::Normal { name, pos } => ThirType {
            tytype: ThirTypeKind::Normal(name),
            pos: *pos,
        },
        HirType::Generic {
            genericname,
            generictype,
            pos,
        } => ThirType {
            tytype: ThirTypeKind::Generic {
                genericname: genericname,
                generictype: {
                    let mut generictypes: Vec<&'thir ThirType<'thir, 'src>> = Vec::new();
                    for ty in generictype {
                        match lowertype(
                            arena,
                            tyarena,
                            &ty,
                            symtable,
                            definitions,
                            scopes,
                            thirdefinitions,
                            thirscopes,
                            alreadylowered,
                        ) {
                            Ok(n) => generictypes.push(n),
                            Err(e) => errs.extend(e),
                        }
                    }
                    generictypes
                },
            },
            pos: *pos,
        },
        HirType::Tuple { ty, pos } => ThirType {
            tytype: ThirTypeKind::Tuple({
                let mut items: Vec<&'thir ThirType<'thir, 'src>> = Vec::new();
                for item in ty {
                    match lowertype(
                        arena,
                        tyarena,
                        &item,
                        symtable,
                        definitions,
                        scopes,
                        thirdefinitions,
                        thirscopes,
                        alreadylowered,
                    ) {
                        Ok(n) => items.push(n),
                        Err(e) => errs.extend(e),
                    }
                }

                items
            }),
            pos: *pos,
        },
        HirType::Array { size, arrtype, pos } => {
            let size_lowered = match size {
                Some(s) => match lowerexpr(
                    arena,
                    tyarena,
                    s,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    None,
                ) {
                    Ok(n) => Some(n),
                    Err(e) => {
                        errs.extend(e);
                        None
                    }
                },
                None => None,
            };

            if size_lowered.is_some_and(|x| x.eval().is_none()) {
                errs.push((HirToThirLoweringError::UnevaluatableArraySize, *pos));
            }

            let arrtype_lowered = match lowertype(
                arena,
                tyarena,
                &arrtype,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
            ) {
                Ok(n) => n,
                Err(e) => {
                    errs.extend(e);
                    return Err(errs);
                }
            };

            ThirType {
                tytype: ThirTypeKind::Array {
                    size: size_lowered,
                    arrtype: arrtype_lowered,
                },
                pos: *pos,
            }
        }
        HirType::Slice { slicetype, pos } => ThirType {
            tytype: ThirTypeKind::Slice(lowertype(
                arena,
                tyarena,
                &slicetype,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
            )?),
            pos: *pos,
        },
        HirType::Pointer { ty, pos } => ThirType {
            tytype: ThirTypeKind::Pointer(lowertype(
                arena,
                tyarena,
                &ty,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
            )?),
            pos: *pos,
        },
        HirType::Module {
            modtype,
            modfield,
            pos,
        } => ThirType {
            tytype: ThirTypeKind::Module {
                modtype: lowertype(
                    arena,
                    tyarena,
                    &modtype,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                )?,
                modfield: modfield,
            },
            pos: *pos,
        },
        HirType::Optional { ty, pos } => ThirType {
            tytype: ThirTypeKind::Optional(lowertype(
                arena,
                tyarena,
                &ty,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
            )?),
            pos: *pos,
        },
        HirType::FunctionPointer {
            returntype,
            parameters,
            pos,
        } => {
            let returntype_lowered = lowertype(
                arena,
                tyarena,
                returntype,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
            );

            if let Err(ref e) = returntype_lowered {
                errs.extend(e.iter().cloned())
            }

            let parameters_lowered = {
                let mut lowered_params = Vec::new();

                for param in parameters {
                    match lowertype(
                        arena,
                        tyarena,
                        param,
                        symtable,
                        definitions,
                        scopes,
                        thirdefinitions,
                        thirscopes,
                        alreadylowered,
                    ) {
                        Ok(n) => lowered_params.push(n),
                        Err(e) => errs.extend(e),
                    }
                }

                lowered_params
            };

            if errs.len() != 0 {
                return Err(errs);
            }

            ThirType {
                tytype: ThirTypeKind::FunctionPointer {
                    returntype: returntype_lowered.unwrap(),
                    parameters: parameters_lowered,
                },
                pos: *pos,
            }
        }
        HirType::Unit(pos) => ThirType {
            tytype: ThirTypeKind::Unit,
            pos: *pos,
        },
        HirType::Never(pos) => ThirType {
            tytype: ThirTypeKind::Never,
            pos: *pos,
        },
    });

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok(lowered)
    }
}

fn lowerexpr<'thir, 'hir, 'sym, 'symhir, 'src>(
    arena: &'thir Arena<ThirNode<'thir, 'src>>,
    tyarena: &'thir Arena<ThirType<'thir, 'src>>,
    hir: &'hir HirNode<'hir, 'src>,
    symtable: &'sym [Scope],
    definitions: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    scopes: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    thirdefinitions: &mut [Option<&'thir ThirNode<'thir, 'src>>],
    thirscopes: &mut [Option<&'thir ThirNode<'thir, 'src>>],
    alreadylowered: &mut Vec<(&'hir HirNode<'hir, 'src>, &'thir ThirNode<'thir, 'src>)>,
    expectedtype: Option<&'thir ThirType<'thir, 'src>>,
) -> Result<&'thir ThirNode<'thir, 'src>, Vec<(HirToThirLoweringError<'src>, CodePlace)>> {
    let mut errs: Vec<(HirToThirLoweringError<'src>, CodePlace)> = Vec::new();
    let (hirexpr, pos) = match hir {
        HirNode::Expr { expr, pos } => (expr, pos),
        _ => unreachable!(),
    };

    let (loweredexpr, ty) = match hirexpr {
        HirExpr::Number(n) => {
            let ty = expecttype!(
                expectedtype,
                tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("i32"),
                    pos: *pos,
                }),
                tyarena,
                errs,
                *pos
            );

            (ThirExpr::Number(*n), ty)
        }
        HirExpr::FloatingPoint(n) => {
            let ty = expecttype!(
                expectedtype,
                tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("f64"),
                    pos: *pos,
                }),
                tyarena,
                errs,
                *pos
            );

            (ThirExpr::FloatingPoint(*n), ty)
        }
        HirExpr::StrLiteral(n) => {
            let ty = expecttype!(
                expectedtype,
                tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("string"),
                    pos: *pos,
                }),
                tyarena,
                errs,
                *pos
            );

            (ThirExpr::StrLiteral(n.clone()), ty)
        }
        HirExpr::Boolean(n) => {
            let ty = expecttype!(
                expectedtype,
                tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("bool"),
                    pos: *pos,
                }),
                tyarena,
                errs,
                *pos
            );

            (ThirExpr::Boolean(*n), ty)
        }
        HirExpr::CharLiteral(n) => {
            let ty = expecttype!(
                expectedtype,
                tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("char"),
                    pos: *pos,
                }),
                tyarena,
                errs,
                *pos
            );

            (ThirExpr::CharLiteral(*n), ty)
        }
        HirExpr::Variable(n) => {
            let foundtype = {
                let mut symname: &str = "";
                let node = match thirdefinitions[*n] {
                    Some(n) => Some(n),
                    _ => {
                        let mut is_parameter = false;
                        for scope in symtable {
                            for symbol in &scope.symbols {
                                if symbol.id == *n && symbol.kind == SymbolKind::Parameter {
                                    symname = &symbol.name;
                                    is_parameter = true;
                                    break;
                                }
                            }
                        }

                        if is_parameter {
                            None
                        } else {
                            match lowerstmt(
                                arena,
                                tyarena,
                                definitions[*n].unwrap(),
                                symtable,
                                definitions,
                                scopes,
                                thirdefinitions,
                                thirscopes,
                                alreadylowered,
                            ) {
                                Ok(lowered) => {
                                    alreadylowered.push((definitions[*n].unwrap(), lowered));

                                    Some(lowered)
                                }
                                Err(e) => {
                                    errs.extend(e.iter().cloned());
                                    None
                                }
                            }
                        }
                    }
                };

                (match node {
                    Some(ThirNode::Stmt {
                        stmt: ThirStmt::Const { vartype, .. } | ThirStmt::Mut { vartype, .. },
                        ..
                    }) => Some(*vartype),
                    Some(ThirNode::Stmt {
                        stmt:
                            ThirStmt::FunctionDefinition {
                                arguments,
                                returntype,
                                ..
                            },
                        pos: position,
                    }) => Some(&*tyarena.alloc(ThirType {
                        tytype: ThirTypeKind::FunctionPointer {
                            returntype: returntype,
                            parameters: arguments.iter().map(|x| x.1).collect(),
                        },
                        pos: *position,
                    })),
                    Some(ThirNode::Stmt {
                        stmt: ThirStmt::Struct { name, .. },
                        pos: position,
                    }) => {
                        errs.push((
                            HirToThirLoweringError::UseOfStructAsValue(name.to_string()),
                            *position,
                        ));
                        None
                    }
                    None => {
                        let (arguments, generics) = match definitions[*n] {
                            Some(HirNode::Stmt {
                                stmt:
                                    HirStmt::FunctionDefinition {
                                        arguments,
                                        generics,
                                        ..
                                    },
                                ..
                            }) => (
                                &arguments
                                    .iter()
                                    .map(|x| ((*x).0, &((*x).1)))
                                    .collect::<Vec<(&str, &'hir HirType<'hir, 'src>)>>(),
                                &generics.iter().map(|x| ((*x).0, &((*x).1))).collect::<Vec<(
                                    &str,
                                    &Vec<HirType<'hir, 'src>>,
                                )>>(
                                ),
                            ),
                            Some(HirNode::Stmt {
                                stmt: HirStmt::Overload { selfarg, other, .. },
                                ..
                            }) => (
                                match other {
                                    Some(o) => &vec![("self", selfarg), (o.0, &o.1)],
                                    None => &vec![("self", selfarg)],
                                },
                                &Vec::new(),
                            ),
                            _ => unreachable!(),
                        };
                        let mut ty: Option<&'thir ThirType<'thir, 'src>> = None;
                        for arg in arguments {
                            if arg.0 == symname {
                                let arg_ty_lowered = match lowertype(
                                    arena,
                                    tyarena,
                                    &arg.1,
                                    symtable,
                                    definitions,
                                    scopes,
                                    thirdefinitions,
                                    thirscopes,
                                    alreadylowered,
                                ) {
                                    Ok(n) => n,
                                    Err(e) => {
                                        errs.extend(e);
                                        continue;
                                    }
                                };
                                let mut j = 0;
                                let argtyname = match arg_ty_lowered.tytype {
                                    ThirTypeKind::Normal(n) => n,
                                    _ => continue,
                                };
                                'genericloop: for generic in generics {
                                    if generic.0 == argtyname {
                                        let mut generics_lowered = Vec::new();
                                        for i in generic.1 {
                                            match lowertype(
                                                arena,
                                                tyarena,
                                                &i,
                                                symtable,
                                                definitions,
                                                scopes,
                                                thirdefinitions,
                                                thirscopes,
                                                alreadylowered,
                                            ) {
                                                Ok(n) => generics_lowered.push(n),
                                                Err(e) => {
                                                    errs.extend(e);
                                                    continue 'genericloop;
                                                }
                                            }
                                        }

                                        ty = Some(&*tyarena.alloc(ThirType {
                                            tytype: ThirTypeKind::GenericTypeNum {
                                                id: j,
                                                limits: generics_lowered,
                                            },
                                            pos: *pos,
                                        }));
                                        j += 1;
                                    }
                                }

                                if ty.is_none() {
                                    ty = Some(arg_ty_lowered);
                                }
                            }
                        }

                        ty
                    }
                    _ => {
                        errs.push((HirToThirLoweringError::UseOfStatementAsValue, *pos));
                        None
                    }
                })
                .unwrap_or_else(|| {
                    &*tyarena.alloc(ThirType {
                        tytype: ThirTypeKind::Unit,
                        pos: *pos,
                    })
                })
            };
            let ty = expecttype!(expectedtype, foundtype, tyarena, errs, *pos);

            (ThirExpr::Variable(*n), ty)
        }
        HirExpr::Tuple(items) => {
            let mut lowered_items: Vec<&'thir ThirNode<'thir, 'src>> = Vec::new();
            let mut expectedtuple: Option<&[&'thir ThirType<'thir, 'src>]> = None;
            let mut expect_unit: bool = false;

            if let Some(e) = expectedtype {
                match &(e.tytype) {
                    ThirTypeKind::Tuple(n) => expectedtuple = Some(&n),
                    ThirTypeKind::Unit => expect_unit = true,
                    _ => {
                        errs.push((
                            HirToThirLoweringError::TypeMismatch {
                                expected: format!("{}", e),
                                found: "tuple".to_string(),
                                secondarypos: e.pos,
                            },
                            *pos,
                        ));
                    }
                }
            }

            for (i, item) in items.iter().enumerate() {
                match lowerexpr(
                    arena,
                    tyarena,
                    item,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    expectedtuple.map(|x| x[i]),
                ) {
                    Ok(n) => lowered_items.push(n),
                    Err(e) => errs.extend(e.iter().cloned()),
                }
            }

            let mut elementtys: Vec<&'thir ThirType<'thir, 'src>> = Vec::new();

            for element in &lowered_items {
                elementtys.push(match element {
                    ThirNode::Expr { ty, .. } => ty,
                    _ => unreachable!(),
                });
            }

            if (expect_unit && lowered_items.len() != 0 && expectedtuple.is_some())
                || (!expect_unit && lowered_items.len() == 0 && expectedtuple.is_some())
                || (match expectedtuple {
                    Some(s) => s.len() != lowered_items.len(),
                    None => false,
                })
            {
                errs.push((
                    HirToThirLoweringError::TypeMismatch {
                        expected: format!(
                            "tuple with size {}",
                            match expectedtuple {
                                Some(s) => s.len(),
                                None => 0,
                            }
                        ),
                        found: format!("tuple with size {}", lowered_items.len()),
                        secondarypos: expectedtuple
                            .map(|x| x[0].pos)
                            .unwrap_or_else(|| expectedtuple.unwrap()[0].pos),
                    },
                    *pos,
                ));
            }

            (
                ThirExpr::Tuple(lowered_items),
                if elementtys.len() != 0 {
                    &*tyarena.alloc(ThirType {
                        tytype: ThirTypeKind::Tuple(elementtys),
                        pos: *pos,
                    })
                } else {
                    &*tyarena.alloc(ThirType {
                        tytype: ThirTypeKind::Unit,
                        pos: *pos,
                    })
                },
            )
        }
        HirExpr::Assign { lhs, rhs } => {
            let ty = &*tyarena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: *pos,
            });
            _ = expecttype!(expectedtype, ty, tyarena, errs, *pos);

            let lhs_lowered = lowerexpr(
                arena,
                tyarena,
                lhs,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            );

            let rhs_lowered = lowerexpr(
                arena,
                tyarena,
                rhs,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            );

            match lhs_lowered {
                Ok(_) => (),
                Err(ref e) => errs.extend(e.iter().cloned()),
            }

            match rhs_lowered {
                Ok(_) => (),
                Err(ref e) => errs.extend(e.iter().cloned()),
            }

            if let (Ok(lhs_thir), Ok(rhs_thir)) = (lhs_lowered, rhs_lowered) {
                let lhs_ty = match lhs_thir {
                    ThirNode::Expr { ty, .. } => ty,
                    _ => unreachable!(),
                };

                let rhs_ty = match rhs_thir {
                    ThirNode::Expr { ty, .. } => ty,
                    _ => unreachable!(),
                };

                if !rhs_ty.coerces_with(lhs_ty) {
                    errs.push((
                        HirToThirLoweringError::AssignmentOnUnsupportedTypes {
                            lhs: format!("{}", lhs_ty),
                            rhs: format!("{}", rhs_ty),
                            secondarypos: rhs_ty.pos,
                        },
                        *pos,
                    ));
                }

                (
                    ThirExpr::Assign {
                        lhs: lhs_thir,
                        rhs: rhs_thir,
                    },
                    ty,
                )
            } else {
                (ThirExpr::Null, ty)
            }
        }
        HirExpr::Binary { op, left, right } => {
            let is_comparison_op = is_comparison_operator(&op);
            let lhs = lowerexpr(
                arena,
                tyarena,
                left,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                if !is_comparison_op {
                    expectedtype
                } else {
                    None
                },
            )
            .inspect_err(|x| errs.extend(x.iter().cloned()))
            .ok();
            let rhs = lowerexpr(
                arena,
                tyarena,
                right,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                if !is_comparison_op {
                    expectedtype
                } else {
                    None
                },
            )
            .inspect_err(|x| errs.extend(x.iter().cloned()))
            .ok();

            let lhsty = match lhs {
                Some(ThirNode::Expr { ty, .. }) => Some(ty),
                None => None,
                _ => unreachable!(),
            };

            let rhsty = match rhs {
                Some(ThirNode::Expr { ty, .. }) => Some(ty),
                None => None,
                _ => unreachable!(),
            };

            if let (Some(lty), Some(rty)) = (lhsty, rhsty) {
                if !lty.coerces_with(rty) && !rty.coerces_with(lty) {
                    errs.push((
                        HirToThirLoweringError::BinaryOperationOnUnsupportedTypes {
                            lhs: format!("{}", lty),
                            rhs: format!("{}", rty),
                            secondarypos: rty.pos,
                        },
                        *pos,
                    ));
                }
            }

            if errs.len() != 0 {
                return Err(errs);
            }

            let lhsty = lhsty.unwrap();
            let rhsty = rhsty.unwrap();

            let ty = if expectedtype.is_some() {
                expectedtype.unwrap()
            } else if is_comparison_op {
                &*tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("bool"),
                    pos: *pos,
                })
            } else if lhsty.coerces_with(rhsty) {
                lhsty
            } else {
                rhsty
            };

            (
                ThirExpr::Binary {
                    op: op.clone(),
                    left: lhs.unwrap(),
                    right: rhs.unwrap(),
                },
                ty,
            )
        }
        HirExpr::Unary { op, expr } => match op.as_str() {
            "&" => {
                let expr_lowered = lowerexpr(
                    arena,
                    tyarena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    None,
                )?;
                let expr_ty = match expr_lowered {
                    ThirNode::Expr { ty, .. } => ty,
                    _ => unreachable!(),
                };

                let ty = expecttype!(
                    expectedtype,
                    &*tyarena.alloc(ThirType {
                        tytype: ThirTypeKind::Pointer(expr_ty),
                        pos: *pos,
                    }),
                    tyarena,
                    errs,
                    *pos
                );

                (ThirExpr::Reference(expr_lowered), ty)
            }
            "!" | "?" => {
                let expr_lowered = lowerexpr(
                    arena,
                    tyarena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    None,
                )
                .inspect_err(|x| errs.extend(x.iter().cloned()))
                .ok();
                let expr_ty = match expr_lowered {
                    Some(ThirNode::Expr { ty, .. }) => Some(ty),
                    None => None,
                    _ => unreachable!(),
                };
                let is_err = op == "?";

                let ty = expecttype!(
                    expectedtype,
                    match &expr_ty.as_ref().unwrap().tytype {
                        ThirTypeKind::Optional(n) if !is_err => n,
                        ThirTypeKind::Generic {
                            genericname,
                            generictype,
                        } if *genericname == "result" =>
                            match generictype.get(if is_err { 1 } else { 0 }) {
                                Some(n) => n,
                                None => {
                                    errs.push((
                                        HirToThirLoweringError::UnaryOperationOnUnsupportedType(
                                            format_opt(&expr_ty.map(|x| *x)),
                                        ),
                                        *pos,
                                    ));
                                    return Err(errs);
                                }
                            },
                        _ => {
                            errs.push((
                                HirToThirLoweringError::UnaryOperationOnUnsupportedType(
                                    format_opt(&expr_ty.map(|x| *x)),
                                ),
                                *pos,
                            ));
                            return Err(errs);
                        }
                    },
                    tyarena,
                    errs,
                    *pos
                );

                if errs.len() != 0 {
                    return Err(errs);
                }

                (
                    if is_err {
                        ThirExpr::ErrUnwrap(expr_lowered.unwrap())
                    } else {
                        ThirExpr::Unwrap(expr_lowered.unwrap())
                    },
                    ty,
                )
            }
            _ => {
                let lowered = lowerexpr(
                    arena,
                    tyarena,
                    expr,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    expectedtype,
                )?;

                let lowered_ty = match lowered {
                    ThirNode::Expr { ty, .. } => ty,
                    _ => unreachable!(),
                };

                let is_comparison_op = is_comparison_operator(&op);
                let compare_ty = tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("bool"),
                    pos: *pos,
                });

                _ = expecttype!(
                    expectedtype,
                    if is_comparison_op {
                        &*compare_ty
                    } else {
                        lowered_ty
                    },
                    tyarena,
                    errs,
                    *pos
                );

                let ty = if is_comparison_op {
                    compare_ty
                } else if expectedtype.is_some() {
                    expectedtype.unwrap()
                } else {
                    lowered_ty
                };

                (
                    ThirExpr::Unary {
                        op: op.clone(),
                        expr: lowered,
                    },
                    ty,
                )
            }
        },
        HirExpr::If {
            condition,
            then,
            elsebranch,
        } => {
            let condition_lowered = lowerexpr(
                arena,
                tyarena,
                condition,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                Some(tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("bool"),
                    pos: *pos,
                })),
            )
            .inspect_err(|x| errs.extend(x.iter().cloned()))
            .ok();
            let condition_ty = match condition_lowered {
                Some(ThirNode::Expr { ty, .. }) => Some(ty),
                None => None,
                _ => unreachable!(),
            };

            if !condition_ty.map_or(true, |x| {
                x.coerces_with(&ThirType {
                    tytype: ThirTypeKind::Normal("bool"),
                    pos: *pos,
                })
            }) {
                errs.push((
                    HirToThirLoweringError::TypeMismatch {
                        expected: "bool".to_string(),
                        found: format_opt(&condition_ty.map(|x| *x)),
                        secondarypos: condition_ty.unwrap().pos,
                    },
                    *pos,
                ));
            }
            let then_lowered = lowerexpr(
                arena,
                tyarena,
                then,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                expectedtype,
            )
            .inspect_err(|x| errs.extend(x.iter().cloned()))
            .ok();
            let then_ty = match then_lowered {
                Some(ThirNode::Expr { ty, .. }) => Some(ty),
                None => None,
                _ => unreachable!(),
            };

            let elsebranch_lowered = if let Some(e) = elsebranch {
                match lowerexpr(
                    arena,
                    tyarena,
                    e,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    expectedtype,
                ) {
                    Ok(n) => {
                        let elsebranch_lowered = n;
                        let elsebranch_ty = match elsebranch_lowered {
                            ThirNode::Expr { ty, .. } => ty,
                            _ => unreachable!(),
                        };

                        _ = expecttype!(expectedtype, elsebranch_ty, tyarena, errs, *pos);

                        Some(elsebranch_lowered)
                    }
                    Err(e) => {
                        errs.extend(e);
                        None
                    }
                }
            } else {
                None
            };

            if errs.len() != 0 {
                return Err(errs);
            }

            _ = expecttype!(expectedtype, then_ty.unwrap(), tyarena, errs, *pos);

            (
                ThirExpr::If {
                    condition: condition_lowered.unwrap(),
                    then: then_lowered.unwrap(),
                    elsebranch: elsebranch_lowered,
                },
                *then_ty.unwrap(),
            )
        }
        HirExpr::Block(stmts) => {
            let mut lowered_stmts: Vec<&'thir ThirNode<'thir, 'src>> = Vec::new();
            let mut ty_set = false;
            let mut ty: Option<&'thir ThirType<'thir, 'src>> = None;

            for stmt in stmts {
                let lowered_stmt = match lowerstmt(
                    arena,
                    tyarena,
                    stmt,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                ) {
                    Ok(n) => n,
                    Err(e) => {
                        errs.extend(e.iter().cloned());
                        continue;
                    }
                };

                if expectedtype.is_some() {
                    lowered_stmt.travel(&mut |n| match n {
                        ThirNode::Stmt {
                            stmt:
                                ThirStmt::ExprStmt(ThirNode::Expr {
                                    expr: ThirExpr::Yield(yield_val),
                                    pos: yieldpos,
                                    ..
                                }),
                            ..
                        } => {
                            ty = match yield_val {
                                ThirNode::Expr { ty, .. } => Some(*ty),
                                _ => unreachable!(),
                            };
                            ty_set = true;

                            if !ty.unwrap().coerces_with(expectedtype.unwrap()) {
                                errs.push((
                                    HirToThirLoweringError::TypeMismatch {
                                        expected: format_opt(&expectedtype),
                                        found: format_opt(&ty),
                                        secondarypos: expectedtype.unwrap().pos,
                                    },
                                    *yieldpos,
                                ));
                            }

                            ty = expectedtype;
                        }
                        _ => (),
                    });
                }

                lowered_stmts.push(lowered_stmt);

                if ty_set {
                    break;
                }
            }

            if !ty_set {
                ty = Some(tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Unit,
                    pos: *pos,
                }));
            }

            (ThirExpr::Block(lowered_stmts), ty.unwrap())
        }
        HirExpr::Call { func, args } => {
            let fnc_lowered = lowerexpr(
                arena,
                tyarena,
                func,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            )?;
            let fnc = {
                let fnc_lowered_ty = match fnc_lowered {
                    ThirNode::Expr { ty, .. } => ty,
                    _ => unreachable!(),
                };
                let index = match fnc_lowered {
                    ThirNode::Expr {
                        expr: ThirExpr::Variable(n),
                        ..
                    } => n,
                    _ => {
                        return Err(vec![(
                            HirToThirLoweringError::CallOfNoncallableType(format!(
                                "{}",
                                fnc_lowered_ty
                            )),
                            *pos,
                        )])
                    }
                };
                let def = match fnc_lowered {
                    ThirNode::Expr {
                        expr: ThirExpr::Variable(n),
                        ..
                    } => Some(thirdefinitions[*n]),
                    _ => None,
                };
                let lowered = match def {
                    Some(Some(d)) => d,
                    _ => {
                        let lowered = lowerstmt(
                            arena,
                            tyarena,
                            definitions[*index].unwrap(),
                            symtable,
                            definitions,
                            scopes,
                            thirdefinitions,
                            thirscopes,
                            alreadylowered,
                        )?;

                        alreadylowered.push((definitions[*index].unwrap(), lowered));

                        lowered
                    }
                };

                match lowered {
                    ThirNode::Stmt {
                        stmt: ThirStmt::FunctionDefinition { .. },
                        ..
                    } => lowered,
                    _ => {
                        return Err(vec![(
                            HirToThirLoweringError::CallOfNoncallableType(format!(
                                "{}",
                                fnc_lowered_ty
                            )),
                            *pos,
                        )])
                    }
                }
            };

            let (fncparameters, fncgenerics, fncpos) = match fnc {
                ThirNode::Stmt {
                    stmt:
                        ThirStmt::FunctionDefinition {
                            arguments,
                            generics,
                            ..
                        },
                    pos,
                } => (arguments, generics, pos),
                _ => unreachable!(),
            };
            let mut args_lowered = Vec::new();

            if fncparameters.len() != args.len() {
                return Err(vec![(
                    HirToThirLoweringError::InvalidNumberOfArguments {
                        expected: fncparameters.len(),
                        found: args.len(),
                        secondarypos: *fncpos,
                    },
                    *pos,
                )]);
            }

            let mut generics_lowered: Vec<&'thir ThirType<'thir, 'src>> = Vec::new();

            for (i, arg) in args.iter().enumerate() {
                let arglowered = match lowerexpr(
                    arena,
                    tyarena,
                    arg,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    None,
                ) {
                    Ok(n) => n,
                    Err(e) => {
                        errs.extend(e);
                        continue;
                    }
                };
                let argty = match arglowered {
                    ThirNode::Expr { ty, .. } => ty,
                    _ => unreachable!(),
                };

                let paramty = fncparameters[i].1;

                match paramty.tytype {
                    ThirTypeKind::Normal(s) if fncgenerics.iter().map(|x| x.0).any(|x| x == s) => {
                        let generictys =
                            &(fncgenerics.iter().find(|x| x.0 == s).as_ref().unwrap().1);
                        if !generictys.is_empty() {
                            let mut coercion_happens = false;

                            for ty in generictys {
                                if paramty.coerces_with(ty) {
                                    coercion_happens = true;
                                    break;
                                }
                            }

                            if !coercion_happens {
                                errs.push((
                                    {
                                        let (expected, expectedpos) = {
                                            let mut errmsg = String::new();

                                            for (ty_i, ty) in generictys.iter().enumerate() {
                                                write!(errmsg, "{}", ty).unwrap();
                                                if ty_i != generictys.len() - 1 {
                                                    errmsg.push_str(", ");
                                                }
                                            }

                                            (errmsg, generictys[0].pos)
                                        };
                                        HirToThirLoweringError::TypeMismatch {
                                            expected: format!("one of {}", expected),
                                            found: format!("{}", argty),
                                            secondarypos: expectedpos,
                                        }
                                    },
                                    *pos,
                                ));
                            }
                        }

                        generics_lowered.push(argty);
                    }
                    _ if !argty.coerces_with(fncparameters[i].1) => {
                        errs.push((
                            HirToThirLoweringError::TypeMismatch {
                                expected: format!("{}", paramty),
                                found: format!("{}", argty),
                                secondarypos: paramty.pos,
                            },
                            *pos,
                        ));
                    }
                    _ => (),
                }

                args_lowered.push(arglowered);
            }

            let finalthir = if fncgenerics.is_empty() {
                ThirExpr::Call {
                    func: fnc_lowered,
                    args: args_lowered,
                }
            } else {
                ThirExpr::GenericCall {
                    func: fnc_lowered,
                    args: args_lowered,
                    generics: generics_lowered,
                }
            };

            (
                finalthir,
                expecttype!(
                    expectedtype,
                    match fnc {
                        ThirNode::Stmt {
                            stmt: ThirStmt::FunctionDefinition { returntype, .. },
                            ..
                        } => returntype,
                        _ => unreachable!(),
                    },
                    tyarena,
                    errs,
                    *pos
                ),
            )
        }
        HirExpr::New { islocal, ty } => {
            let loweredty = match ty {
                Either::Left(s) => Either::Left(lowertype(
                    arena,
                    tyarena,
                    s,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                )?),
                Either::Right(s) => Either::Right(lowerexpr(
                    arena,
                    tyarena,
                    s,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    None,
                )?),
            };
            let ty_lowered = match loweredty {
                Either::Left(s) => s,
                Either::Right(ThirNode::Expr { ty, .. }) => ty,
                _ => unreachable!(),
            };
            let allocatedty = &*tyarena.alloc(ThirType {
                tytype: ThirTypeKind::Pointer(ty_lowered),
                pos: *pos,
            });

            let final_ty = expecttype!(expectedtype, allocatedty, tyarena, errs, *pos);

            (
                ThirExpr::New {
                    islocal: *islocal,
                    ty: loweredty,
                },
                final_ty,
            )
        }
        HirExpr::StructObj { structobj, fields } => {
            let structobj_resolved = {
                let def = thirdefinitions[*structobj];

                match def {
                    Some(d) => d,
                    None => {
                        let lowered = lowerstmt(
                            arena,
                            tyarena,
                            definitions[*structobj].unwrap(),
                            symtable,
                            definitions,
                            scopes,
                            thirdefinitions,
                            thirscopes,
                            alreadylowered,
                        )?;

                        alreadylowered.push((definitions[*structobj].unwrap(), lowered));

                        lowered
                    }
                }
            };

            let ty = expecttype!(
                expectedtype,
                convert_to_type(structobj_resolved, tyarena),
                tyarena,
                errs,
                *pos
            );
            let (structfields, structname, structgenerics) = match structobj_resolved {
                ThirNode::Stmt {
                    stmt:
                        ThirStmt::Struct {
                            name,
                            fields,
                            generics,
                            ..
                        },
                    ..
                } => (fields, name, generics),
                _ => unreachable!(),
            };
            let mut lowered_fields = Vec::new();
            let mut generictypenum: Option<usize> = None;

            for field in fields {
                if !structfields.iter().any(|x| x.0 == field.0) {
                    errs.push((
                        HirToThirLoweringError::NotExistingFieldInitialization {
                            structname: structname,
                            field: field.0,
                            secondarypos: *pos,
                        },
                        *pos,
                    ));
                    continue;
                }
                let structfieldtype = structfields.iter().find(|x| x.0 == field.0).unwrap().1;

                let field_lowered = {
                    if structgenerics.iter().any(|x| {
                        x.0 == match structfieldtype.tytype {
                            ThirTypeKind::Normal(s) => s,
                            _ => "",
                        }
                    }) {
                        match lowerexpr(
                            arena,
                            tyarena,
                            field.1,
                            symtable,
                            definitions,
                            scopes,
                            thirdefinitions,
                            thirscopes,
                            alreadylowered,
                            None,
                        ) {
                            Ok(n) => n,
                            Err(e) => {
                                errs.extend(e.iter().cloned());
                                return Err(errs);
                            }
                        }
                    } else {
                        match lowerexpr(
                            arena,
                            tyarena,
                            field.1,
                            symtable,
                            definitions,
                            scopes,
                            thirdefinitions,
                            thirscopes,
                            alreadylowered,
                            Some(structfieldtype),
                        ) {
                            Ok(n) => n,
                            Err(e) => {
                                errs.extend(e.iter().cloned());
                                return Err(errs);
                            }
                        }
                    }
                };
                let lowered_type = match field_lowered {
                    ThirNode::Expr { ty, .. } => ty,
                    _ => unreachable!(),
                };

                match structgenerics.iter().find(|x| {
                    x.0 == match structfieldtype.tytype {
                        ThirTypeKind::Normal(s) => s,
                        _ => "",
                    }
                }) {
                    Some(s) => {
                        let mut coercion_happened = false;
                        for (i, ty) in s.1.iter().enumerate() {
                            if ty.coerces_with(lowered_type) {
                                coercion_happened = true;
                                generictypenum = Some(i);
                                break;
                            }
                        }

                        if s.1.is_empty() {
                            coercion_happened = true;
                        }

                        if !coercion_happened {
                            errs.push((
                                HirToThirLoweringError::TypeMismatch {
                                    expected: format!("{}", structfieldtype),
                                    found: format!("{}", lowered_type),
                                    secondarypos: structfieldtype.pos,
                                },
                                *pos,
                            ));
                        }
                    }
                    _ if !structfieldtype.coerces_with(lowered_type) => {
                        errs.push((
                            HirToThirLoweringError::TypeMismatch {
                                expected: format!("{}", structfieldtype),
                                found: format!("{}", lowered_type),
                                secondarypos: structfieldtype.pos,
                            },
                            *pos,
                        ));
                    }
                    _ => (),
                }

                lowered_fields.push((field.0, field_lowered, generictypenum));
            }

            (
                ThirExpr::StructObj {
                    structobj: *structobj,
                    fields: lowered_fields,
                },
                ty,
            )
        }
        HirExpr::Member {
            obj,
            field,
            dereferencing,
        } => {
            let obj_lowered = lowerexpr(
                arena,
                tyarena,
                obj,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            )?;

            let obj_ty = match obj_lowered {
                ThirNode::Expr { ty, .. } => ty,
                _ => unreachable!(),
            };

            match obj_ty.tytype {
                ThirTypeKind::Pointer(_) => (),
                _ if *dereferencing => {
                    errs.push((
                        HirToThirLoweringError::NonDeferenceableTypeDereferenced(format!(
                            "{}",
                            obj_ty
                        )),
                        *pos,
                    ));
                }
                _ => (),
            }

            let obj_name = get_type_name(obj_ty, *field)
                .inspect_err(|x| errs.extend(x.iter().cloned()))
                .unwrap_or(None);

            if obj_ty.is_primitive() {
                errs.push((
                    HirToThirLoweringError::PrimitiveTypeFieldAccessing(format!("{}", obj_ty)),
                    *pos,
                ));
            }

            let ty = match obj_name {
                Some(obj_n) => {
                    let index = {
                        let Some(s) = thirdefinitions.iter().position(|x| match x.unwrap() {
                            ThirNode::Stmt {
                                stmt: ThirStmt::Struct { name, .. },
                                ..
                            }
                            | ThirNode::Stmt {
                                stmt: ThirStmt::Enum { enumname: name, .. },
                                ..
                            } if *name == obj_n => true,
                            _ => false,
                        }) else {
                            errs.push((
                                HirToThirLoweringError::NotAllowedTypeFieldAccessing(format!(
                                    "{}",
                                    obj_ty
                                )),
                                *pos,
                            ));
                            return Err(errs);
                        };

                        s
                    };
                    let obj_type = match thirdefinitions[index] {
                        Some(n) => n,
                        _ => {
                            let lowered = match lowerstmt(
                                arena,
                                tyarena,
                                definitions[index].unwrap(),
                                symtable,
                                definitions,
                                scopes,
                                thirdefinitions,
                                thirscopes,
                                alreadylowered,
                            ) {
                                Ok(n) => n,
                                Err(e) => {
                                    errs.extend(e.iter().cloned());
                                    return Err(errs);
                                }
                            };

                            alreadylowered.push((definitions[index].unwrap(), lowered));

                            lowered
                        }
                    };

                    match obj_type {
                        ThirNode::Stmt {
                            stmt: ThirStmt::Struct { name, fields, .. },
                            pos: structpos,
                        } => {
                            let found_ty = 'tyloop: {
                                for field_org in fields {
                                    if field_org.0 == *field {
                                        break 'tyloop field_org.1;
                                    }
                                }

                                errs.push((
                                    HirToThirLoweringError::NotExistingFieldAccess {
                                        structname: name,
                                        field: field,
                                        secondarypos: *structpos,
                                    },
                                    *pos,
                                ));
                                return Err(errs);
                            };

                            expecttype!(expectedtype, found_ty, tyarena, errs, *pos)
                        }
                        ThirNode::Stmt {
                            stmt: ThirStmt::Enum { enumtype, .. },
                            ..
                        } => {
                            expecttype!(expectedtype, enumtype, tyarena, errs, *pos)
                        }
                        _ => unreachable!(),
                    }
                }
                None => {
                    let foundtype = match &obj_ty.tytype {
                        ThirTypeKind::Tuple(n) => {
                            let index = field.parse::<usize>().unwrap();
                            if index >= n.len() {
                                errs.push((
                                    HirToThirLoweringError::OutOfBoundsInTuple {
                                        totalsize: n.len(),
                                        index: index,
                                        secondarypos: obj_ty.pos,
                                    },
                                    *pos,
                                ));
                            }

                            n[index]
                        }
                        ThirTypeKind::Slice(_) => &*tyarena.alloc(ThirType {
                            tytype: ThirTypeKind::Slice(&*tyarena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("usize"),
                                pos: *pos,
                            })),
                            pos: *pos,
                        }),
                        ThirTypeKind::Optional(_) | ThirTypeKind::Module { .. } => {
                            &*tyarena.alloc(ThirType {
                                // TODO: Change modules
                                tytype: ThirTypeKind::Slice(&*tyarena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("bool"),
                                    pos: *pos,
                                })),
                                pos: *pos,
                            })
                        }
                        _ => {
                            errs.push((
                                HirToThirLoweringError::PrimitiveTypeFieldAccessing(format!(
                                    "{}",
                                    obj_ty
                                )),
                                obj_ty.pos,
                            ));
                            &*tyarena.alloc(ThirType {
                                tytype: ThirTypeKind::Never,
                                pos: *pos,
                            })
                        }
                    };
                    expecttype!(expectedtype, foundtype, tyarena, errs, *pos)
                }
            };

            (
                ThirExpr::Member {
                    obj: obj_lowered,
                    field: field,
                    dereferencing: *dereferencing,
                },
                ty,
            )
        }
        HirExpr::IncrementPrefix(expr)
        | HirExpr::IncrementPostfix(expr)
        | HirExpr::DecrementPrefix(expr)
        | HirExpr::DecrementPostfix(expr) => {
            let lowered = lowerexpr(
                arena,
                tyarena,
                expr,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            )?;

            let lowered_ty = match lowered {
                ThirNode::Expr { ty, .. } => ty,
                _ => unreachable!(),
            };

            if !lowered_ty.is_number() {
                let errmsg = format!("{}", lowered_ty);

                errs.push((
                    match hirexpr {
                        HirExpr::IncrementPrefix(_) | HirExpr::IncrementPostfix(_) => {
                            HirToThirLoweringError::IncrementingOnUnsupportedTypes(errmsg)
                        }
                        _ => HirToThirLoweringError::DecrementingOnUnsupportedTypes(errmsg),
                    },
                    *pos,
                ));
            }

            (
                match hirexpr {
                    HirExpr::IncrementPrefix(_) => ThirExpr::IncrementPrefix(lowered),
                    HirExpr::IncrementPostfix(_) => ThirExpr::IncrementPostfix(lowered),
                    HirExpr::DecrementPrefix(_) => ThirExpr::DecrementPrefix(lowered),
                    HirExpr::DecrementPostfix(_) => ThirExpr::DecrementPostfix(lowered),
                    _ => unreachable!(),
                },
                *lowered_ty,
            )
        }
        HirExpr::Array(items) => {
            if items.len() != 0 && expectedtype.is_none() {
                errs.push((HirToThirLoweringError::TypeAnnotationsRequired, *pos));
            }

            if expectedtype.is_some_and(|x| match x.tytype {
                ThirTypeKind::Array { .. } => false,
                _ => true,
            }) {
                errs.push((
                    HirToThirLoweringError::TypeMismatch {
                        expected: format!("{}", expectedtype.unwrap()),
                        found: "an array".to_string(),
                        secondarypos: expectedtype.unwrap().pos,
                    },
                    *pos,
                ));
            }

            let mut firstitem_lowered: Option<&'thir ThirNode<'thir, 'src>> = None;
            let ty = expecttype!(
                expectedtype,
                if items.len() != 0 {
                    firstitem_lowered = Some(lowerexpr(
                        arena,
                        tyarena,
                        items[0],
                        symtable,
                        definitions,
                        scopes,
                        thirdefinitions,
                        thirscopes,
                        alreadylowered,
                        match expectedtype {
                            Some(s) => match s.tytype {
                                ThirTypeKind::Array { arrtype, .. } => Some(arrtype),
                                _ => unreachable!(),
                            },
                            None => None,
                        },
                    )?);
                    match firstitem_lowered {
                        Some(ThirNode::Expr { ty, .. }) => &*tyarena.alloc(ThirType {
                            tytype: ThirTypeKind::Array {
                                size: match expectedtype {
                                    Some(t) => match t.tytype {
                                        ThirTypeKind::Array { size, .. } => size,
                                        _ => None,
                                    },
                                    _ => None,
                                },
                                arrtype: ty,
                            },
                            pos: *pos,
                        }),
                        _ => unreachable!(),
                    }
                } else {
                    match expectedtype {
                        Some(n) => n,
                        None => return Err(errs),
                    }
                },
                tyarena,
                errs,
                *pos
            );
            let mut lowereditems = Vec::new();
            let firstitem_ty = match firstitem_lowered {
                Some(ThirNode::Expr { ty, .. }) => Some(*ty),
                _ => None,
            };

            for (i, item) in items.iter().enumerate() {
                if i == 0 {
                    lowereditems.push(firstitem_lowered.unwrap());
                } else {
                    match lowerexpr(
                        arena,
                        tyarena,
                        item,
                        symtable,
                        definitions,
                        scopes,
                        thirdefinitions,
                        thirscopes,
                        alreadylowered,
                        firstitem_ty,
                    ) {
                        Ok(n) => lowereditems.push(n),
                        Err(e) => errs.extend(e),
                    }
                }
            }

            match ty.tytype {
                ThirTypeKind::Array { size: Some(n), .. }
                    if match n {
                        ThirNode::Expr {
                            expr: ThirExpr::Number(s),
                            ..
                        } => (*s as usize) != lowereditems.len(),
                        _ => true,
                    } =>
                {
                    errs.push((
                        HirToThirLoweringError::ArraySizeMismatch {
                            expected: format!("{}", n.eval().unwrap()),
                            found: lowereditems.len(),
                            secondarypos: ty.pos,
                        },
                        *pos,
                    ));
                }
                _ => (),
            }

            (ThirExpr::Array(lowereditems), ty)
        }
        HirExpr::Move(obj) => {
            let obj_lowered = lowerexpr(
                arena,
                tyarena,
                obj,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                expectedtype,
            )?;
            let obj_ty = match obj_lowered {
                ThirNode::Expr { ty, .. } => ty,
                _ => unreachable!(),
            };

            match obj_ty.tytype {
                ThirTypeKind::Pointer(_) => (),
                _ => {
                    errs.push((
                        HirToThirLoweringError::TypeMismatch {
                            expected: "a pointer".to_string(),
                            found: format!("{}", obj_ty),
                            secondarypos: obj_ty.pos,
                        },
                        *pos,
                    ));
                    return Err(errs);
                }
            }

            let ty = expecttype!(expectedtype, obj_ty, tyarena, errs, *pos);

            (ThirExpr::Move(obj_lowered), ty)
        }
        HirExpr::Index { obj, index } => {
            let obj_lowered = lowerexpr(
                arena,
                tyarena,
                obj,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            )?;
            let obj_ty = match obj_lowered {
                ThirNode::Expr { ty, .. } => ty,
                _ => unreachable!(),
            };

            if !(obj_ty.is_slice() || obj_ty.is_array()) {
                errs.push((
                    HirToThirLoweringError::NonIndexableTypeIndexed(format!("{}", obj_ty)),
                    *pos,
                ));
            }

            let index_lowered = match lowerexpr(
                arena,
                tyarena,
                index,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            ) {
                Ok(n) => n,
                Err(e) => {
                    errs.extend(e);
                    return Err(errs);
                }
            };

            let ty = expecttype!(
                expectedtype,
                match obj_ty.tytype {
                    ThirTypeKind::Array { arrtype: ty, .. } | ThirTypeKind::Slice(ty) => ty,
                    _ => unreachable!(),
                },
                tyarena,
                errs,
                *pos
            );

            (
                ThirExpr::Index {
                    obj: obj_lowered,
                    index: index_lowered,
                },
                ty,
            )
        }
        HirExpr::Slice {
            obj,
            start,
            end,
            inclusive,
        } => {
            let obj_lowered = lowerexpr(
                arena,
                tyarena,
                obj,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            )?;
            let obj_ty = match obj_lowered {
                ThirNode::Expr { ty, .. } => match ty.tytype {
                    ThirTypeKind::Array { arrtype, .. } => arrtype,
                    _ => {
                        errs.push((
                            HirToThirLoweringError::NonSliceableTypeSliced(format!("{}", ty)),
                            *pos,
                        ));
                        &*tyarena.alloc(ThirType {
                            tytype: ThirTypeKind::Unit,
                            pos: CodePlace::new(1, 1),
                        })
                    }
                },
                _ => unreachable!(),
            };

            let ty = expecttype!(
                expectedtype,
                &*tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Slice(obj_ty),
                    pos: *pos,
                }),
                tyarena,
                errs,
                *pos
            );

            let start_lowered = match start {
                Some(n) => match lowerexpr(
                    arena,
                    tyarena,
                    n,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    None,
                ) {
                    Ok(n) => Some(n),
                    Err(e) => {
                        errs.extend(e);
                        None
                    }
                },
                _ => None,
            };

            let end_lowered = match end {
                Some(n) => match lowerexpr(
                    arena,
                    tyarena,
                    n,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    None,
                ) {
                    Ok(n) => Some(n),
                    Err(e) => {
                        errs.extend(e);
                        None
                    }
                },
                _ => None,
            };

            let start_ty = match start_lowered {
                Some(ThirNode::Expr { ty, .. }) => Some(ty),
                _ => None,
            };

            let end_ty = match end_lowered {
                Some(ThirNode::Expr { ty, .. }) => Some(ty),
                _ => None,
            };

            if match start_ty {
                Some(n) => !n.is_number(),
                _ => false,
            } {
                errs.push((
                    HirToThirLoweringError::TypeMismatch {
                        expected: format!("a number"),
                        found: format_opt(&start_ty.map(|x| *x)),
                        secondarypos: start_ty.unwrap().pos,
                    },
                    *pos,
                ));
            }

            if match end_ty {
                Some(n) => !n.is_number(),
                _ => false,
            } {
                errs.push((
                    HirToThirLoweringError::TypeMismatch {
                        expected: format!("a number"),
                        found: format_opt(&end_ty.map(|x| *x)),
                        secondarypos: end_ty.unwrap().pos,
                    },
                    *pos,
                ));
            }

            (
                ThirExpr::Slice {
                    obj: obj_lowered,
                    start: start_lowered,
                    end: end_lowered,
                    inclusive: *inclusive,
                },
                ty,
            )
        }
        HirExpr::Dereference(expr) => {
            let lowered_expr = lowerexpr(
                arena,
                tyarena,
                expr,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            )?;
            let lowered_ty = match lowered_expr {
                ThirNode::Expr { ty, .. } => ty,
                _ => unreachable!(),
            };

            let ty = match lowered_ty.tytype {
                ThirTypeKind::Pointer(n) => expecttype!(expectedtype, n, tyarena, errs, *pos),
                _ => {
                    errs.push((
                        HirToThirLoweringError::NonDeferenceableTypeDereferenced(format!(
                            "{}",
                            lowered_ty
                        )),
                        *pos,
                    ));
                    return Err(errs);
                }
            };

            (ThirExpr::Dereference(lowered_expr), ty)
        }
        HirExpr::Attempt { value, attempts } => {
            let val_lowered = lowerexpr(
                arena,
                tyarena,
                value,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            )?;

            let val_ty = match val_lowered {
                ThirNode::Expr { ty, .. } => ty,
                _ => unreachable!(),
            };

            match &val_ty.tytype {
                ThirTypeKind::Optional(_) => (),
                ThirTypeKind::Generic {
                    genericname,
                    generictype,
                } if *genericname == "result" && generictype.len() == 2 => (),
                _ => unreachable!(),
            }

            let mut attempts_lowered: Vec<(
                Option<&'thir ThirNode<'thir, 'src>>,
                &'thir ThirNode<'thir, 'src>,
            )> = Vec::new();
            let mut symid = 0;
            _ = symtable.iter().find(|x| {
                x.symbols.iter().any(|x| {
                    if definitions[x.id].is_some() && std::ptr::eq(definitions[x.id].unwrap(), hir)
                    {
                        symid = x.id;
                        true
                    } else {
                        false
                    }
                })
            });

            let mut attempttys: Vec<&'thir ThirType<'thir, 'src>> = Vec::new();
            let mut def_count = 0;

            for (i, attempt) in attempts.iter().enumerate() {
                let cond_method_name = match attempt.0 {
                    HirAttemptType::ValueMatch(_) => Some("is_value"),
                    HirAttemptType::FailMatch(_) => Some("is_fail"),
                    HirAttemptType::NullMatch => Some("is_null"),
                    HirAttemptType::AnyMatch => None,
                };

                let cond = match cond_method_name {
                    Some(s) => Some(&*arena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Call {
                            func: &*arena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Member {
                                    obj: val_lowered,
                                    field: s,
                                    dereferencing: false,
                                },
                                ty: &*tyarena.alloc(ThirType {
                                    tytype: ThirTypeKind::FunctionPointer {
                                        returntype: &*tyarena.alloc(ThirType {
                                            tytype: ThirTypeKind::Normal("bool"),
                                            pos: *pos,
                                        }),
                                        parameters: Vec::new(),
                                    },
                                    pos: *pos,
                                }),
                                pos: *pos,
                            }),
                            args: Vec::new(),
                        },
                        ty: &*tyarena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("bool"),
                            pos: *pos,
                        }),
                        pos: *pos,
                    })),
                    None => None,
                };
                let mut stmts = Vec::new();
                let varty = match &val_ty.tytype {
                    ThirTypeKind::Optional(s) => s,
                    ThirTypeKind::Generic {
                        genericname,
                        generictype,
                    } if *genericname == "result" && generictype.len() == 2 => generictype[0],
                    _ => unreachable!(),
                };

                match attempt.0 {
                    HirAttemptType::ValueMatch(Some(s)) => {
                        stmts.push(&*arena.alloc(ThirNode::Stmt {
                            stmt: ThirStmt::Const {
                                name: s,
                                vartype: varty,
                                value: Some(&*arena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::Unwrap(val_lowered),
                                    ty: varty,
                                    pos: *pos,
                                })),
                                ispublic: false,
                            },
                            pos: *pos,
                        }));
                    }
                    HirAttemptType::FailMatch(Some(s)) => {
                        stmts.push(&*arena.alloc(ThirNode::Stmt {
                            stmt: ThirStmt::Const {
                                name: s,
                                vartype: varty,
                                value: Some(&*arena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::ErrUnwrap(val_lowered),
                                    ty: varty,
                                    pos: *pos,
                                })),
                                ispublic: false,
                            },
                            pos: *pos,
                        }));
                    }
                    _ => (),
                }

                if stmts.len() > 0 {
                    thirdefinitions[symid + def_count] = Some(stmts[0]);
                    def_count += 1;
                }

                match attempt.1 {
                    HirNode::Expr { expr, pos: posexpr } => match expr {
                        HirExpr::Block(stmts_lowering) => {
                            for stmt in stmts_lowering {
                                match lowerstmt(
                                    arena,
                                    tyarena,
                                    stmt,
                                    symtable,
                                    definitions,
                                    scopes,
                                    thirdefinitions,
                                    thirscopes,
                                    alreadylowered,
                                ) {
                                    Ok(n) => stmts.push(n),
                                    Err(e) => {
                                        errs.extend(e);
                                        continue;
                                    }
                                }
                            }
                        }
                        _ => {
                            let expr_lowered = match lowerexpr(
                                arena,
                                tyarena,
                                attempt.1,
                                symtable,
                                definitions,
                                scopes,
                                thirdefinitions,
                                thirscopes,
                                alreadylowered,
                                expectedtype,
                            ) {
                                Ok(n) => n,
                                Err(e) => {
                                    errs.extend(e);
                                    continue;
                                }
                            };
                            stmts.push(&*arena.alloc(ThirNode::Stmt {
                                stmt: ThirStmt::ExprStmt(&*arena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::Yield(expr_lowered),
                                    ty: &*tyarena.alloc(ThirType {
                                        tytype: ThirTypeKind::Never,
                                        pos: *posexpr,
                                    }),
                                    pos: *posexpr,
                                })),
                                pos: *posexpr,
                            }))
                        }
                    },
                    _ => unreachable!(),
                };
                let ty = expecttype!(
                    expectedtype,
                    &('attemptty: {
                        for stmt in &stmts {
                            match stmt {
                                ThirNode::Stmt {
                                    stmt:
                                        ThirStmt::ExprStmt(ThirNode::Expr {
                                            expr: ThirExpr::Yield(ThirNode::Expr { ty, .. }),
                                            ..
                                        }),
                                    ..
                                } => break 'attemptty ty,
                                _ => (),
                            }
                        }

                        &*tyarena.alloc(ThirType {
                            tytype: ThirTypeKind::Unit,
                            pos: *pos,
                        })
                    }),
                    tyarena,
                    errs,
                    *pos
                );
                attempttys.push(ty);
                let body = &*arena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Block(stmts),
                    ty: ty,
                    pos: *pos,
                });
                thirscopes[symid + i] = Some(body);
                lowersidetables(
                    attempt.1,
                    body,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                );
                attempts_lowered.push((cond, body));
            }

            if attempts_lowered[0].0.is_none() {
                attempts_lowered.rotate_left(1);
            }

            let final_thir = {
                let last_index = if attempts_lowered[attempts_lowered.len() - 1].0 == None {
                    attempts_lowered.len() - 2
                } else {
                    attempts_lowered.len() - 1
                };
                let mut if_thir = ThirExpr::If {
                    condition: attempts_lowered[last_index].0.unwrap(),
                    then: attempts_lowered[last_index].1,
                    elsebranch: {
                        if last_index == attempts_lowered.len() - 1 {
                            None
                        } else {
                            Some(attempts_lowered[attempts_lowered.len() - 1].1)
                        }
                    },
                };
                for attempt in &attempts_lowered[0..last_index] {
                    if_thir = ThirExpr::If {
                        condition: attempt.0.unwrap(),
                        then: attempt.1,
                        elsebranch: Some(&*arena.alloc(ThirNode::Expr {
                            expr: if_thir,
                            ty: attempttys[0],
                            pos: *pos,
                        })),
                    };
                }

                if_thir
            };

            (final_thir, attempttys[0])
        }
        HirExpr::Return(expr)
        | HirExpr::Yield(expr)
        | HirExpr::Panic(expr)
        | HirExpr::Free(expr) => {
            let lowered = lowerexpr(
                arena,
                tyarena,
                expr,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            )?;
            let ty = match hirexpr {
                HirExpr::Free(_) => &*tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Unit,
                    pos: *pos,
                }),
                _ => &*tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Never,
                    pos: *pos,
                }),
            };

            _ = expecttype!(expectedtype, ty, tyarena, errs, *pos);

            (
                match hirexpr {
                    HirExpr::Return(_) => ThirExpr::Return(lowered),
                    HirExpr::Yield(_) => ThirExpr::Yield(lowered),
                    HirExpr::Panic(_) => ThirExpr::Panic(lowered),
                    HirExpr::Free(_) => ThirExpr::Free(lowered),
                    _ => unreachable!(),
                },
                ty,
            )
        }
        HirExpr::Match { value, matches } => {
            let val_lowered = lowerexpr(
                arena,
                tyarena,
                value,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            )?;

            let val_ty = match val_lowered {
                ThirNode::Expr { ty, .. } => ty,
                _ => unreachable!(),
            };

            let mut matches_lowered = Vec::new();

            let found_ty = if matches.len() > 0 {
                let first_pattern_lowered = lower_match(
                    arena,
                    tyarena,
                    &matches[0].0,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    Some(val_ty),
                )
                .inspect_err(|x| errs.extend(x.iter().cloned()))
                .ok();
                let first_expr_lowered = lowerexpr(
                    arena,
                    tyarena,
                    matches[0].1,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    None,
                )
                .inspect_err(|x| errs.extend(x.iter().cloned()))
                .ok();
                let first_ty = match first_expr_lowered {
                    Some(ThirNode::Expr { ty, .. }) => ty,
                    None => return Err(errs),
                    _ => unreachable!(),
                };
                matches_lowered.push((first_pattern_lowered, first_expr_lowered));

                if matches.len() > 1 {
                    for pattern in &matches[1..] {
                        let arg1 = match lower_match(
                            arena,
                            tyarena,
                            &pattern.0,
                            symtable,
                            definitions,
                            scopes,
                            thirdefinitions,
                            thirscopes,
                            alreadylowered,
                            Some(val_ty),
                        ) {
                            Ok(n) => Some(n),
                            Err(e) => {
                                errs.extend(e);
                                continue;
                            }
                        };
                        let arg2 = match lowerexpr(
                            arena,
                            tyarena,
                            pattern.1,
                            symtable,
                            definitions,
                            scopes,
                            thirdefinitions,
                            thirscopes,
                            alreadylowered,
                            Some(first_ty),
                        ) {
                            Ok(n) => Some(n),
                            Err(e) => {
                                errs.extend(e);
                                continue;
                            }
                        };

                        matches_lowered.push((arg1, arg2));
                    }
                }

                first_ty
            } else {
                &*tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Never,
                    pos: CodePlace::new(1, 1),
                })
            };
            let ty = expecttype!(expectedtype, found_ty, tyarena, errs, *pos);

            (
                ThirExpr::Match {
                    value: val_lowered,
                    matches: matches_lowered
                        .iter()
                        .filter(|x| x.0.is_some() && x.1.is_some())
                        .map(|x| (x.0.clone().unwrap(), x.1.clone().unwrap()))
                        .collect(),
                },
                ty,
            )
        }
        HirExpr::Continue => (
            ThirExpr::Continue,
            expecttype!(
                expectedtype,
                &*tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Never,
                    pos: *pos
                }),
                tyarena,
                errs,
                *pos
            ),
        ),
        HirExpr::Break => (
            ThirExpr::Break,
            expecttype!(
                expectedtype,
                &*tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Never,
                    pos: *pos
                }),
                tyarena,
                errs,
                *pos
            ),
        ),
        HirExpr::Null => match expectedtype {
            Some(s) => (
                ThirExpr::Null,
                expecttype!(
                    expectedtype,
                    &*tyarena.alloc(ThirType {
                        tytype: ThirTypeKind::Optional(s),
                        pos: *pos
                    }),
                    tyarena,
                    errs,
                    *pos
                ),
            ),
            None => {
                errs.push((HirToThirLoweringError::NeedMoreContext, *pos));
                (
                    ThirExpr::Null,
                    &*tyarena.alloc(ThirType {
                        tytype: ThirTypeKind::Optional(&*tyarena.alloc(ThirType {
                            tytype: ThirTypeKind::Never,
                            pos: *pos,
                        })),
                        pos: *pos,
                    }),
                )
            }
        },
    };
    let thir = arena.alloc(ThirNode::Expr {
        expr: loweredexpr,
        ty: ty,
        pos: *pos,
    });

    lowersidetables(hir, thir, definitions, scopes, thirdefinitions, thirscopes);

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok(thir)
    }
}

fn lowerstmt<'thir, 'hir, 'sym, 'symhir, 'src>(
    arena: &'thir Arena<ThirNode<'thir, 'src>>,
    tyarena: &'thir Arena<ThirType<'thir, 'src>>,
    hir: &'hir HirNode<'hir, 'src>,
    symtable: &'sym [Scope],
    definitions: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    scopes: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    thirdefinitions: &mut [Option<&'thir ThirNode<'thir, 'src>>],
    thirscopes: &mut [Option<&'thir ThirNode<'thir, 'src>>],
    alreadylowered: &mut Vec<(&'hir HirNode<'hir, 'src>, &'thir ThirNode<'thir, 'src>)>,
) -> Result<&'thir ThirNode<'thir, 'src>, Vec<(HirToThirLoweringError<'src>, CodePlace)>> {
    let mut errs: Vec<(HirToThirLoweringError<'src>, CodePlace)> = Vec::new();
    let thir = if let Some(s) = alreadylowered.iter().find(|x| x.0 == hir) {
        s.1
    } else {
        let (hirstmt, pos) = match hir {
            HirNode::Stmt { stmt, pos } => (stmt, pos),
            _ => unreachable!(),
        };

        let loweredstmt = match hirstmt {
            HirStmt::ExprStmt(hirnode) => ThirStmt::ExprStmt(lowerexpr(
                arena,
                tyarena,
                hirnode,
                symtable,
                definitions,
                scopes,
                thirdefinitions,
                thirscopes,
                alreadylowered,
                None,
            )?),
            HirStmt::Const {
                name,
                vartype,
                value,
                ispublic,
            }
            | HirStmt::Mut {
                name,
                vartype,
                value,
                ispublic,
            } => {
                let ty = lowertype(
                    arena,
                    tyarena,
                    vartype,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                )
                .inspect_err(|x| errs.extend(x.iter().cloned()))
                .ok();
                let val_lowered = {
                    match value {
                        Some(s) => match lowerexpr(
                            arena,
                            tyarena,
                            s,
                            symtable,
                            definitions,
                            scopes,
                            thirdefinitions,
                            thirscopes,
                            alreadylowered,
                            ty,
                        ) {
                            Ok(n) => Some(n),
                            Err(e) => {
                                errs.extend(e.iter().cloned());
                                None
                            }
                        },
                        None => None,
                    }
                };

                if errs.len() != 0 {
                    return Err(errs);
                }

                match hirstmt {
                    HirStmt::Const { .. } => ThirStmt::Const {
                        name: name,
                        vartype: ty.unwrap(),
                        value: val_lowered,
                        ispublic: *ispublic,
                    },
                    HirStmt::Mut { .. } => ThirStmt::Mut {
                        name: name,
                        vartype: ty.unwrap(),
                        value: val_lowered,
                        ispublic: *ispublic,
                    },
                    _ => unreachable!(),
                }
            }
            HirStmt::While { body, cond } => {
                let condty = &*tyarena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("bool"),
                    pos: *pos,
                });

                let cond_lowered = lowerexpr(
                    arena,
                    tyarena,
                    cond,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    Some(condty),
                )
                .inspect_err(|x| errs.extend(x.iter().cloned()))
                .ok();
                let body_lowered = lowerexpr(
                    arena,
                    tyarena,
                    body,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    None,
                )
                .inspect_err(|x| errs.extend(x.iter().cloned()))
                .ok();

                if errs.len() != 0 {
                    return Err(errs);
                }

                ThirStmt::While {
                    cond: cond_lowered.unwrap(),
                    body: body_lowered.unwrap(),
                }
            }
            HirStmt::FunctionDefinition {
                name,
                arguments,
                returntype,
                body,
                ispublic,
                generics,
            } => {
                let arguments_lowered = {
                    let mut args_lowered = Vec::new();
                    for arg in arguments {
                        match lowertype(
                            arena,
                            tyarena,
                            &(arg.1),
                            symtable,
                            definitions,
                            scopes,
                            thirdefinitions,
                            thirscopes,
                            alreadylowered,
                        ) {
                            Ok(n) => args_lowered.push((arg.0, n)),
                            Err(e) => errs.extend(e.iter().cloned()),
                        }
                    }

                    args_lowered
                };

                let returntype_lowered = match returntype {
                    Some(n) => match n {
                        HirType::Normal { name: n, .. } if generics.iter().any(|x| x.0 == *n) => {
                            let id = generics.iter().position(|x| x.0 == *n).unwrap();
                            &*tyarena.alloc(ThirType {
                                tytype: ThirTypeKind::GenericTypeNum {
                                    id: id,
                                    limits: {
                                        let mut limits = Vec::new();
                                        for generic in &generics[id].1 {
                                            match lowertype(
                                                arena,
                                                tyarena,
                                                generic,
                                                symtable,
                                                definitions,
                                                scopes,
                                                thirdefinitions,
                                                thirscopes,
                                                alreadylowered,
                                            ) {
                                                Ok(n) => limits.push(n),
                                                Err(e) => errs.extend(e.iter().cloned()),
                                            }
                                        }

                                        limits
                                    },
                                },
                                pos: *pos,
                            })
                        }
                        _ => lowertype(
                            arena,
                            tyarena,
                            n,
                            symtable,
                            definitions,
                            scopes,
                            thirdefinitions,
                            thirscopes,
                            alreadylowered,
                        )
                        .inspect_err(|x| errs.extend(x.iter().cloned()))
                        .unwrap_or_else(|_| {
                            &*tyarena.alloc(ThirType {
                                tytype: ThirTypeKind::Unit,
                                pos: *pos,
                            })
                        }),
                    },
                    None => &*tyarena.alloc(ThirType {
                        tytype: ThirTypeKind::Unit,
                        pos: *pos,
                    }),
                };

                let body_lowered = lowerexpr(
                    arena,
                    tyarena,
                    body,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    None,
                )
                .inspect_err(|x| errs.extend(x.iter().cloned()))
                .ok();
                if let Some(b) = body_lowered {
                    let (body_stmts, bodypos) = match b {
                        ThirNode::Expr {
                            expr: ThirExpr::Block(stmts),
                            pos: bodypos,
                            ..
                        } => (stmts, bodypos),
                        _ => unreachable!(),
                    };

                    let mut body_return_found: bool = false;
                    for stmt in body_stmts {
                        stmt.travel(&mut |node| match node {
                            ThirNode::Expr {
                                expr:
                                    ThirExpr::Return(ThirNode::Expr {
                                        ty: returned_value,
                                        pos: returnpos,
                                        ..
                                    }),
                                ..
                            } => {
                                body_return_found = true;
                                if (!returned_value.coerces_with(returntype_lowered))
                                    && (!returntype_lowered.coerces_with(returned_value))
                                {
                                    errs.push((
                                        HirToThirLoweringError::TypeMismatch {
                                            expected: format!("{}", returntype_lowered),
                                            found: format!("{}", returned_value),
                                            secondarypos: returntype_lowered.pos,
                                        },
                                        *returnpos,
                                    ));
                                }
                            }
                            _ => (),
                        });
                    }

                    if !body_return_found && !returntype_lowered.is_unit() {
                        errs.push((
                            HirToThirLoweringError::TypeMismatch {
                                expected: format!("{}", returntype_lowered),
                                found: format!(
                                    "{}",
                                    &*tyarena.alloc(ThirType {
                                        tytype: ThirTypeKind::Unit,
                                        pos: *bodypos,
                                    })
                                ),
                                secondarypos: returntype_lowered.pos,
                            },
                            *bodypos,
                        ));
                    }
                }

                let generics_lowered = {
                    let mut generics_lowered: Vec<(&'src str, Vec<&'thir ThirType<'thir, 'src>>)> =
                        Vec::new();

                    for generic in generics {
                        generics_lowered.push((generic.0, {
                            let mut generictys: Vec<&'thir ThirType<'thir, 'src>> = Vec::new();
                            for ty in &(generic.1) {
                                match lowertype(
                                    arena,
                                    tyarena,
                                    ty,
                                    symtable,
                                    definitions,
                                    scopes,
                                    thirdefinitions,
                                    thirscopes,
                                    alreadylowered,
                                ) {
                                    Ok(n) => generictys.push(n),
                                    Err(e) => {
                                        errs.extend(e.iter().cloned());
                                        continue;
                                    }
                                }
                            }

                            generictys
                        }));
                    }

                    generics_lowered
                };

                if errs.len() != 0 {
                    return Err(errs);
                }

                ThirStmt::FunctionDefinition {
                    name: name,
                    arguments: arguments_lowered,
                    returntype: returntype_lowered,
                    body: body_lowered.unwrap(),
                    ispublic: *ispublic,
                    generics: generics_lowered,
                }
            }
            HirStmt::Struct {
                name,
                fields,
                methods,
                overloads,
                ispublic,
                generics,
            } => {
                let mut fields_lowered: Vec<(&'src str, &'thir ThirType<'thir, 'src>, bool)> =
                    Vec::new();
                let mut methods_lowered: Vec<&'thir ThirNode<'thir, 'src>> = Vec::new();
                let mut overloads_lowered: Vec<&'thir ThirNode<'thir, 'src>> = Vec::new();
                let mut generics_lowered: Vec<(&'src str, Vec<&'thir ThirType<'thir, 'src>>)> =
                    Vec::new();

                for field in fields {
                    match lowertype(
                        arena,
                        tyarena,
                        &(field.1),
                        symtable,
                        definitions,
                        scopes,
                        thirdefinitions,
                        thirscopes,
                        alreadylowered,
                    ) {
                        Ok(n) => fields_lowered.push((field.0, n, field.2)),
                        Err(e) => errs.extend(e.iter().cloned()),
                    }
                }

                for method in methods {
                    match lowerstmt(
                        arena,
                        tyarena,
                        method,
                        symtable,
                        definitions,
                        scopes,
                        thirdefinitions,
                        thirscopes,
                        alreadylowered,
                    ) {
                        Ok(n) => methods_lowered.push(n),
                        Err(e) => errs.extend(e.iter().cloned()),
                    }
                }

                for overload in overloads {
                    match lowerstmt(
                        arena,
                        tyarena,
                        overload,
                        symtable,
                        definitions,
                        scopes,
                        thirdefinitions,
                        thirscopes,
                        alreadylowered,
                    ) {
                        Ok(n) => overloads_lowered.push(n),
                        Err(e) => errs.extend(e.iter().cloned()),
                    }
                }

                for generic in generics {
                    generics_lowered.push((generic.0, {
                        let mut generictys: Vec<&'thir ThirType<'thir, 'src>> = Vec::new();

                        for genericty in &(generic.1) {
                            match lowertype(
                                arena,
                                tyarena,
                                genericty,
                                symtable,
                                definitions,
                                scopes,
                                thirdefinitions,
                                thirscopes,
                                alreadylowered,
                            ) {
                                Ok(n) => generictys.push(n),
                                Err(e) => errs.extend(e.iter().cloned()),
                            }
                        }

                        generictys
                    }));
                }

                ThirStmt::Struct {
                    name: name,
                    fields: fields_lowered,
                    methods: methods_lowered,
                    overloads: overloads_lowered,
                    ispublic: *ispublic,
                    generics: generics_lowered,
                }
            }
            HirStmt::Defer(block) => {
                let loweredblock = lowerexpr(
                    arena,
                    tyarena,
                    block,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    None,
                )?;

                ThirStmt::Defer(loweredblock)
            }
            HirStmt::Enum {
                enumname,
                enumtype,
                fields,
                methods,
                overloads,
                ispublic,
            } => {
                let enumtype_lowered = lowertype(
                    arena,
                    tyarena,
                    enumtype,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                )
                .inspect_err(|x| errs.extend(x.iter().cloned()))
                .ok();
                let mut fields_lowered: Vec<(&'src str, Option<&'thir ThirNode<'thir, 'src>>)> =
                    Vec::new();
                let mut methods_lowered: Vec<&'thir ThirNode<'thir, 'src>> = Vec::new();
                let mut overloads_lowered: Vec<&'thir ThirNode<'thir, 'src>> = Vec::new();

                if let Some(t) = enumtype_lowered {
                    if !t.is_number() {
                        errs.push((HirToThirLoweringError::EnumWithNonIntegerType, *pos));
                    }
                }

                for field in fields {
                    fields_lowered.push((field.0, {
                        match &(field.1) {
                            Some(n) => lowerexpr(
                                arena,
                                tyarena,
                                n,
                                symtable,
                                definitions,
                                scopes,
                                thirdefinitions,
                                thirscopes,
                                alreadylowered,
                                enumtype_lowered,
                            )
                            .inspect_err(|x| errs.extend(x.iter().cloned()))
                            .ok(),
                            None => None,
                        }
                    }));
                }

                for method in methods {
                    match lowerstmt(
                        arena,
                        tyarena,
                        method,
                        symtable,
                        definitions,
                        scopes,
                        thirdefinitions,
                        thirscopes,
                        alreadylowered,
                    ) {
                        Ok(n) => methods_lowered.push(n),
                        Err(e) => errs.extend(e.iter().cloned()),
                    }
                }

                for overload in overloads {
                    match lowerstmt(
                        arena,
                        tyarena,
                        overload,
                        symtable,
                        definitions,
                        scopes,
                        thirdefinitions,
                        thirscopes,
                        alreadylowered,
                    ) {
                        Ok(n) => overloads_lowered.push(n),
                        Err(e) => errs.extend(e.iter().cloned()),
                    }
                }

                if errs.len() != 0 {
                    return Err(errs);
                }

                ThirStmt::Enum {
                    enumname: enumname,
                    enumtype: enumtype_lowered.unwrap(),
                    fields: fields_lowered,
                    methods: methods_lowered,
                    overloads: overloads_lowered,
                    ispublic: *ispublic,
                }
            }
            HirStmt::Overload {
                op,
                selfarg,
                other,
                returntype,
                block,
                ispublic,
            } => {
                let selfarg_lowered = lowertype(
                    arena,
                    tyarena,
                    selfarg,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                )
                .inspect_err(|x| errs.extend(x.iter().cloned()))
                .ok();
                let other_lowered = {
                    if let Some(o) = other {
                        match lowertype(
                            arena,
                            tyarena,
                            &o.1,
                            symtable,
                            definitions,
                            scopes,
                            thirdefinitions,
                            thirscopes,
                            alreadylowered,
                        ) {
                            Ok(n) => Some((o.0, n)),
                            Err(e) => {
                                errs.extend(e.iter().cloned());
                                None
                            }
                        }
                    } else {
                        None
                    }
                };
                let returntype_lowered = match returntype {
                    Some(r) => lowertype(
                        arena,
                        tyarena,
                        r,
                        symtable,
                        definitions,
                        scopes,
                        thirdefinitions,
                        thirscopes,
                        alreadylowered,
                    )
                    .inspect_err(|x| errs.extend(x.iter().cloned()))
                    .unwrap_or_else(|_| {
                        &*tyarena.alloc(ThirType {
                            tytype: ThirTypeKind::Unit,
                            pos: *pos,
                        })
                    }),
                    None => &*tyarena.alloc(ThirType {
                        tytype: ThirTypeKind::Unit,
                        pos: *pos,
                    }),
                };
                let block_lowered = lowerexpr(
                    arena,
                    tyarena,
                    block,
                    symtable,
                    definitions,
                    scopes,
                    thirdefinitions,
                    thirscopes,
                    alreadylowered,
                    None,
                )
                .inspect_err(|x| errs.extend(x.iter().cloned()))
                .ok();

                if errs.len() != 0 {
                    return Err(errs);
                }

                ThirStmt::Overload {
                    op: op,
                    selfarg: selfarg_lowered.unwrap(),
                    other: other_lowered,
                    returntype: returntype_lowered,
                    block: block_lowered.unwrap(),
                    ispublic: *ispublic,
                }
            }
        };

        arena.alloc(ThirNode::Stmt {
            stmt: loweredstmt,
            pos: *pos,
        })
    };

    if errs.len() != 0 {
        Err(errs)
    } else {
        lowersidetables(hir, thir, definitions, scopes, thirdefinitions, thirscopes);

        Ok(thir)
    }
}

pub fn hirtothir<'thir, 'hir, 'sym, 'symhir, 'src>(
    arena: &'thir Arena<ThirNode<'thir, 'src>>,
    tyarena: &'thir Arena<ThirType<'thir, 'src>>,
    hirs: &[&'hir HirNode<'hir, 'src>],
    symtable: &'sym [Scope],
    definitions: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    scopes: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
) -> Result<
    (
        Vec<&'thir ThirNode<'thir, 'src>>,
        Vec<Option<&'thir ThirNode<'thir, 'src>>>,
        Vec<Option<&'thir ThirNode<'thir, 'src>>>,
    ),
    Vec<(HirToThirLoweringError<'src>, CodePlace)>,
> {
    let mut thir: Vec<&'thir ThirNode<'thir, 'src>> = Vec::new();
    let mut thirdefinitions: Vec<Option<&'thir ThirNode<'thir, 'src>>> =
        vec![None; definitions.len()];
    let mut thirscopes: Vec<Option<&'thir ThirNode<'thir, 'src>>> = vec![None; scopes.len()];
    let mut alreadylowered: Vec<(&'hir HirNode<'hir, 'src>, &'thir ThirNode<'thir, 'src>)> =
        Vec::new();
    let mut errs: Vec<(HirToThirLoweringError<'src>, CodePlace)> = Vec::new();

    for hir in hirs {
        match lowerstmt(
            arena,
            tyarena,
            hir,
            symtable,
            definitions,
            scopes,
            &mut thirdefinitions,
            &mut thirscopes,
            &mut alreadylowered,
        ) {
            Ok(n) => thir.push(n),
            Err(e) => errs.extend(e),
        }
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((thir, thirdefinitions, thirscopes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lexer::lexer;
    use crate::parser::parser::parse;
    use crate::semanticanalysis::asttohir::asttohir::asttohir;
    use crate::semanticanalysis::symtablegen::symtablegen::gensymtable;
    use pretty_assertions::assert_eq;

    #[test]
    fn lower_function_pointer_test() {
        let arena = Arena::new();
        let tyarena = Arena::new();
        let lowered = lowertype(
            &arena,
            &tyarena,
            &HirType::FunctionPointer {
                returntype: Box::new(HirType::Normal {
                    name: "i32",
                    pos: CodePlace::new(1, 4),
                }),
                parameters: vec![HirType::Normal {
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
            &mut Vec::new(),
        )
        .unwrap();

        assert_eq!(
            lowered,
            tyarena.alloc(ThirType {
                tytype: ThirTypeKind::FunctionPointer {
                    returntype: &*tyarena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("i32"),
                        pos: CodePlace::new(1, 4),
                    }),
                    parameters: vec![&*tyarena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("u64"),
                        pos: CodePlace::new(1, 9),
                    })],
                },
                pos: CodePlace::new(1, 1),
            }),
        );
    }

    #[test]
    fn lower_to_thir_test1() {
        let tokens = lexer(b"const x: i32 = 5; mut x: i32 = 5;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let vartype = thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 10),
        });
        let vartype2 = thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 26),
        });
        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: vartype,
                value: Some(thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Number(5),
                    ty: vartype,
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let vardecl2 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Mut {
                name: "x",
                vartype: vartype2,
                value: Some(thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Number(5),
                    ty: vartype2,
                    pos: CodePlace::new(1, 32),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 19),
        });

        assert_eq!(
            thir,
            (
                vec![vardecl, vardecl2],
                vec![Some(vardecl), Some(vardecl2)],
                vec![None]
            ),
        );
    }

    #[test]
    fn lower_to_thir_test2() {
        let tokens = lexer(b"5;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Number(5),
                        ty: &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("i32"),
                            pos: CodePlace::new(1, 1),
                        }),
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                })],
                Vec::new(),
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test3() {
        let tokens = lexer(b"3.14; \"asura\"; true; '!';").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();

        assert_eq!(
            thir,
            (
                vec![
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::FloatingPoint(3.14),
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("f64"),
                                pos: CodePlace::new(1, 1),
                            }),
                            pos: CodePlace::new(1, 1),
                        })),
                        pos: CodePlace::new(1, 1),
                    }),
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::StrLiteral(Cow::Borrowed(b"asura")),
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("string"),
                                pos: CodePlace::new(1, 7),
                            }),
                            pos: CodePlace::new(1, 7),
                        })),
                        pos: CodePlace::new(1, 7),
                    }),
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Boolean(true),
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("bool"),
                                pos: CodePlace::new(1, 16),
                            }),
                            pos: CodePlace::new(1, 16),
                        })),
                        pos: CodePlace::new(1, 16),
                    }),
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::CharLiteral(b'!'),
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("char"),
                                pos: CodePlace::new(1, 22),
                            }),
                            pos: CodePlace::new(1, 22),
                        })),
                        pos: CodePlace::new(1, 22),
                    })
                ],
                Vec::new(),
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test4() {
        let tokens = lexer(b"3 + 5;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Binary {
                            op: "+".to_string(),
                            left: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(3),
                                ty: thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 1),
                                }),
                                pos: CodePlace::new(1, 1),
                            }),
                            right: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(5),
                                ty: thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 5),
                                }),
                                pos: CodePlace::new(1, 5),
                            }),
                        },
                        ty: &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("i32"),
                            pos: CodePlace::new(1, 1),
                        }),
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                }),],
                Vec::new(),
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test5() {
        let tokens = lexer(b"const x: u64 = 3 + 5;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();

        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("u64"),
                    pos: CodePlace::new(1, 10),
                }),
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Binary {
                        op: "+".to_string(),
                        left: &*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(3),
                            ty: thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("u64"),
                                pos: CodePlace::new(1, 10),
                            }),
                            pos: CodePlace::new(1, 16),
                        }),
                        right: &*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(5),
                            ty: thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("u64"),
                                pos: CodePlace::new(1, 10),
                            }),
                            pos: CodePlace::new(1, 20),
                        }),
                    },
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("u64"),
                        pos: CodePlace::new(1, 10),
                    }),
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(thir, (vec![vardecl], vec![Some(vardecl)], vec![None]));
    }

    #[test]
    fn lower_to_thir_test6() {
        let tokens = lexer(b"-5;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Unary {
                            op: "-".to_string(),
                            expr: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(5),
                                ty: thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 2),
                                }),
                                pos: CodePlace::new(1, 2),
                            }),
                        },
                        ty: thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("i32"),
                            pos: CodePlace::new(1, 2),
                        }),
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                })],
                Vec::new(),
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test7() {
        let tokens = lexer(b"const x: u64 = -5;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();

        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("u64"),
                    pos: CodePlace::new(1, 10),
                }),
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Unary {
                        op: "-".to_string(),
                        expr: &*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(5),
                            ty: thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("u64"),
                                pos: CodePlace::new(1, 10),
                            }),
                            pos: CodePlace::new(1, 17),
                        }),
                    },
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("u64"),
                        pos: CodePlace::new(1, 10),
                    }),
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(thir, (vec![vardecl], vec![Some(vardecl)], vec![None]));
    }

    #[test]
    fn lower_to_thir_test8() {
        let tokens = lexer(b"1 = 2;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Assign {
                            lhs: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(1),
                                ty: thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 1),
                                }),
                                pos: CodePlace::new(1, 1),
                            }),
                            rhs: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(2),
                                ty: thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 5),
                                }),
                                pos: CodePlace::new(1, 5),
                            }),
                        },
                        ty: thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Unit,
                            pos: CodePlace::new(1, 1),
                        }),
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                })],
                Vec::new(),
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test9() {
        let tokens = lexer(b"const x: u64 = 5; x;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("u64"),
                    pos: CodePlace::new(1, 10),
                }),
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Number(5),
                    ty: thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("u64"),
                        pos: CodePlace::new(1, 10),
                    }),
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(
            thir,
            (
                vec![
                    vardecl,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Variable(0),
                            ty: thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("u64"),
                                pos: CodePlace::new(1, 10),
                            }),
                            pos: CodePlace::new(1, 19),
                        })),
                        pos: CodePlace::new(1, 19),
                    })
                ],
                vec![Some(vardecl)],
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test10() {
        let tokens = lexer(b"yield 5;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Yield(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(5),
                            ty: thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("i32"),
                                pos: CodePlace::new(1, 7),
                            }),
                            pos: CodePlace::new(1, 7),
                        })),
                        ty: thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Never,
                            pos: CodePlace::new(1, 1),
                        }),
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                })],
                Vec::new(),
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test11() {
        let tokens = lexer(b"{}").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let block = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(Vec::new()),
            ty: thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, 2),
            }),
            pos: CodePlace::new(1, 2),
        });

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(block),
                    pos: CodePlace::new(1, 1),
                })],
                Vec::new(),
                vec![None, Some(block)]
            )
        );
    }

    #[test]
    fn lower_to_thir_test12() {
        let tokens = lexer(b"const x: u64 = {yield 5;};").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let block = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(vec![&*thirarena.alloc(ThirNode::Stmt {
                stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Yield(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Number(5),
                        ty: thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("i32"),
                            pos: CodePlace::new(1, 23),
                        }),
                        pos: CodePlace::new(1, 23),
                    })),
                    ty: thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Never,
                        pos: CodePlace::new(1, 17),
                    }),
                    pos: CodePlace::new(1, 17),
                })),
                pos: CodePlace::new(1, 17),
            })]),
            ty: thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("u64"),
                pos: CodePlace::new(1, 10),
            }),
            pos: CodePlace::new(1, 17),
        });
        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("u64"),
                    pos: CodePlace::new(1, 10),
                }),
                value: Some(block),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(
            thir,
            (vec![vardecl], vec![Some(vardecl)], vec![None, Some(block)])
        );
    }

    #[test]
    fn lower_to_thir_test13() {
        let tokens = lexer(b"if (10 > 5) {}").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let block = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(Vec::new()),
            ty: thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, 14),
            }),
            pos: CodePlace::new(1, 14),
        });

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::If {
                            condition: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Binary {
                                    op: ">".to_string(),
                                    left: &*thirarena.alloc(ThirNode::Expr {
                                        expr: ThirExpr::Number(10),
                                        ty: thirtypearena.alloc(ThirType {
                                            tytype: ThirTypeKind::Normal("i32"),
                                            pos: CodePlace::new(1, 5),
                                        }),
                                        pos: CodePlace::new(1, 5),
                                    }),
                                    right: &*thirarena.alloc(ThirNode::Expr {
                                        expr: ThirExpr::Number(5),
                                        ty: thirtypearena.alloc(ThirType {
                                            tytype: ThirTypeKind::Normal("i32"),
                                            pos: CodePlace::new(1, 10),
                                        }),
                                        pos: CodePlace::new(1, 10),
                                    })
                                },
                                ty: thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("bool"),
                                    pos: CodePlace::new(1, 1),
                                }),
                                pos: CodePlace::new(1, 5),
                            }),
                            then: block,
                            elsebranch: None,
                        },
                        ty: thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Unit,
                            pos: CodePlace::new(1, 14),
                        }),
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                })],
                Vec::new(),
                vec![None, Some(block)]
            )
        );
    }

    #[test]
    fn lower_to_thir_test14() {
        let tokens = lexer(b"(1, 2, 3);").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Tuple(vec![
                            thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(1),
                                ty: thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 2)
                                }),
                                pos: CodePlace::new(1, 2)
                            }),
                            thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(2),
                                ty: thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 5)
                                }),
                                pos: CodePlace::new(1, 5)
                            }),
                            thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(3),
                                ty: thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 8)
                                }),
                                pos: CodePlace::new(1, 8)
                            }),
                        ]),
                        ty: thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Tuple(vec![
                                thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 2)
                                }),
                                thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 5)
                                }),
                                thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 8)
                                }),
                            ]),
                            pos: CodePlace::new(1, 2),
                        }),
                        pos: CodePlace::new(1, 2),
                    })),
                    pos: CodePlace::new(1, 1),
                })],
                Vec::new(),
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test15() {
        let tokens = lexer(b"const x: (i32, u64, u47) = (1, 2, 3);").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let ty1 = thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 11),
        });
        let ty2 = thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u64"),
            pos: CodePlace::new(1, 16),
        });
        let ty3 = thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u47"),
            pos: CodePlace::new(1, 21),
        });
        let varty = thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Tuple(vec![ty1, ty2, ty3]),
            pos: CodePlace::new(1, 10),
        });
        let tuplety = thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Tuple(vec![ty1, ty2, ty3]),
            pos: CodePlace::new(1, 29),
        });
        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: varty,
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Tuple(vec![
                        thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(1),
                            ty: ty1,
                            pos: CodePlace::new(1, 29),
                        }),
                        thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(2),
                            ty: ty2,
                            pos: CodePlace::new(1, 32),
                        }),
                        thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(3),
                            ty: ty3,
                            pos: CodePlace::new(1, 35),
                        }),
                    ]),
                    ty: tuplety,
                    pos: CodePlace::new(1, 29),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(thir, (vec![vardecl], vec![Some(vardecl)], vec![None]));
    }

    #[test]
    fn lower_to_thir_test16() {
        let tokens = lexer(b"while (1 == 1) {}").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let body = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(Vec::new()),
            ty: &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, 17),
            }),
            pos: CodePlace::new(1, 17),
        });

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::While {
                        cond: &*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Binary {
                                op: "==".to_string(),
                                left: &*thirarena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::Number(1),
                                    ty: &*thirtypearena.alloc(ThirType {
                                        tytype: ThirTypeKind::Normal("i32"),
                                        pos: CodePlace::new(1, 8),
                                    }),
                                    pos: CodePlace::new(1, 8),
                                }),
                                right: &*thirarena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::Number(1),
                                    ty: &*thirtypearena.alloc(ThirType {
                                        tytype: ThirTypeKind::Normal("i32"),
                                        pos: CodePlace::new(1, 13),
                                    }),
                                    pos: CodePlace::new(1, 13),
                                }),
                            },
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("bool"),
                                pos: CodePlace::new(1, 1),
                            }),
                            pos: CodePlace::new(1, 8),
                        }),
                        body: body,
                    },
                    pos: CodePlace::new(1, 1),
                })],
                Vec::new(),
                vec![None, Some(body)]
            )
        );
    }

    #[test]
    fn lower_to_thir_test17() {
        let tokens = lexer(b"return 5;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Return(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(5),
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("i32"),
                                pos: CodePlace::new(1, 8),
                            }),
                            pos: CodePlace::new(1, 8),
                        })),
                        ty: &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Never,
                            pos: CodePlace::new(1, 1),
                        }),
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                })],
                Vec::new(),
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test18() {
        let tokens = lexer(b"pub fn x(a: T) -> u64 generic T {return 5;}").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let block = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(vec![&*thirarena.alloc(ThirNode::Stmt {
                stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Return(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Number(5),
                        ty: &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("i32"),
                            pos: CodePlace::new(1, 41),
                        }),
                        pos: CodePlace::new(1, 41),
                    })),
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Never,
                        pos: CodePlace::new(1, 34),
                    }),
                    pos: CodePlace::new(1, 34),
                })),
                pos: CodePlace::new(1, 34),
            })]),
            ty: &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, 34),
            }),
            pos: CodePlace::new(1, 34),
        });
        let fncdecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::FunctionDefinition {
                name: "x",
                arguments: vec![(
                    "a",
                    &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("T"),
                        pos: CodePlace::new(1, 13),
                    }),
                )],
                returntype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("u64"),
                    pos: CodePlace::new(1, 19),
                }),
                body: block,
                ispublic: true,
                generics: vec![("T", Vec::new())],
            },
            pos: CodePlace::new(1, 5),
        });

        assert_eq!(
            thir,
            (
                vec![fncdecl],
                vec![Some(fncdecl), Some(fncdecl)],
                vec![None, Some(fncdecl), Some(block)]
            )
        );
    }

    #[test]
    fn lower_to_thir_test19() {
        let tokens = lexer(b"fn x() -> i32 {return true;}").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir_err = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap_err();

        assert_eq!(
            thir_err,
            vec![(
                HirToThirLoweringError::TypeMismatch {
                    expected: format!(
                        "{}",
                        &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("i32"),
                            pos: CodePlace::new(1, 11)
                        })
                    ),
                    found: format!(
                        "{}",
                        &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("bool"),
                            pos: CodePlace::new(1, 23)
                        })
                    ),
                    secondarypos: CodePlace::new(1, 11),
                },
                CodePlace::new(1, 23)
            )]
        );
    }

    #[test]
    fn lower_to_thir_test20() {
        let tokens = lexer(b"defer 5;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::Defer(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Number(5),
                        ty: &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("i32"),
                            pos: CodePlace::new(1, 7),
                        }),
                        pos: CodePlace::new(1, 7),
                    })),
                    pos: CodePlace::new(1, 1),
                })],
                Vec::new(),
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test21() {
        let tokens = lexer(b"struct X generic T: i32, u64 { a: T; fn greet(self*) {} }").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let methodbody = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(Vec::new()),
            ty: &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, 55),
            }),
            pos: CodePlace::new(1, 55),
        });
        let methoddecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::FunctionDefinition {
                name: "greet",
                arguments: vec![(
                    "self",
                    &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Pointer(&*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("self"),
                            pos: CodePlace::new(1, 47),
                        })),
                        pos: CodePlace::new(1, 47),
                    }),
                )],
                returntype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Unit,
                    pos: CodePlace::new(1, 38),
                }),
                body: methodbody,
                ispublic: false,
                generics: Vec::new(),
            },
            pos: CodePlace::new(1, 38),
        });
        let structdecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Struct {
                name: "X",
                fields: vec![(
                    "a",
                    &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("T"),
                        pos: CodePlace::new(1, 35),
                    }),
                    false,
                )],
                methods: vec![methoddecl],
                overloads: Vec::new(),
                ispublic: false,
                generics: vec![(
                    "T",
                    vec![
                        &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("i32"),
                            pos: CodePlace::new(1, 21),
                        }),
                        &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("u64"),
                            pos: CodePlace::new(1, 26),
                        }),
                    ],
                )],
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(
            thir,
            (
                vec![structdecl],
                vec![Some(structdecl), Some(methoddecl), Some(methoddecl)],
                vec![None, Some(methoddecl), Some(methodbody)]
            )
        );
    }

    #[test]
    fn lower_to_thir_test22() {
        let tokens = lexer(b"mut x: u64 = 5; x++; ++x; x--; --x;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let varty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u64"),
            pos: CodePlace::new(1, 8),
        });
        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Mut {
                name: "x",
                vartype: varty,
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Number(5),
                    ty: varty,
                    pos: CodePlace::new(1, 14),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(
            thir,
            (
                vec![
                    vardecl,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::IncrementPostfix(&*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Variable(0),
                                ty: varty,
                                pos: CodePlace::new(1, 17)
                            })),
                            ty: varty,
                            pos: CodePlace::new(1, 18)
                        })),
                        pos: CodePlace::new(1, 17)
                    }),
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::IncrementPrefix(&*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Variable(0),
                                ty: varty,
                                pos: CodePlace::new(1, 24)
                            })),
                            ty: varty,
                            pos: CodePlace::new(1, 22)
                        })),
                        pos: CodePlace::new(1, 22)
                    }),
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::DecrementPostfix(&*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Variable(0),
                                ty: varty,
                                pos: CodePlace::new(1, 27)
                            })),
                            ty: varty,
                            pos: CodePlace::new(1, 28)
                        })),
                        pos: CodePlace::new(1, 27)
                    }),
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::DecrementPrefix(&*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Variable(0),
                                ty: varty,
                                pos: CodePlace::new(1, 34)
                            })),
                            ty: varty,
                            pos: CodePlace::new(1, 32)
                        })),
                        pos: CodePlace::new(1, 32)
                    }),
                ],
                vec![Some(vardecl)],
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test23() {
        let tokens = lexer(b"struct X { operator +(self*, other: X) -> X {} }").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let overloadbody = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(Vec::new()),
            ty: &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, 46),
            }),
            pos: CodePlace::new(1, 46),
        });
        let overloaddecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Overload {
                op: "+",
                selfarg: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Pointer(&*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("self"),
                        pos: CodePlace::new(1, 23),
                    })),
                    pos: CodePlace::new(1, 23),
                }),
                other: Some((
                    "other",
                    &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("X"),
                        pos: CodePlace::new(1, 37),
                    }),
                )),
                returntype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("X"),
                    pos: CodePlace::new(1, 43),
                }),
                block: overloadbody,
                ispublic: false,
            },
            pos: CodePlace::new(1, 21),
        });
        let structdecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Struct {
                name: "X",
                fields: Vec::new(),
                methods: Vec::new(),
                overloads: vec![overloaddecl],
                ispublic: false,
                generics: Vec::new(),
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(
            thir,
            (
                vec![structdecl],
                vec![
                    Some(structdecl),
                    Some(overloaddecl),
                    Some(overloaddecl),
                    Some(overloaddecl)
                ],
                vec![
                    None,
                    Some(overloaddecl),
                    Some(overloaddecl),
                    Some(overloadbody)
                ]
            )
        );
    }

    #[test]
    fn lower_to_thir_test24() {
        let tokens = lexer(b"panic 5; free 5;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let integertype_creator = |col: usize| {
            &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("i32"),
                pos: CodePlace::new(1, col),
            })
        };

        assert_eq!(
            thir,
            (
                vec![
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Panic(&*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(5),
                                ty: integertype_creator(7),
                                pos: CodePlace::new(1, 7),
                            })),
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Never,
                                pos: CodePlace::new(1, 1),
                            }),
                            pos: CodePlace::new(1, 1),
                        })),
                        pos: CodePlace::new(1, 1),
                    }),
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Free(&*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(5),
                                ty: integertype_creator(15),
                                pos: CodePlace::new(1, 15),
                            })),
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Unit,
                                pos: CodePlace::new(1, 10),
                            }),
                            pos: CodePlace::new(1, 10),
                        })),
                        pos: CodePlace::new(1, 10),
                    })
                ],
                Vec::new(),
                vec![None,]
            )
        );
    }

    #[test]
    fn lower_to_thir_test25() {
        let tokens = lexer(
            b"enum X: u64 { OFF = 50, ON fn greet(self*) {} operator +(self*, other: X) -> X { return other; }}",
        )
        .unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let methodbody = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(Vec::new()),
            ty: &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, 45),
            }),
            pos: CodePlace::new(1, 45),
        });
        let methoddecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::FunctionDefinition {
                name: "greet",
                arguments: vec![(
                    "self",
                    &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Pointer(&*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("self"),
                            pos: CodePlace::new(1, 37),
                        })),
                        pos: CodePlace::new(1, 37),
                    }),
                )],
                returntype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Unit,
                    pos: CodePlace::new(1, 28),
                }),
                body: methodbody,
                ispublic: false,
                generics: Vec::new(),
            },
            pos: CodePlace::new(1, 28),
        });
        let overloadbody = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(vec![&*thirarena.alloc(ThirNode::Stmt {
                stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Return(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Variable(5),
                        ty: &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("X"),
                            pos: CodePlace::new(1, 72),
                        }),
                        pos: CodePlace::new(1, 89),
                    })),
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Never,
                        pos: CodePlace::new(1, 82),
                    }),
                    pos: CodePlace::new(1, 82),
                })),
                pos: CodePlace::new(1, 82),
            })]),
            ty: &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, 82),
            }),
            pos: CodePlace::new(1, 82),
        });
        let overloaddecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Overload {
                op: "+",
                selfarg: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Pointer(&*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("self"),
                        pos: CodePlace::new(1, 58),
                    })),
                    pos: CodePlace::new(1, 58),
                }),
                other: Some((
                    "other",
                    &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("X"),
                        pos: CodePlace::new(1, 72),
                    }),
                )),
                returntype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("X"),
                    pos: CodePlace::new(1, 78),
                }),
                block: overloadbody,
                ispublic: false,
            },
            pos: CodePlace::new(1, 56),
        });
        let enumdecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Enum {
                enumname: "X",
                enumtype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("u64"),
                    pos: CodePlace::new(1, 9),
                }),
                fields: vec![
                    (
                        "OFF",
                        Some(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(50),
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("u64"),
                                pos: CodePlace::new(1, 9),
                            }),
                            pos: CodePlace::new(1, 21),
                        })),
                    ),
                    ("ON", None),
                ],
                methods: vec![methoddecl],
                overloads: vec![overloaddecl],
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(
            thir,
            (
                vec![enumdecl],
                vec![
                    Some(enumdecl),
                    Some(methoddecl),
                    Some(methoddecl),
                    Some(overloaddecl),
                    Some(overloaddecl),
                    Some(overloaddecl)
                ],
                vec![
                    None,
                    Some(methoddecl),
                    Some(overloaddecl),
                    Some(overloaddecl),
                    Some(methodbody),
                    Some(overloadbody),
                ]
            )
        );
    }

    #[test]
    fn lower_to_thir_test26() {
        let tokens = lexer(
            b"X { a: 5, b: \"asura\", c: 5 }; struct X generic T: string, u16 { a: u64; b: T; c: T; }",
        )
        .unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let genericty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("T"),
            pos: CodePlace::new(1, 31),
        });
        let genericty1 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("string"),
            pos: CodePlace::new(1, 51),
        });
        let genericty2 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u16"),
            pos: CodePlace::new(1, 59),
        });
        let structdecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Struct {
                name: "X",
                fields: vec![
                    (
                        "a",
                        &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("u64"),
                            pos: CodePlace::new(1, 68),
                        }),
                        false,
                    ),
                    (
                        "b",
                        &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("T"),
                            pos: CodePlace::new(1, 76),
                        }),
                        false,
                    ),
                    (
                        "c",
                        &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("T"),
                            pos: CodePlace::new(1, 82),
                        }),
                        false,
                    ),
                ],
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: false,
                generics: vec![("T", vec![genericty1, genericty2])],
            },
            pos: CodePlace::new(1, 31),
        });

        assert_eq!(
            thir,
            (
                vec![
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::StructObj {
                                structobj: 0,
                                fields: vec![
                                    (
                                        "a",
                                        &*thirarena.alloc(ThirNode::Expr {
                                            expr: ThirExpr::Number(5),
                                            ty: &*thirtypearena.alloc(ThirType {
                                                tytype: ThirTypeKind::Normal("u64"),
                                                pos: CodePlace::new(1, 68)
                                            }),
                                            pos: CodePlace::new(1, 8)
                                        }),
                                        None
                                    ),
                                    (
                                        "b",
                                        &*thirarena.alloc(ThirNode::Expr {
                                            expr: ThirExpr::StrLiteral(Cow::Borrowed(b"asura")),
                                            ty: &*thirtypearena.alloc(ThirType {
                                                tytype: ThirTypeKind::Normal("string"),
                                                pos: CodePlace::new(1, 14)
                                            }),
                                            pos: CodePlace::new(1, 14)
                                        }),
                                        Some(0),
                                    ),
                                    (
                                        "c",
                                        &*thirarena.alloc(ThirNode::Expr {
                                            expr: ThirExpr::Number(5),
                                            ty: &*thirtypearena.alloc(ThirType {
                                                tytype: ThirTypeKind::Normal("i32"),
                                                pos: CodePlace::new(1, 26)
                                            }),
                                            pos: CodePlace::new(1, 26)
                                        }),
                                        Some(1),
                                    )
                                ],
                            },
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Generic {
                                    genericname: "X",
                                    generictype: vec![genericty],
                                },
                                pos: CodePlace::new(1, 31),
                            }),
                            pos: CodePlace::new(1, 3),
                        })),
                        pos: CodePlace::new(1, 1),
                    }),
                    structdecl,
                ],
                vec![Some(structdecl),],
                vec![None,]
            )
        );
    }

    #[test]
    fn lower_to_thir_test27() {
        let tokens = lexer(b"struct X {} new X; local new X {};").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let structdecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Struct {
                name: "X",
                fields: Vec::new(),
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: false,
                generics: Vec::new(),
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(
            thir,
            (
                vec![
                    structdecl,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::New {
                                islocal: false,
                                ty: Either::Left(&*thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("X"),
                                    pos: CodePlace::new(1, 17),
                                })),
                            },
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Pointer(&*thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("X"),
                                    pos: CodePlace::new(1, 17),
                                })),
                                pos: CodePlace::new(1, 13),
                            }),
                            pos: CodePlace::new(1, 13),
                        })),
                        pos: CodePlace::new(1, 13),
                    }),
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::New {
                                islocal: true,
                                ty: Either::Right(&*thirarena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::StructObj {
                                        structobj: 0,
                                        fields: Vec::new(),
                                    },
                                    ty: &*thirtypearena.alloc(ThirType {
                                        tytype: ThirTypeKind::Normal("X"),
                                        pos: CodePlace::new(1, 1),
                                    }),
                                    pos: CodePlace::new(1, 32),
                                })),
                            },
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Pointer(&*thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("X"),
                                    pos: CodePlace::new(1, 1),
                                })),
                                pos: CodePlace::new(1, 20),
                            }),
                            pos: CodePlace::new(1, 20),
                        })),
                        pos: CodePlace::new(1, 20),
                    })
                ],
                vec![Some(structdecl),],
                vec![None,]
            )
        );
    }

    #[test]
    fn lower_to_thir_test28() {
        let tokens = lexer(b"x(5); fn x(a: i32) -> i32 { return a; }").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let returntype = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 23),
        });
        let argty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 15),
        });
        let body = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(vec![&*thirarena.alloc(ThirNode::Stmt {
                stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Return(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Variable(1),
                        ty: argty,
                        pos: CodePlace::new(1, 36),
                    })),
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Never,
                        pos: CodePlace::new(1, 29),
                    }),
                    pos: CodePlace::new(1, 29),
                })),
                pos: CodePlace::new(1, 29),
            })]),
            ty: &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, 29),
            }),
            pos: CodePlace::new(1, 29),
        });
        let fncdecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::FunctionDefinition {
                name: "x",
                arguments: vec![("a", argty)],
                returntype: returntype,
                body: body,
                ispublic: false,
                generics: Vec::new(),
            },
            pos: CodePlace::new(1, 7),
        });

        assert_eq!(
            thir,
            (
                vec![
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Call {
                                func: &*thirarena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::Variable(0),
                                    ty: &*thirtypearena.alloc(ThirType {
                                        tytype: ThirTypeKind::FunctionPointer {
                                            returntype: &*thirtypearena.alloc(ThirType {
                                                tytype: ThirTypeKind::Normal("i32"),
                                                pos: CodePlace::new(1, 23),
                                            }),
                                            parameters: vec![&*thirtypearena.alloc(ThirType {
                                                tytype: ThirTypeKind::Normal("i32"),
                                                pos: CodePlace::new(1, 15),
                                            })],
                                        },
                                        pos: CodePlace::new(1, 7),
                                    }),
                                    pos: CodePlace::new(1, 1),
                                }),
                                args: vec![&*thirarena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::Number(5),
                                    ty: &*thirtypearena.alloc(ThirType {
                                        tytype: ThirTypeKind::Normal("i32"),
                                        pos: CodePlace::new(1, 3)
                                    }),
                                    pos: CodePlace::new(1, 3),
                                })],
                            },
                            ty: returntype,
                            pos: CodePlace::new(1, 2),
                        })),
                        pos: CodePlace::new(1, 1),
                    }),
                    fncdecl,
                ],
                vec![Some(fncdecl), Some(fncdecl)],
                vec![None, Some(fncdecl), Some(body)]
            )
        );
    }

    #[test]
    fn lower_to_thir_test29() {
        let tokens = lexer(b"enum X: u64 { operator +(self*) {}}").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let overloadbody = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(Vec::new()),
            ty: &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, 34),
            }),
            pos: CodePlace::new(1, 34),
        });
        let overloaddecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Overload {
                op: "+",
                selfarg: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Pointer(&*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("self"),
                        pos: CodePlace::new(1, 26),
                    })),
                    pos: CodePlace::new(1, 26),
                }),
                other: None,
                returntype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Unit,
                    pos: CodePlace::new(1, 24),
                }),
                block: overloadbody,
                ispublic: false,
            },
            pos: CodePlace::new(1, 24),
        });
        let enumdecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Enum {
                enumname: "X",
                enumtype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("u64"),
                    pos: CodePlace::new(1, 9),
                }),
                fields: Vec::new(),
                methods: Vec::new(),
                overloads: vec![overloaddecl],
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(
            thir,
            (
                vec![enumdecl],
                vec![Some(enumdecl), Some(overloaddecl), Some(overloaddecl),],
                vec![
                    None,
                    Some(overloaddecl),
                    Some(overloaddecl),
                    Some(overloadbody),
                ]
            )
        );
    }

    #[test]
    fn lower_to_thir_test30() {
        let tokens = lexer(b"const x: [_]u8 = [1, 2, 3]; const x: [_]u64 = [];").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let integerty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u8"),
            pos: CodePlace::new(1, 13),
        });
        let integerty2 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u64"),
            pos: CodePlace::new(1, 41),
        });
        let arrayty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Array {
                size: None,
                arrtype: integerty,
            },
            pos: CodePlace::new(1, 10),
        });
        let arrayty2 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Array {
                size: None,
                arrtype: integerty2,
            },
            pos: CodePlace::new(1, 38),
        });
        let vardecl1 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Array {
                        size: None,
                        arrtype: integerty,
                    },
                    pos: CodePlace::new(1, 10),
                }),
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Array(vec![
                        &*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(1),
                            ty: integerty,
                            pos: CodePlace::new(1, 19),
                        }),
                        &*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(2),
                            ty: integerty,
                            pos: CodePlace::new(1, 22),
                        }),
                        &*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(3),
                            ty: integerty,
                            pos: CodePlace::new(1, 25),
                        }),
                    ]),
                    ty: arrayty,
                    pos: CodePlace::new(1, 18),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let vardecl2 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: arrayty2,
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Array(Vec::new()),
                    ty: arrayty2,
                    pos: CodePlace::new(1, 47),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 29),
        });

        assert_eq!(
            thir,
            (
                vec![vardecl1, vardecl2],
                vec![Some(vardecl1), Some(vardecl2)],
                vec![None,]
            )
        );
    }

    #[test]
    fn lower_to_thir_test31() {
        let tokens = lexer(b"const x: [_]u8 = [1, 2, 3]; const slice: [:]u8 = x[1..3];").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let integerty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u8"),
            pos: CodePlace::new(1, 13),
        });
        let integerty2 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 52),
        });
        let integerty3 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 55),
        });
        let integerty4 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u8"),
            pos: CodePlace::new(1, 45),
        });
        let arrayty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Array {
                size: None,
                arrtype: integerty,
            },
            pos: CodePlace::new(1, 10),
        });
        let slicety = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Slice(integerty4),
            pos: CodePlace::new(1, 42),
        });
        let vardecl1 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Array {
                        size: None,
                        arrtype: integerty,
                    },
                    pos: CodePlace::new(1, 10),
                }),
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Array(vec![
                        &*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(1),
                            ty: integerty,
                            pos: CodePlace::new(1, 19),
                        }),
                        &*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(2),
                            ty: integerty,
                            pos: CodePlace::new(1, 22),
                        }),
                        &*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(3),
                            ty: integerty,
                            pos: CodePlace::new(1, 25),
                        }),
                    ]),
                    ty: arrayty,
                    pos: CodePlace::new(1, 18),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let vardecl2 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "slice",
                vartype: slicety,
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Slice {
                        obj: &*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Variable(0),
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Array {
                                    size: None,
                                    arrtype: integerty,
                                },
                                pos: CodePlace::new(1, 10),
                            }),
                            pos: CodePlace::new(1, 50),
                        }),
                        start: Some(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(1),
                            ty: integerty2,
                            pos: CodePlace::new(1, 52),
                        })),
                        end: Some(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Number(3),
                            ty: integerty3,
                            pos: CodePlace::new(1, 55),
                        })),
                        inclusive: false,
                    },
                    ty: slicety,
                    pos: CodePlace::new(1, 55),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 29),
        });

        assert_eq!(
            thir,
            (
                vec![vardecl1, vardecl2],
                vec![Some(vardecl1), Some(vardecl2)],
                vec![None,]
            )
        );
    }

    //    #[test]
    //    fn lower_to_thir_test32() {
    //        let tokens = lexer(b"const x: [_]u8 = [1, 2, 3]; x[0]; x[..][0];").unwrap();
    //        let astarena = Arena::new();
    //        let asts = parse(&astarena, &tokens).unwrap();
    //        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
    //        let hirarena = Arena::new();
    //        let (hir, hirdefinitions, hirscopes) = asttohir(
    //            &hirarena,
    //            &asts,
    //            &mut symtable,
    //            &mut definitions,
    //            &mut scopetable,
    //        )
    //        .unwrap();
    //        let thirarena = Arena::new();
    //        let thirtypearena = Arena::new();
    //        let thir = hirtothir(
    //            &thirarena,
    //            &thirtypearena,
    //            &hir,
    //            &symtable,
    //            &hirdefinitions,
    //            &hirscopes,
    //        )
    //        .unwrap();
    //        let integerty = &*thirtypearena.alloc(ThirType {
    //            tytype: ThirTypeKind::Normal("u8"),
    //            pos: CodePlace::new(1, 13),
    //        });
    //        let integerty2 = &*thirtypearena.alloc(ThirType {
    //            tytype: ThirTypeKind::Normal("i32"),
    //            pos: CodePlace::new(1, 31),
    //        });
    //        let integerty3 = &*thirtypearena.alloc(ThirType {
    //            tytype: ThirTypeKind::Normal("i32"),
    //            pos: CodePlace::new(1, 41),
    //        });
    //        let arrayty = &*thirtypearena.alloc(ThirType {
    //            tytype: ThirTypeKind::Array {
    //                size: None,
    //                arrtype: integerty,
    //            },
    //            pos: CodePlace::new(1, 10),
    //        });
    //        let vardecl1 = &*thirarena.alloc(ThirNode::Stmt {
    //            stmt: ThirStmt::Const {
    //                name: "x",
    //                vartype: &*thirtypearena.alloc(ThirType {
    //                    tytype: ThirTypeKind::Array {
    //                        size: None,
    //                        arrtype: integerty,
    //                    },
    //                    pos: CodePlace::new(1, 10),
    //                }),
    //                value: Some(&*thirarena.alloc(ThirNode::Expr {
    //                    expr: ThirExpr::Array(vec![
    //                        &*thirarena.alloc(ThirNode::Expr {
    //                            expr: ThirExpr::Number(1),
    //                            ty: integerty,
    //                            pos: CodePlace::new(1, 19),
    //                        }),
    //                        &*thirarena.alloc(ThirNode::Expr {
    //                            expr: ThirExpr::Number(2),
    //                            ty: integerty,
    //                            pos: CodePlace::new(1, 22),
    //                        }),
    //                        &*thirarena.alloc(ThirNode::Expr {
    //                            expr: ThirExpr::Number(3),
    //                            ty: integerty,
    //                            pos: CodePlace::new(1, 25),
    //                        }),
    //                    ]),
    //                    ty: arrayty,
    //                    pos: CodePlace::new(1, 18),
    //                })),
    //                ispublic: false,
    //            },
    //            pos: CodePlace::new(1, 1),
    //        });

    //     assert_eq!(
    //         thir,
    //         (
    //             vec![
    //                 vardecl1,
    //                 &*thirarena.alloc(ThirNode::Stmt {
    //                     stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
    //                         expr: ThirExpr::Index {
    //                             obj: &*thirarena.alloc(ThirNode::Expr {
    //                                 expr: ThirExpr::Variable(0),
    //                                 ty: arrayty,
    //                                 pos: CodePlace::new(1, 29),
    //                             }),
    //                             index: &*thirarena.alloc(ThirNode::Expr {
    //                                 expr: ThirExpr::Number(0),
    //                                 ty: integerty2,
    //                                 pos: CodePlace::new(1, 31),
    //                             }),
    //                         },
    //                         ty: integerty,
    //                         pos: CodePlace::new(1, 31),
    //                     })),
    //                     pos: CodePlace::new(1, 29),
    //                 }),
    //                 &*thirarena.alloc(ThirNode::Stmt {
    //                     stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
    //                         expr: ThirExpr::Index {
    //                             obj: &*thirarena.alloc(ThirNode::Expr {
    //                                 expr: ThirExpr::Slice {
    //                                     obj: &*thirarena.alloc(ThirNode::Expr {
    //                                         expr: ThirExpr::Variable(0),
    //                                         ty: arrayty,
    //                                         pos: CodePlace::new(1, 35),
    //                                     }),
    //                                     start: None,
    //                                     end: None,
    //                                     inclusive: false,
    //                                 },
    //                                 ty: &*thirtypearena.alloc(ThirType {
    //                                     tytype: ThirTypeKind::Slice(integerty),
    //                                     pos: CodePlace::new(1, 39),
    //                                 }),
    //                                 pos: CodePlace::new(1, 39),
    //                             }),
    //                             index: &*thirarena.alloc(ThirNode::Expr {
    //                                 expr: ThirExpr::Number(0),
    //                                 ty: integerty3,
    //                                 pos: CodePlace::new(1, 41),
    //                             }),
    //                         },
    //                         ty: integerty,
    //                         pos: CodePlace::new(1, 41),
    //                     })),
    //                     pos: CodePlace::new(1, 35),
    //                 })
    //             ],
    //             vec![Some(vardecl1)],
    //             vec![None,]
    //         )
    //     );
    // }

    #[test]
    fn lower_to_thir_test33() {
        let tokens = lexer(b"const a: u8 = 5; &a;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let integerty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u8"),
            pos: CodePlace::new(1, 10),
        });
        let vardecl1 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "a",
                vartype: integerty,
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Number(5),
                    ty: integerty,
                    pos: CodePlace::new(1, 15),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(
            thir,
            (
                vec![
                    vardecl1,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Reference(&*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Variable(0),
                                ty: integerty,
                                pos: CodePlace::new(1, 19),
                            })),
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Pointer(integerty),
                                pos: CodePlace::new(1, 18),
                            }),
                            pos: CodePlace::new(1, 18),
                        })),
                        pos: CodePlace::new(1, 18),
                    }),
                ],
                vec![Some(vardecl1)],
                vec![None,]
            )
        );
    }

    #[test]
    fn lower_to_thir_test34() {
        let tokens = lexer(b"const a: u8 = 5; const b: u8* = move &a;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let integerty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u8"),
            pos: CodePlace::new(1, 10),
        });
        let pointerty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Pointer(&*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("u8"),
                pos: CodePlace::new(1, 27),
            })),
            pos: CodePlace::new(1, 27),
        });
        let vardecl1 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "a",
                vartype: integerty,
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Number(5),
                    ty: integerty,
                    pos: CodePlace::new(1, 15),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let vardecl2 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "b",
                vartype: pointerty,
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Move(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Reference(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Variable(0),
                            ty: integerty,
                            pos: CodePlace::new(1, 39),
                        })),
                        ty: pointerty,
                        pos: CodePlace::new(1, 38),
                    })),
                    ty: pointerty,
                    pos: CodePlace::new(1, 33),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 18),
        });

        assert_eq!(
            thir,
            (
                vec![vardecl1, vardecl2,],
                vec![Some(vardecl1), Some(vardecl2)],
                vec![None,]
            )
        );
    }

    #[test]
    fn lower_to_thir_test35() {
        let tokens = lexer(
            b"struct X { a: i32; } enum A: u64 { field } const a: A; const b: X; b.a; a.field; const c: X* = &b; c->a;",
        )
        .unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let structdecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Struct {
                name: "X",
                fields: vec![(
                    "a",
                    &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("i32"),
                        pos: CodePlace::new(1, 15),
                    }),
                    false,
                )],
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: false,
                generics: Vec::new(),
            },
            pos: CodePlace::new(1, 1),
        });
        let enumdecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Enum {
                enumname: "A",
                enumtype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("u64"),
                    pos: CodePlace::new(1, 30),
                }),
                fields: vec![("field", None)],
                methods: Vec::new(),
                overloads: Vec::new(),
                ispublic: false,
            },
            pos: CodePlace::new(1, 22),
        });
        let vardecl1 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "a",
                vartype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("A"),
                    pos: CodePlace::new(1, 53),
                }),
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 44),
        });
        let vardecl2 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "b",
                vartype: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("X"),
                    pos: CodePlace::new(1, 65),
                }),
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 56),
        });
        let varty3_2 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("X"),
            pos: CodePlace::new(1, 91),
        });
        let varty3_3 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("X"),
            pos: CodePlace::new(1, 65),
        });
        let varty3 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Pointer(varty3_2),
            pos: CodePlace::new(1, 91),
        });
        let vardecl3 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "c",
                vartype: varty3,
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Reference(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Variable(3),
                        ty: varty3_3,
                        pos: CodePlace::new(1, 97),
                    })),
                    ty: varty3,
                    pos: CodePlace::new(1, 96),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 82),
        });

        assert_eq!(
            thir,
            (
                vec![
                    structdecl,
                    enumdecl,
                    vardecl1,
                    vardecl2,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Member {
                                obj: &*thirarena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::Variable(3),
                                    ty: &*thirtypearena.alloc(ThirType {
                                        tytype: ThirTypeKind::Normal("X"),
                                        pos: CodePlace::new(1, 65)
                                    }),
                                    pos: CodePlace::new(1, 68),
                                }),
                                field: "a",
                                dereferencing: false,
                            },
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("i32"),
                                pos: CodePlace::new(1, 15)
                            }),
                            pos: CodePlace::new(1, 70)
                        })),
                        pos: CodePlace::new(1, 68)
                    }),
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Member {
                                obj: &*thirarena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::Variable(2),
                                    ty: &*thirtypearena.alloc(ThirType {
                                        tytype: ThirTypeKind::Normal("A"),
                                        pos: CodePlace::new(1, 53)
                                    }),
                                    pos: CodePlace::new(1, 73),
                                }),
                                field: "field",
                                dereferencing: false,
                            },
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("u64"),
                                pos: CodePlace::new(1, 30)
                            }),
                            pos: CodePlace::new(1, 75)
                        })),
                        pos: CodePlace::new(1, 73)
                    }),
                    vardecl3,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Member {
                                obj: &*thirarena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::Variable(4),
                                    ty: varty3,
                                    pos: CodePlace::new(1, 100),
                                }),
                                field: "a",
                                dereferencing: true,
                            },
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Normal("i32"),
                                pos: CodePlace::new(1, 15)
                            }),
                            pos: CodePlace::new(1, 103)
                        })),
                        pos: CodePlace::new(1, 100)
                    }),
                ],
                vec![
                    Some(structdecl),
                    Some(enumdecl),
                    Some(vardecl1),
                    Some(vardecl2),
                    Some(vardecl3),
                ],
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test36() {
        let tokens = lexer(b"1 < 5;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Binary {
                            op: "<".to_string(),
                            left: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(1),
                                ty: &*thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 1),
                                }),
                                pos: CodePlace::new(1, 1),
                            }),
                            right: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(5),
                                ty: &*thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("i32"),
                                    pos: CodePlace::new(1, 5),
                                }),
                                pos: CodePlace::new(1, 5),
                            }),
                        },
                        ty: &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Normal("bool"),
                            pos: CodePlace::new(1, 1),
                        }),
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                }),],
                Vec::new(),
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test37() {
        let tokens = lexer(b"if (true) {} else {}").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let thenbranch = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(Vec::new()),
            ty: &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, 12),
            }),
            pos: CodePlace::new(1, 12),
        });
        let elsebranch = Some(&*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(Vec::new()),
            ty: &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, 20),
            }),
            pos: CodePlace::new(1, 20),
        }));

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::If {
                            condition: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Boolean(true),
                                ty: &*thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("bool"),
                                    pos: CodePlace::new(1, 1),
                                }),
                                pos: CodePlace::new(1, 5),
                            }),
                            then: thenbranch,
                            elsebranch: elsebranch,
                        },
                        ty: &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Unit,
                            pos: CodePlace::new(1, 12),
                        }),
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                }),],
                Vec::new(),
                vec![None, Some(thenbranch), elsebranch]
            )
        );
    }

    #[test]
    fn lower_to_thir_test38() {
        let tokens = lexer(b"fn x(a: T) -> T generic T { return a; } x(true);").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let returntype = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::GenericTypeNum {
                id: 0,
                limits: Vec::new(),
            },
            pos: CodePlace::new(1, 36),
        });
        let returntype2 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Unit,
            pos: CodePlace::new(1, 29),
        });
        let returntype3 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::GenericTypeNum {
                id: 0,
                limits: Vec::new(),
            },
            pos: CodePlace::new(1, 1),
        });
        let body = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(vec![&*thirarena.alloc(ThirNode::Stmt {
                stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Return(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Variable(1),
                        ty: returntype,
                        pos: CodePlace::new(1, 36),
                    })),
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Never,
                        pos: CodePlace::new(1, 29),
                    }),
                    pos: CodePlace::new(1, 29),
                })),
                pos: CodePlace::new(1, 29),
            })]),
            ty: returntype2,
            pos: CodePlace::new(1, 29),
        });
        let functiondefinition = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::FunctionDefinition {
                name: "x",
                arguments: vec![(
                    "a",
                    &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("T"),
                        pos: CodePlace::new(1, 9),
                    }),
                )],
                returntype: returntype3,
                body: body,
                ispublic: false,
                generics: vec![("T", Vec::new())],
            },
            pos: CodePlace::new(1, 1),
        });
        let callargty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("bool"),
            pos: CodePlace::new(1, 43),
        });
        let genericty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("T"),
            pos: CodePlace::new(1, 9),
        });
        let callarg = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Boolean(true),
            ty: callargty,
            pos: CodePlace::new(1, 43),
        });

        assert_eq!(
            thir,
            (
                vec![
                    functiondefinition,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::GenericCall {
                                func: &*thirarena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::Variable(0),
                                    ty: &*thirtypearena.alloc(ThirType {
                                        tytype: ThirTypeKind::FunctionPointer {
                                            returntype: returntype3,
                                            parameters: vec![genericty],
                                        },
                                        pos: CodePlace::new(1, 1),
                                    }),
                                    pos: CodePlace::new(1, 41),
                                }),
                                args: vec![callarg,],
                                generics: vec![callargty],
                            },
                            ty: returntype3,
                            pos: CodePlace::new(1, 42),
                        })),
                        pos: CodePlace::new(1, 41),
                    }),
                ],
                vec![Some(functiondefinition), Some(functiondefinition)],
                vec![None, Some(functiondefinition), Some(body)]
            )
        );
    }

    #[test]
    fn lower_to_thir_test39() {
        let tokens = lexer(b"const a: i32* = &5; *a;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let intty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 10),
        });
        let varty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Pointer(intty),
            pos: CodePlace::new(1, 10),
        });
        let intty2 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 18),
        });
        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "a",
                vartype: varty,
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Reference(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Number(5),
                        ty: intty2,
                        pos: CodePlace::new(1, 18),
                    })),
                    ty: varty,
                    pos: CodePlace::new(1, 17),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(
            thir,
            (
                vec![
                    vardecl,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Dereference(&*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Variable(0),
                                ty: varty,
                                pos: CodePlace::new(1, 22),
                            })),
                            ty: intty,
                            pos: CodePlace::new(1, 21),
                        })),
                        pos: CodePlace::new(1, 21),
                    })
                ],
                vec![Some(vardecl)],
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test40() {
        let tokens =
            lexer(b"match (5) { 10 => (), 20, 30 => (), 40..=50 => (), _ => () }").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let unittype_creator = |x| {
            &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Unit,
                pos: CodePlace::new(1, x),
            })
        };
        let int_creator = |x| {
            &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("i32"),
                pos: CodePlace::new(1, x),
            })
        };

        assert_eq!(
            thir,
            (
                vec![&*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Match {
                            value: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(5),
                                ty: int_creator(8),
                                pos: CodePlace::new(1, 8),
                            }),
                            matches: vec![
                                (
                                    ThirMatchType::SingleMatch {
                                        matched: &*thirarena.alloc(ThirNode::Expr {
                                            expr: ThirExpr::Number(10),
                                            ty: int_creator(8),
                                            pos: CodePlace::new(1, 13),
                                        }),
                                        pos: CodePlace::new(1, 13),
                                    },
                                    &*thirarena.alloc(ThirNode::Expr {
                                        expr: ThirExpr::Tuple(Vec::new()),
                                        ty: unittype_creator(20),
                                        pos: CodePlace::new(1, 20),
                                    })
                                ),
                                (
                                    ThirMatchType::MultipleMatch {
                                        matched: vec![
                                            ThirMatchType::SingleMatch {
                                                matched: &*thirarena.alloc(ThirNode::Expr {
                                                    expr: ThirExpr::Number(20),
                                                    ty: int_creator(8),
                                                    pos: CodePlace::new(1, 23),
                                                }),
                                                pos: CodePlace::new(1, 23),
                                            },
                                            ThirMatchType::SingleMatch {
                                                matched: &*thirarena.alloc(ThirNode::Expr {
                                                    expr: ThirExpr::Number(30),
                                                    ty: int_creator(8),
                                                    pos: CodePlace::new(1, 27),
                                                }),
                                                pos: CodePlace::new(1, 27),
                                            }
                                        ],
                                        pos: CodePlace::new(1, 23),
                                    },
                                    &*thirarena.alloc(ThirNode::Expr {
                                        expr: ThirExpr::Tuple(Vec::new()),
                                        ty: unittype_creator(34),
                                        pos: CodePlace::new(1, 34),
                                    })
                                ),
                                (
                                    ThirMatchType::RangeMatch {
                                        begin: Some(&*thirarena.alloc(ThirNode::Expr {
                                            expr: ThirExpr::Number(40),
                                            ty: int_creator(8),
                                            pos: CodePlace::new(1, 37),
                                        })),
                                        end: Some(&*thirarena.alloc(ThirNode::Expr {
                                            expr: ThirExpr::Number(50),
                                            ty: int_creator(8),
                                            pos: CodePlace::new(1, 42),
                                        })),
                                        inclusive: true,
                                        pos: CodePlace::new(1, 37),
                                    },
                                    &*thirarena.alloc(ThirNode::Expr {
                                        expr: ThirExpr::Tuple(Vec::new()),
                                        ty: unittype_creator(49),
                                        pos: CodePlace::new(1, 49),
                                    })
                                ),
                                (
                                    ThirMatchType::AnyMatch(CodePlace::new(1, 52)),
                                    &*thirarena.alloc(ThirNode::Expr {
                                        expr: ThirExpr::Tuple(Vec::new()),
                                        ty: unittype_creator(58),
                                        pos: CodePlace::new(1, 58),
                                    })
                                )
                            ]
                        },
                        ty: unittype_creator(20),
                        pos: CodePlace::new(1, 1),
                    })),
                    pos: CodePlace::new(1, 1),
                })],
                Vec::new(),
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test41() {
        let tokens = lexer(b"const x: i32?; !x;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let intty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 10),
        });
        let varty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Optional(intty),
            pos: CodePlace::new(1, 10),
        });
        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: varty,
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(
            thir,
            (
                vec![
                    vardecl,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Unwrap(&*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Variable(0),
                                ty: varty,
                                pos: CodePlace::new(1, 17),
                            })),
                            ty: intty,
                            pos: CodePlace::new(1, 16),
                        })),
                        pos: CodePlace::new(1, 16),
                    })
                ],
                vec![Some(vardecl)],
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test42() {
        let tokens = lexer(b"const x: result<i32, string>; ?x;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let intty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 17),
        });
        let strty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("string"),
            pos: CodePlace::new(1, 22),
        });
        let varty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Generic {
                genericname: "result",
                generictype: vec![intty, strty],
            },
            pos: CodePlace::new(1, 10),
        });
        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: varty,
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });

        assert_eq!(
            thir,
            (
                vec![
                    vardecl,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::ErrUnwrap(&*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Variable(0),
                                ty: varty,
                                pos: CodePlace::new(1, 32),
                            })),
                            ty: strty,
                            pos: CodePlace::new(1, 31),
                        })),
                        pos: CodePlace::new(1, 31),
                    })
                ],
                vec![Some(vardecl)],
                vec![None]
            )
        );
    }

    #[test]
    fn lower_to_thir_test43() {
        let tokens =
            lexer(b"const x: i32?; attempt(x) { value(s) => s, null => {yield 5;} }").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let intty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 10),
        });
        let intty2 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 59),
        });
        let varty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Optional(intty),
            pos: CodePlace::new(1, 10),
        });
        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: varty,
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let vardecl2 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "s",
                vartype: intty,
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Unwrap(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Variable(0),
                        ty: varty,
                        pos: CodePlace::new(1, 24),
                    })),
                    ty: intty,
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 16),
        });
        let then = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(vec![
                vardecl2,
                &*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Yield(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Variable(1),
                            ty: intty,
                            pos: CodePlace::new(1, 41),
                        })),
                        ty: &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Never,
                            pos: CodePlace::new(1, 41),
                        }),
                        pos: CodePlace::new(1, 41),
                    })),
                    pos: CodePlace::new(1, 41),
                }),
            ]),
            ty: intty,
            pos: CodePlace::new(1, 16),
        });
        let then2 = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(vec![&*thirarena.alloc(ThirNode::Stmt {
                stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Yield(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Number(5),
                        ty: intty2,
                        pos: CodePlace::new(1, 59),
                    })),
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Never,
                        pos: CodePlace::new(1, 53),
                    }),
                    pos: CodePlace::new(1, 53),
                })),
                pos: CodePlace::new(1, 53),
            })]),
            ty: intty2,
            pos: CodePlace::new(1, 16),
        });
        let cond_maker = |name| {
            &*thirarena.alloc(ThirNode::Expr {
                expr: ThirExpr::Call {
                    func: &*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Member {
                            obj: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Variable(0),
                                ty: varty,
                                pos: CodePlace::new(1, 24),
                            }),
                            field: name,
                            dereferencing: false,
                        },
                        ty: &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::FunctionPointer {
                                returntype: &*thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("bool"),
                                    pos: CodePlace::new(1, 16),
                                }),
                                parameters: Vec::new(),
                            },
                            pos: CodePlace::new(1, 16),
                        }),
                        pos: CodePlace::new(1, 16),
                    }),
                    args: Vec::new(),
                },
                ty: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("bool"),
                    pos: CodePlace::new(1, 16),
                }),
                pos: CodePlace::new(1, 16),
            })
        };

        assert_eq!(
            thir,
            (
                vec![
                    vardecl,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::If {
                                condition: cond_maker("is_value"),
                                then: then,
                                elsebranch: Some(&*thirarena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::If {
                                        condition: cond_maker("is_null"),
                                        then: then2,
                                        elsebranch: None,
                                    },
                                    ty: intty,
                                    pos: CodePlace::new(1, 16),
                                })),
                            },
                            ty: intty,
                            pos: CodePlace::new(1, 16),
                        })),
                        pos: CodePlace::new(1, 16),
                    }),
                ],
                vec![Some(vardecl), Some(vardecl2)],
                vec![None, Some(then), Some(then2), Some(then2)]
            )
        );
    }

    #[test]
    fn lower_to_thir_test44() {
        let tokens =
            lexer(b"const x: result<i32, u64>; attempt(x) { value(_) => 5, fail(e) => e }")
                .unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let intty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 17),
        });
        let intty2 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u64"),
            pos: CodePlace::new(1, 22),
        });
        let intty3 = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 53),
        });
        let varty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Generic {
                genericname: "result",
                generictype: vec![intty, intty2],
            },
            pos: CodePlace::new(1, 10),
        });
        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "x",
                vartype: varty,
                value: None,
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let vardecl2 = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "e",
                vartype: intty,
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::ErrUnwrap(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Variable(0),
                        ty: varty,
                        pos: CodePlace::new(1, 36),
                    })),
                    ty: intty,
                    pos: CodePlace::new(1, 28),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 28),
        });
        let then = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(vec![&*thirarena.alloc(ThirNode::Stmt {
                stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Yield(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Number(5),
                        ty: intty3,
                        pos: CodePlace::new(1, 53),
                    })),
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Never,
                        pos: CodePlace::new(1, 53),
                    }),
                    pos: CodePlace::new(1, 53),
                })),
                pos: CodePlace::new(1, 53),
            })]),
            ty: intty3,
            pos: CodePlace::new(1, 28),
        });
        let then2 = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(vec![
                vardecl2,
                &*thirarena.alloc(ThirNode::Stmt {
                    stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Yield(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::Variable(1),
                            ty: intty,
                            pos: CodePlace::new(1, 67),
                        })),
                        ty: &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::Never,
                            pos: CodePlace::new(1, 67),
                        }),
                        pos: CodePlace::new(1, 67),
                    })),
                    pos: CodePlace::new(1, 67),
                }),
            ]),
            ty: intty,
            pos: CodePlace::new(1, 28),
        });
        let cond_maker = |name, pos1, pos2| {
            &*thirarena.alloc(ThirNode::Expr {
                expr: ThirExpr::Call {
                    func: &*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Member {
                            obj: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Variable(0),
                                ty: varty,
                                pos: CodePlace::new(1, pos1),
                            }),
                            field: name,
                            dereferencing: false,
                        },
                        ty: &*thirtypearena.alloc(ThirType {
                            tytype: ThirTypeKind::FunctionPointer {
                                returntype: &*thirtypearena.alloc(ThirType {
                                    tytype: ThirTypeKind::Normal("bool"),
                                    pos: CodePlace::new(1, pos2),
                                }),
                                parameters: Vec::new(),
                            },
                            pos: CodePlace::new(1, pos2),
                        }),
                        pos: CodePlace::new(1, pos2),
                    }),
                    args: Vec::new(),
                },
                ty: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("bool"),
                    pos: CodePlace::new(1, pos2),
                }),
                pos: CodePlace::new(1, pos2),
            })
        };

        assert_eq!(
            thir,
            (
                vec![
                    vardecl,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::If {
                                condition: cond_maker("is_value", 36, 28),
                                then: then,
                                elsebranch: Some(&*thirarena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::If {
                                        condition: cond_maker("is_fail", 36, 28),
                                        then: then2,
                                        elsebranch: None,
                                    },
                                    ty: intty3,
                                    pos: CodePlace::new(1, 28),
                                })),
                            },
                            ty: intty3,
                            pos: CodePlace::new(1, 28),
                        })),
                        pos: CodePlace::new(1, 28),
                    }),
                ],
                vec![Some(vardecl), Some(vardecl2)],
                vec![None, Some(then), Some(then2)]
            )
        );
    }

    #[test]
    fn lower_to_thir_test45() {
        let tokens = lexer(b"const a: i32 = 5; if (true) {a;}").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let intty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 10),
        });
        let unitty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Unit,
            pos: CodePlace::new(1, 10),
        });
        let vardecl = &*thirarena.alloc(ThirNode::Stmt {
            stmt: ThirStmt::Const {
                name: "a",
                vartype: intty,
                value: Some(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Number(5),
                    ty: intty,
                    pos: CodePlace::new(1, 16),
                })),
                ispublic: false,
            },
            pos: CodePlace::new(1, 1),
        });
        let then = &*thirarena.alloc(ThirNode::Expr {
            expr: ThirExpr::Block(vec![&*thirarena.alloc(ThirNode::Stmt {
                stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Variable(0),
                    ty: intty,
                    pos: CodePlace::new(1, 30),
                })),
                pos: CodePlace::new(1, 30),
            })]),
            ty: unitty,
            pos: CodePlace::new(1, 30),
        });

        assert_eq!(
            thir,
            (
                vec![
                    vardecl,
                    &*thirarena.alloc(ThirNode::Stmt {
                        stmt: ThirStmt::ExprStmt(&*thirarena.alloc(ThirNode::Expr {
                            expr: ThirExpr::If {
                                condition: &*thirarena.alloc(ThirNode::Expr {
                                    expr: ThirExpr::Boolean(true),
                                    ty: &*thirtypearena.alloc(ThirType {
                                        tytype: ThirTypeKind::Normal("bool"),
                                        pos: CodePlace::new(1, 19),
                                    }),
                                    pos: CodePlace::new(1, 23),
                                }),
                                then: then,
                                elsebranch: None,
                            },
                            ty: &*thirtypearena.alloc(ThirType {
                                tytype: ThirTypeKind::Unit,
                                pos: CodePlace::new(1, 30),
                            }),
                            pos: CodePlace::new(1, 19),
                        })),
                        pos: CodePlace::new(1, 19),
                    }),
                ],
                vec![Some(vardecl)],
                vec![None, Some(then)]
            )
        );

        let mut counter = 0;
        let num_nodes: usize = thir
            .0
            .iter()
            .map(|x| {
                counter = 0;
                x.travel(&mut |_| counter += 1);
                counter
            })
            .sum();

        assert_eq!(num_nodes, 8);
    }

    #[test]
    fn lower_to_thir_test46() {
        let tokens = lexer(b"1 + 1.2 + 'n' + -5;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = match hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap()
        .0[0]
        {
            ThirNode::Stmt {
                stmt: ThirStmt::ExprStmt(expr),
                ..
            } => expr,
            _ => panic!("Haven't seen an expression statement"),
        };

        let evaled = thir.eval().unwrap();

        assert_eq!(evaled, 107.2);
    }

    #[test]
    fn lower_to_thir_test47() {
        let tokens = lexer(b"const x: [1 + 2]u8; const y: [2 + 2 - 1]u8;").unwrap();
        let astarena = Arena::new();
        let asts = parse(&astarena, &tokens).unwrap();
        let (mut symtable, mut definitions, mut scopetable) = gensymtable(&asts).unwrap();
        let hirarena = Arena::new();
        let (hir, hirdefinitions, hirscopes) = asttohir(
            &hirarena,
            &asts,
            &mut symtable,
            &mut definitions,
            &mut scopetable,
        )
        .unwrap();
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let thir = hirtothir(
            &thirarena,
            &thirtypearena,
            &hir,
            &symtable,
            &hirdefinitions,
            &hirscopes,
        )
        .unwrap();
        let ty1 = match thir.0[0] {
            ThirNode::Stmt {
                stmt: ThirStmt::Const { vartype, .. },
                ..
            } => vartype,
            _ => unreachable!(),
        };
        let ty2 = match thir.0[1] {
            ThirNode::Stmt {
                stmt: ThirStmt::Const { vartype, .. },
                ..
            } => vartype,
            _ => unreachable!(),
        };

        assert!(ty1 == ty2);
    }
}
