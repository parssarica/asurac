use crate::semanticanalysis::hirtothir::hirtothir::{
    ThirExpr, ThirNode, ThirStmt, ThirType, ThirTypeKind,
};
use crate::CodePlace;
use petgraph::graph::{DiGraph, NodeIndex};

type Mir<'src> = DiGraph<MirNode<'src>, ()>;
type MirTypeId = usize;

pub enum MirNode<'src> {
    Statement {
        stmt: MirStmt<'src>,
        pos: CodePlace,
    },
    Terminator {
        terminator: MirTerminator,
        pos: CodePlace,
    },
}

pub enum MirStmt<'src> {
    Local {
        isconst: bool,
        id: usize,
        ty: MirType<'src>,
    },
}

pub enum MirTerminator {
    Return(NodeIndex),
}

pub struct MirType<'src> {
    ty: MirTypeKind<'src>,
    pos: CodePlace,
}

pub enum MirTypeKind<'src> {
    Normal(&'src str),
    Generic {
        genericname: &'src str,
        generictype: Vec<MirTypeId>,
    },
    Tuple(Vec<MirTypeId>),
    Array {
        size: Option<MirTypeId>,
        arrtype: MirTypeId,
    },
    Slice(MirTypeId),
    Pointer(MirTypeId),
    Module {
        modtype: MirTypeId,
        modfield: &'src str,
    },
    Optional(MirTypeId),
    FunctionPointer {
        returntype: MirTypeId,
        parameters: Vec<MirTypeId>,
    },
    GenericTypeNum {
        id: usize,
        limits: Vec<MirTypeId>,
    },
    Unit,
    Never,
}

pub fn thir2mir<'sym, 'src, 'thir>(
    node: &'thir ThirNode<'thir, 'src>,
    definitions: &'sym [Option<&'thir ThirNode<'thir, 'src>>],
) -> Mir<'src> {
    DiGraph::new()
}

#[cfg(test)]
mod tests {
    use super::*;
    use pretty_assertions::assert_eq;

    #[test]
    fn mir_test1() {
        assert_eq!(1, 1);
    }
}
