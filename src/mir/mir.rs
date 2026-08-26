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
        id: usize,
        ty: MirTypeId,
        val: NodeIndex,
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
    Binary {
        op: String,
        lhs: NodeIndex,
        rhs: NodeIndex,
    },
    Unary {
        op: String,
        expr: NodeIndex,
    },
}

#[derive(PartialEq, Debug)]
pub struct MirType<'src> {
    ty: MirTypeKind<'src>,
    pos: CodePlace,
}

#[derive(Debug, PartialEq)]
pub enum MirTypeKind<'src> {
    Normal(&'src str),
    Generic {
        genericname: &'src str,
        generictype: Vec<MirTypeId>,
    },
    Tuple(Vec<MirTypeId>),
    Array {
        size: Option<usize>,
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

fn thir2mir<'sym, 'src, 'thir>(
    node: &'thir ThirNode<'thir, 'src>,
    definitions: &'sym [Option<&'thir ThirNode<'thir, 'src>>],
    mir: &mut Mir<'src>,
    mirtys: &mut Vec<MirType<'src>>,
    localid: &mut usize,
) -> NodeIndex {
    match node {
        ThirNode::Expr { expr, ty, pos } => match expr {
            ThirExpr::Number(n) => mir.add_node(MirNode::Operand {
                operand: MirOperand::Number(*n),
                ty: lowertype(ty, mirtys),
                pos: *pos,
            }),
            ThirExpr::FloatingPoint(n) => mir.add_node(MirNode::Operand {
                operand: MirOperand::FloatingPoint(*n),
                ty: lowertype(ty, mirtys),
                pos: *pos,
            }),
            ThirExpr::StrLiteral(n) => mir.add_node(MirNode::Operand {
                operand: MirOperand::StrLiteral(n.clone()),
                ty: lowertype(ty, mirtys),
                pos: *pos,
            }),
            ThirExpr::Boolean(n) => mir.add_node(MirNode::Operand {
                operand: MirOperand::Boolean(*n),
                ty: lowertype(ty, mirtys),
                pos: *pos,
            }),
            ThirExpr::CharLiteral(n) => mir.add_node(MirNode::Operand {
                operand: MirOperand::CharLiteral(*n),
                ty: lowertype(ty, mirtys),
                pos: *pos,
            }),
            ThirExpr::Tuple(n) => {
                let mut lowered: Vec<NodeIndex> = Vec::new();
                for item in n {
                    lowered.push(thir2mir(item, definitions, mir, mirtys, localid));
                }

                mir.add_node(MirNode::Operand {
                    operand: MirOperand::Tuple(lowered),
                    ty: lowertype(ty, mirtys),
                    pos: *pos,
                })
            }
            ThirExpr::Binary { op, left, right } => {
                let lhs = thir2mir(left, definitions, mir, mirtys, localid);
                let rhs = thir2mir(right, definitions, mir, mirtys, localid);
                let val = mir.add_node(MirNode::Operand {
                    operand: MirOperand::Binary {
                        op: op.clone(),
                        lhs: lhs,
                        rhs: rhs,
                    },
                    ty: lowertype(ty, mirtys),
                    pos: *pos,
                });
                mir.add_node(MirNode::Statement {
                    stmt: MirStmt::Local {
                        id: {
                            *localid += 1;
                            *localid - 1
                        },
                        ty: lowertype(ty, mirtys),
                        val: val,
                    },
                    pos: *pos,
                })
            }
            ThirExpr::Unary { op, expr } => {
                let expr_mir = thir2mir(expr, definitions, mir, mirtys, localid);
                let val = mir.add_node(MirNode::Operand {
                    operand: MirOperand::Unary {
                        op: op.clone(),
                        expr: expr_mir,
                    },
                    ty: lowertype(ty, mirtys),
                    pos: *pos,
                });
                mir.add_node(MirNode::Statement {
                    stmt: MirStmt::Local {
                        id: {
                            *localid += 1;
                            *localid - 1
                        },
                        ty: lowertype(ty, mirtys),
                        val: val,
                    },
                    pos: *pos,
                })
            }
            _ => todo!(),
        },
        _ => todo!(),
    }
}

pub fn lowertype<'sym, 'src, 'thir>(
    ty: &'thir ThirType<'thir, 'src>,
    mirtys: &mut Vec<MirType<'src>>,
) -> MirTypeId {
    let mirty = MirType {
        ty: match &ty.tytype {
            ThirTypeKind::Normal(s) => MirTypeKind::Normal(s),
            ThirTypeKind::Generic {
                genericname,
                generictype,
            } => MirTypeKind::Generic {
                genericname: genericname,
                generictype: generictype.iter().map(|x| lowertype(x, mirtys)).collect(),
            },
            ThirTypeKind::Tuple(s) => {
                MirTypeKind::Tuple(s.iter().map(|x| lowertype(x, mirtys)).collect())
            }
            ThirTypeKind::Array { size, arrtype } => MirTypeKind::Array {
                size: size.map(|x| x.eval().unwrap() as usize),
                arrtype: lowertype(arrtype, mirtys),
            },
            ThirTypeKind::Slice(s) => MirTypeKind::Slice(lowertype(s, mirtys)),
            ThirTypeKind::Pointer(s) => MirTypeKind::Pointer(lowertype(s, mirtys)),
            ThirTypeKind::Module { modtype, modfield } => MirTypeKind::Module {
                modtype: lowertype(modtype, mirtys),
                modfield: modfield,
            },
            ThirTypeKind::Optional(s) => MirTypeKind::Optional(lowertype(s, mirtys)),
            ThirTypeKind::FunctionPointer {
                returntype,
                parameters,
            } => MirTypeKind::FunctionPointer {
                returntype: lowertype(returntype, mirtys),
                parameters: parameters.iter().map(|x| lowertype(x, mirtys)).collect(),
            },
            ThirTypeKind::GenericTypeNum { id, limits } => MirTypeKind::GenericTypeNum {
                id: *id,
                limits: limits.iter().map(|x| lowertype(x, mirtys)).collect(),
            },
            ThirTypeKind::Unit => MirTypeKind::Unit,
            ThirTypeKind::Never => MirTypeKind::Never,
        },
        pos: ty.pos,
    };
    match mirtys.iter().position(|x| *x == mirty) {
        Some(n) => n,
        None => {
            mirtys.push(mirty);
            mirtys.len() - 1
        }
    }
}

pub fn lower2mir<'sym, 'src, 'thir>(
    nodes: &[&'thir ThirNode<'thir, 'src>],
    definitions: &'sym [Option<&'thir ThirNode<'thir, 'src>>],
) -> (Vec<Mir<'src>>, Vec<MirType<'src>>) {
    let mut mirs: Vec<Mir<'src>> = Vec::new();
    let mut mir: Mir<'src>;
    let mut mirtys: Vec<MirType<'src>> = Vec::new();

    for node in nodes {
        mir = DiGraph::new();

        _ = thir2mir(node, definitions, &mut mir, &mut mirtys, &mut 0);

        mirs.push(mir);
    }

    (mirs, mirtys)
}

#[cfg(test)]
mod tests {
    use super::*;
    use petgraph::algo::isomorphism::is_isomorphic;
    use petgraph::data::{Element, FromElements};
    use pretty_assertions::assert_eq;
    use typed_arena::Arena;

    fn assert_mir<'src>(a: &Mir<'src>, b: &Mir<'src>) {
        if !is_isomorphic(a, b) {
            assert_eq!(format!("{:#?}", a), format!("{:#?}", b));
        }
    }

    #[test]
    fn mir_test1() {
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let (mir, mirtys) = lower2mir(
            &[&*thirarena.alloc(ThirNode::Expr {
                expr: ThirExpr::Number(1),
                ty: &*thirtypearena.alloc(ThirType {
                    tytype: ThirTypeKind::Normal("i32"),
                    pos: CodePlace::new(1, 1),
                }),
                pos: CodePlace::new(1, 1),
            })],
            &[],
        );

        assert_mir(
            &mir[0],
            &Mir::from_elements(std::iter::once(Element::Node {
                weight: MirNode::Operand {
                    operand: MirOperand::Number(1),
                    ty: 0,
                    pos: CodePlace::new(1, 1),
                },
            })),
        );
        assert_eq!(
            mirtys[0],
            MirType {
                ty: MirTypeKind::Normal("i32"),
                pos: CodePlace::new(1, 1)
            }
        );
    }

    #[test]
    fn mir_test2() {
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let charliteralty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("u8"),
            pos: CodePlace::new(1, 2),
        });
        let (mir, mirtys) = lower2mir(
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
                    expr: ThirExpr::Tuple(vec![&*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::CharLiteral(b'A'),
                        ty: charliteralty,
                        pos: CodePlace::new(1, 2),
                    })]),
                    ty: &*thirtypearena.alloc(ThirType {
                        tytype: ThirTypeKind::Tuple(vec![charliteralty]),
                        pos: CodePlace::new(1, 1),
                    }),
                    pos: CodePlace::new(1, 1),
                }),
            ],
            &[],
        );

        assert_mir(
            &mir[0],
            &Mir::from_elements(std::iter::once(Element::Node {
                weight: MirNode::Operand {
                    operand: MirOperand::FloatingPoint(3.14),
                    ty: 0,
                    pos: CodePlace::new(1, 1),
                },
            })),
        );
        assert_mir(
            &mir[1],
            &Mir::from_elements(std::iter::once(Element::Node {
                weight: MirNode::Operand {
                    operand: MirOperand::StrLiteral(Cow::Borrowed(b"asuralang")),
                    ty: 1,
                    pos: CodePlace::new(1, 1),
                },
            })),
        );
        assert_mir(
            &mir[2],
            &Mir::from_elements(std::iter::once(Element::Node {
                weight: MirNode::Operand {
                    operand: MirOperand::Boolean(true),
                    ty: 2,
                    pos: CodePlace::new(1, 1),
                },
            })),
        );
        assert_mir(
            &mir[3],
            &Mir::from_elements([
                Element::Node {
                    weight: MirNode::Operand {
                        operand: MirOperand::Tuple(vec![1.into()]),
                        ty: 3,
                        pos: CodePlace::new(1, 1),
                    },
                },
                Element::Node {
                    weight: MirNode::Operand {
                        operand: MirOperand::CharLiteral(b'A'),
                        ty: 4,
                        pos: CodePlace::new(1, 1),
                    },
                },
            ]),
        );
        assert_eq!(
            mirtys[0],
            MirType {
                ty: MirTypeKind::Normal("f32"),
                pos: CodePlace::new(1, 1),
            },
        );
        assert_eq!(
            mirtys[1],
            MirType {
                ty: MirTypeKind::Normal("string"),
                pos: CodePlace::new(1, 1),
            },
        );
        assert_eq!(
            mirtys[2],
            MirType {
                ty: MirTypeKind::Normal("bool"),
                pos: CodePlace::new(1, 1),
            },
        );
        assert_eq!(
            mirtys[3],
            MirType {
                ty: MirTypeKind::Normal("u8"),
                pos: CodePlace::new(1, 2),
            },
        );
        assert_eq!(
            mirtys[4],
            MirType {
                ty: MirTypeKind::Tuple(vec![3]),
                pos: CodePlace::new(1, 1),
            },
        );
    }

    #[test]
    fn mir_test3() {
        let thirtypearena = Arena::new();
        let mut mirtys = Vec::new();
        let i = lowertype(
            &*thirtypearena.alloc(ThirType {
                tytype: ThirTypeKind::Normal("f32"),
                pos: CodePlace::new(1, 1),
            }),
            &mut mirtys,
        );

        assert_eq!(i, 0);
        assert_eq!(
            mirtys[0],
            MirType {
                ty: MirTypeKind::Normal("f32"),
                pos: CodePlace::new(1, 1),
            },
        );
    }

    #[test]
    fn mir_test4() {
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let intty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 1),
        });
        let (mir, mirtys) = lower2mir(
            &[&*thirarena.alloc(ThirNode::Expr {
                expr: ThirExpr::Binary {
                    op: "+".to_string(),
                    left: &*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Binary {
                            op: "+".to_string(),
                            left: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(1),
                                ty: intty,
                                pos: CodePlace::new(1, 1),
                            }),
                            right: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(2),
                                ty: intty,
                                pos: CodePlace::new(1, 1),
                            }),
                        },
                        ty: intty,
                        pos: CodePlace::new(1, 1),
                    }),
                    right: &*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Binary {
                            op: "+".to_string(),
                            left: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(3),
                                ty: intty,
                                pos: CodePlace::new(1, 1),
                            }),
                            right: &*thirarena.alloc(ThirNode::Expr {
                                expr: ThirExpr::Number(4),
                                ty: intty,
                                pos: CodePlace::new(1, 1),
                            }),
                        },
                        ty: intty,
                        pos: CodePlace::new(1, 1),
                    }),
                },
                ty: intty,
                pos: CodePlace::new(1, 1),
            })],
            &[],
        );

        assert_mir(
            &mir[0],
            &Mir::from_elements([
                Element::Node {
                    weight: MirNode::Operand {
                        operand: MirOperand::Number(1),
                        ty: 0,
                        pos: CodePlace::new(1, 1),
                    },
                },
                Element::Node {
                    weight: MirNode::Operand {
                        operand: MirOperand::Number(2),
                        ty: 0,
                        pos: CodePlace::new(1, 1),
                    },
                },
                Element::Node {
                    weight: MirNode::Operand {
                        operand: MirOperand::Binary {
                            op: "+".to_string(),
                            lhs: 0.into(),
                            rhs: 1.into(),
                        },
                        ty: 0,
                        pos: CodePlace::new(1, 1),
                    },
                },
                Element::Node {
                    weight: MirNode::Statement {
                        stmt: MirStmt::Local {
                            id: 0,
                            ty: 0,
                            val: 2.into(),
                        },
                        pos: CodePlace::new(1, 1),
                    },
                },
                Element::Node {
                    weight: MirNode::Operand {
                        operand: MirOperand::Number(3),
                        ty: 0,
                        pos: CodePlace::new(1, 1),
                    },
                },
                Element::Node {
                    weight: MirNode::Operand {
                        operand: MirOperand::Number(4),
                        ty: 0,
                        pos: CodePlace::new(1, 1),
                    },
                },
                Element::Node {
                    weight: MirNode::Operand {
                        operand: MirOperand::Binary {
                            op: "+".to_string(),
                            lhs: 4.into(),
                            rhs: 5.into(),
                        },
                        ty: 0,
                        pos: CodePlace::new(1, 1),
                    },
                },
                Element::Node {
                    weight: MirNode::Statement {
                        stmt: MirStmt::Local {
                            id: 1,
                            ty: 0,
                            val: 6.into(),
                        },
                        pos: CodePlace::new(1, 1),
                    },
                },
                Element::Node {
                    weight: MirNode::Operand {
                        operand: MirOperand::Binary {
                            op: "+".to_string(),
                            lhs: 3.into(),
                            rhs: 7.into(),
                        },
                        ty: 0,
                        pos: CodePlace::new(1, 1),
                    },
                },
                Element::Node {
                    weight: MirNode::Statement {
                        stmt: MirStmt::Local {
                            id: 2,
                            ty: 0,
                            val: 8.into(),
                        },
                        pos: CodePlace::new(1, 1),
                    },
                },
            ]),
        );
        assert_eq!(
            mirtys[0],
            MirType {
                ty: MirTypeKind::Normal("i32"),
                pos: CodePlace::new(1, 1),
            },
        );
    }

    #[test]
    fn mir_test5() {
        let thirarena = Arena::new();
        let thirtypearena = Arena::new();
        let intty = &*thirtypearena.alloc(ThirType {
            tytype: ThirTypeKind::Normal("i32"),
            pos: CodePlace::new(1, 1),
        });
        let (mir, mirtys) = lower2mir(
            &[&*thirarena.alloc(ThirNode::Expr {
                expr: ThirExpr::Unary {
                    op: "-".to_string(),
                    expr: &*thirarena.alloc(ThirNode::Expr {
                        expr: ThirExpr::Number(5),
                        ty: intty,
                        pos: CodePlace::new(1, 1),
                    }),
                },
                ty: intty,
                pos: CodePlace::new(1, 1),
            })],
            &[],
        );

        assert_mir(
            &mir[0],
            &Mir::from_elements([
                Element::Node {
                    weight: MirNode::Operand {
                        operand: MirOperand::Number(5),
                        ty: 0,
                        pos: CodePlace::new(1, 1),
                    },
                },
                Element::Node {
                    weight: MirNode::Operand {
                        operand: MirOperand::Unary {
                            op: "-".to_string(),
                            expr: 1.into(),
                        },
                        ty: 0,
                        pos: CodePlace::new(1, 1),
                    },
                },
                Element::Node {
                    weight: MirNode::Statement {
                        stmt: MirStmt::Local {
                            id: 0,
                            ty: 0,
                            val: 2.into(),
                        },
                        pos: CodePlace::new(1, 1),
                    },
                },
            ]),
        );
        assert_eq!(
            mirtys[0],
            MirType {
                ty: MirTypeKind::Normal("i32"),
                pos: CodePlace::new(1, 1),
            },
        );
    }
}
