use crate::semanticanalysis::asttohir::asttohir::{HirExpr, HirNode, HirStmt, HirType};
use crate::CodePlace;
use typed_arena::Arena;

#[derive(PartialEq, Debug, Clone)]
pub enum ThirNode<'thir, 'src> {
    Expr {
        expr: ThirExpr<'thir, 'src>,
        ty: ThirType<'thir, 'src>,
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
        vartype: ThirType<'thir, 'src>,
        value: Option<&'thir ThirNode<'thir, 'src>>,
        ispublic: bool,
    },
    Mut {
        name: &'src str,
        vartype: ThirType<'thir, 'src>,
        value: Option<&'thir ThirNode<'thir, 'src>>,
        ispublic: bool,
    },
    While {
        cond: &'thir ThirNode<'thir, 'src>,
        body: &'thir ThirNode<'thir, 'src>,
    },
    FunctionDefinition {
        name: &'src str,
        arguments: Vec<(&'src str, ThirType<'thir, 'src>)>,
        returntype: Option<ThirType<'thir, 'src>>,
        body: &'thir ThirNode<'thir, 'src>,
        ispublic: bool,
        generics: Vec<(&'src str, Vec<ThirType<'thir, 'src>>)>,
    },
    Struct {
        name: &'src str,
        fields: Vec<(&'src str, ThirType<'thir, 'src>, bool)>,
        methods: Vec<&'thir ThirNode<'thir, 'src>>,
        overloads: Vec<&'thir ThirNode<'thir, 'src>>,
        ispublic: bool,
        generics: Vec<(&'src str, Vec<ThirType<'thir, 'src>>)>,
    },
    Defer(&'thir ThirNode<'thir, 'src>),
    Enum {
        enumname: &'src str,
        enumtype: ThirType<'thir, 'src>,
        fields: Vec<(&'src str, Option<&'thir ThirNode<'thir, 'src>>)>,
        methods: Vec<&'thir ThirNode<'thir, 'src>>,
        overloads: Vec<&'thir ThirNode<'thir, 'src>>,
        ispublic: bool,
    },
    Overload {
        op: &'src str,
        selfarg: ThirType<'thir, 'src>,
        othername: &'src str,
        othertype: ThirType<'thir, 'src>,
        returntype: ThirType<'thir, 'src>,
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
    Tuple(Vec<&'thir THirNode<'thir, 'src>>),
    Assign {
        lhs: &'thir THirNode<'thir, 'src>,
        rhs: &'thir THirNode<'thir, 'src>,
    },
    Binary {
        op: String,
        left: &'thir THirNode<'thir, 'src>,
        right: &'thir THirNode<'thir, 'src>,
    },
    Unary {
        op: String,
        expr: &'thir THirNode<'thir, 'src>,
    },
    If {
        condition: &'thir THirNode<'thir, 'src>,
        then: &'thir THirNode<'thir, 'src>,
        elsebranch: Option<&'thir THirNode<'thir, 'src>>,
    },
    Block(Vec<&'thir THirNode<'thir, 'src>>),
    Call {
        func: &'thir THirNode<'thir, 'src>,
        args: Vec<&'thir THirNode<'thir, 'src>>,
    },
    New {
        islocal: bool,
        ty: Either<THirType<'thir, 'src>, &'thir THirNode<'thir, 'src>>,
    },
    StructObj {
        structobj: usize,
        fields: Vec<(&'src str, &'thir THirNode<'thir, 'src>)>,
    },
    Member {
        obj: &'thir THirNode<'thir, 'src>,
        field: &'src str,
        dereferencing: bool,
    },
    IncrementPrefix(&'thir THirNode<'thir, 'src>),
    IncrementPostfix(&'thir THirNode<'thir, 'src>),
    DecrementPrefix(&'thir THirNode<'thir, 'src>),
    DecrementPostfix(&'thir THirNode<'thir, 'src>),
    Array(Vec<&'thir THirNode<'thir, 'src>>),
    Move(&'thir THirNode<'thir, 'src>),
    Index {
        obj: &'thir THirNode<'thir, 'src>,
        index: &'thir THirNode<'thir, 'src>,
    },
    Dereference(&'thir THirNode<'thir, 'src>),
    Attempt {
        value: &'thir THirNode<'thir, 'src>,
        attempts: Vec<(THirAttemptType<'src>, &'thir THirNode<'thir, 'src>)>,
    },
    Return(&'thir THirNode<'thir, 'src>),
    Panic(&'thir THirNode<'thir, 'src>),
    Match {
        value: &'thir THirNode<'thir, 'src>,
        matches: Vec<(THirMatchType<'thir, 'src>, &'thir THirNode<'thir, 'src>)>,
    },
    Free(&'thir THirNode<'thir, 'src>),
    Yield(&'thir THirNode<'thir, 'src>),
    Continue,
    Break,
    Null,
}

#[derive(PartialEq, Debug, Clone)]
pub enum ThirType<'thir, 'src> {
    Normal {
        name: &'src str,
        pos: CodePlace,
    },
    Generic {
        genericname: &'src str,
        generictype: Vec<Box<ThirType<'thir, 'src>>>,
        pos: CodePlace,
    },
    Tuple {
        ty: Vec<Box<ThirType<'thir, 'src>>>,
        pos: CodePlace,
    },
    Array {
        size: Option<&'thir ThirNode<'thir, 'src>>,
        arrtype: Box<ThirType<'thir, 'src>>,
        pos: CodePlace,
    },
    Slice {
        slicetype: Box<ThirType<'thir, 'src>>,
        pos: CodePlace,
    },
    Pointer {
        ty: Box<ThirType<'thir, 'src>>,
        pos: CodePlace,
    },
    Module {
        modtype: Box<ThirType<'thir, 'src>>,
        modfield: &'src str,
        pos: CodePlace,
    },
    Optional {
        ty: Box<ThirType<'thir, 'src>>,
        pos: CodePlace,
    },
    Unit(CodePlace),
}

#[derive(PartialEq, Debug, Clone)]
pub enum HirToThirLoweringError {}

fn lowerexpr<'thir, 'hir, 'sym, 'symhir, 'src>(
    arena: &Arena<ThirNode<'thir, 'src>>,
    hir: &'hir HirNode<'hir, 'src>,
    symtable: &'sym [Scope],
    definitions: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    scopes: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    thirdefinitions: &mut Option<&'thir ThirNode<'thir, 'src>>,
    thirscopes: &mut Option<&'thir ThirNode<'thir, 'src>>,
    expectedtype: Option<ThirType<'thir, 'src>>,
) -> Result<&'thir ThirNode<'thir, 'src>, Vec<(HirToThirLoweringError, CodePlace)>> {
}

fn lowerstmt<'thir, 'hir, 'sym, 'symhir, 'src>(
    arena: &Arena<ThirNode<'thir, 'src>>,
    hir: &'hir HirNode<'hir, 'src>,
    symtable: &'sym [Scope],
    definitions: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    scopes: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    thirdefinitions: &mut Option<&'thir ThirNode<'thir, 'src>>,
    thirscopes: &mut Option<&'thir ThirNode<'thir, 'src>>,
) -> Result<&'thir ThirNode<'thir, 'src>, Vec<(HirToThirLoweringError, CodePlace)>> {
}

fn lowertothir<'thir, 'hir, 'sym, 'symhir, 'src>(
    arena: &Arena<ThirNode<'thir, 'src>>,
    hir: &'hir HirNode<'hir, 'src>,
    symtable: &'sym [Scope],
    definitions: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    scopes: &'symhir [Option<&'hir HirNode<'hir, 'src>>],
    thirdefinitions: &mut Option<&'thir ThirNode<'thir, 'src>>,
    thirscopes: &mut Option<&'thir ThirNode<'thir, 'src>>,
) -> Result<&'thir ThirNode<'thir, 'src>, Vec<(HirToThirLoweringError, CodePlace)>> {
    let lowered = match hir {
        HirNode::Expr { .. } => lowerexpr(
            arena,
            hir,
            symtable,
            definitions,
            scopes,
            thirdefinitions,
            thirscopes,
            None,
        )?,
        HirNode::Stmt { .. } => lowerstmt(
            arena,
            hir,
            symtable,
            definitions,
            scopes,
            thirdefinitions,
            thirscopes,
        )?,
    };

    Ok(lowered)
}

pub fn hirtothir<'thir, 'hir, 'sym, 'symhir, 'src>(
    arena: &Arena<ThirNode<'thir, 'src>>,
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
    Vec<(HirToThirLoweringError, CodePlace)>,
> {
    let mut thir: Vec<&'thir ThirNode<'thir, 'src>> = Vec::new();
    let mut thirdefinitions: Vec<Option<&'thir ThirNode<'thir, 'src>>> = Vec::new();
    let mut thirscopes: Vec<Option<&'thir ThirNode<'thir, 'src>>> = Vec::new();

    for hir in hirs {
        thir.push(lowertothir(
            arena,
            hir,
            symtable,
            definitions,
            scopes,
            &mut thirdefinitions,
            &mut thirscopes,
        )?);
    }

    Ok(thir)
}
