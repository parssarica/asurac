use crate::semanticanalysis::hirtothir::hirtothir::{
    ThirExpr, ThirNode, ThirStmt, ThirType, ThirTypeKind,
};
use crate::CodePlace;
use petgraph::graph::{DiGraph, NodeIndex};
use std::borrow::Cow;

type Mir<'src> = DiGraph<MirNode<'src>, ()>;
type MirTypeId = usize;

#[derive(Debug)]
pub enum MirNode<'src> {
    Statement {
        stmt: MirStmt,
        pos: CodePlace,
    },
    Terminator {
        terminator: MirTerminator,
        pos: CodePlace,
    },
    Operand {
        operand: MirOperand<'src>,
        ty: MirTypeId,
        pos: CodePlace,
    },
}

#[derive(Debug)]
pub enum MirStmt {
    Local {
        isconst: bool,
        id: usize,
        ty: MirTypeId,
    },
}

#[derive(Debug)]
pub enum MirTerminator {
    Return(NodeIndex),
}

#[derive(Debug)]
pub enum MirOperand<'src> {
    Number(u64),
    FloatingPoint(f64),
    StrLiteral(Cow<'src, [u8]>),
    Boolean(bool),
    CharLiteral(u8),
    Tuple(Vec<NodeIndex>),
}

#[derive(Debug)]
pub struct MirType<'src> {
    ty: MirTypeKind<'src>,
    pos: CodePlace,
}

#[derive(Debug)]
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

#[derive(Debug)]
pub enum MirError {}

fn thir2mir<'sym, 'src, 'thir>(
    node: &'thir ThirNode<'thir, 'src>,
    definitions: &'sym [Option<&'thir ThirNode<'thir, 'src>>],
    mir: &mut Mir<'src>,
) -> Result<NodeIndex, Vec<(MirError, CodePlace)>> {
    match node {
        ThirNode::Expr { expr, ty, pos } => match expr {
            ThirExpr::Number(n) => Ok(mir.add_node(MirNode::Operand {
                operand: MirOperand::Number(*n),
                ty: 0,
                pos: *pos,
            })),
            _ => todo!(),
        },
        ThirNode::Expr { expr, ty, pos } => match expr {
            ThirExpr::FloatingPoint(n) => Ok(mir.add_node(MirNode::Operand {
                operand: MirOperand::FloatingPoint(*n),
                ty: 0,
                pos: *pos,
            })),
            _ => todo!(),
        },
        ThirNode::Expr { expr, ty, pos } => match expr {
            ThirExpr::StrLiteral(n) => Ok(mir.add_node(MirNode::Operand {
                operand: MirOperand::StrLiteral(*n),
                ty: 0,
                pos: *pos,
            })),
            _ => todo!(),
        },
        ThirNode::Expr { expr, ty, pos } => match expr {
            ThirExpr::Boolean(n) => Ok(mir.add_node(MirNode::Operand {
                operand: MirOperand::Boolean(*n),
                ty: 0,
                pos: *pos,
            })),
            _ => todo!(),
        },
        ThirNode::Expr { expr, ty, pos } => match expr {
            ThirExpr::CharLiteral(n) => Ok(mir.add_node(MirNode::Operand {
                operand: MirOperand::CharLiteral(*n),
                ty: 0,
                pos: *pos,
            })),
            _ => todo!(),
        },
        ThirNode::Expr { expr, ty, pos } => match expr {
            ThirExpr::Tuple(n) => {
                let mut lowered: Vec<NodeIndex> = Vec::new();
                for item in n {
                    lowered.push(thir2mir(item, definitions, mir)?);
                }

                Ok(mir.add_node(MirNode::Operand {
                    operand: MirOperand::Tuple(lowered),
                    ty: 0,
                    pos: *pos,
                }))
            }
            _ => todo!(),
        },
        _ => todo!(),
    }
}

pub fn lower2mir<'sym, 'src, 'thir>(
    nodes: &[&'thir ThirNode<'thir, 'src>],
    definitions: &'sym [Option<&'thir ThirNode<'thir, 'src>>],
) -> Result<Vec<Mir<'src>>, Vec<(MirError, CodePlace)>> {
    let mut errs: Vec<(MirError, CodePlace)> = Vec::new();
    let mut mirs: Vec<Mir<'src>> = Vec::new();
    let mut mir: Mir<'src>;

    for node in nodes {
        mir = DiGraph::new();

        match thir2mir(node, definitions, &mut mir) {
            Ok(_) => mirs.push(mir),
            Err(e) => errs.extend(e),
        }
    }

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok(mirs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use petgraph::algo::isomorphism::is_isomorphic;
    use petgraph::data::{Element, FromElements};
    use pretty_assertions::assert_eq;
    use typed_arena::Arena;

    #[test]
    fn mir_test1() {
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let mir = lower2mir(
            &[&*thirarena.alloc(ThirNode::Expr {
                expr: ThirExpr::Number(1),
                ty: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("i32"),
                    pos: CodePlace::new(1, 1),
                }),
                pos: CodePlace::new(1, 1),
            })],
            &[],
        )
        .unwrap();

        assert!(is_isomorphic(
            &mir[0],
            &Mir::from_elements(std::iter::once(Element::Node {
                weight: MirNode::Operand {
                    operand: MirOperand::Number(1),
                    ty: 0,
                    pos: CodePlace::new(1, 1),
                },
            }))
        ));
    }

    #[test]
    fn mir_test2() {
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let mir = lower2mir(
            &[
                &*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::FloatingPoint(3.14),
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("f32"),
                        pos: CodePlace::new(1, 1),
                    }),
                    pos: CodePlace::new(1, 1),
                }),
                &*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::StrLiteral(Cow::Borrowed(b"asuralang")),
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("string"),
                        pos: CodePlace::new(1, 1),
                    }),
                    pos: CodePlace::new(1, 1),
                }),
                &*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Boolean(true),
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("bool"),
                        pos: CodePlace::new(1, 1),
                    }),
                    pos: CodePlace::new(1, 1),
                }),
                &*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::CharLiteral('A'),
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("u8"),
                        pos: CodePlace::new(1, 1),
                    }),
                    pos: CodePlace::new(1, 1),
                }),
                &*thirarena.alloc(ThirNode::Expr {
                    expr: ThirExpr::Tuple(3.14),
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Normal("f32"),
                        pos: CodePlace::new(1, 1),
                    }),
                    pos: CodePlace::new(1, 1),
                }),
            ],
            &[],
        )
        .unwrap();

        assert!(is_isomorphic(
            &mir[0],
            &Mir::from_elements(std::iter::once(Element::Node {
                weight: MirNode::Operand {
                    operand: MirOperand::Number(1),
                    ty: 0,
                    pos: CodePlace::new(1, 1),
                },
            }))
        ));
    }
}
