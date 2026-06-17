use crate::parser::parser::{Expr, Node, Stmt};
use crate::CodePlace;

#[derive(Debug, PartialEq, Clone)]
pub struct ScopeId<'a, 'src> {
    pub parent: Option<&'a Node<'a, 'src>>,
    pub owner: Option<&'a Node<'a, 'src>>,
    pub scopenum: usize,
    pub isglobal: bool,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Symbol<'a, 'src> {
    pub kind: SymbolKind,
    pub ast: Option<&'a Node<'a, 'src>>,
    pub id: usize,
    pub name: String,
    pub scopeid: ScopeId<'a, 'src>,
}

#[derive(Debug, PartialEq)]
pub struct Scope<'a, 'src> {
    pub scopeid: ScopeId<'a, 'src>,
    pub symbols: Vec<Symbol<'a, 'src>>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum SymbolKind {
    Function,
    Overload,
    Parameter,
    Struct,
    Enum,
    Const,
    Mut,
}

#[derive(Debug, PartialEq)]
pub enum SymbolTableError {
    FunctionDeclInScope,
    StructDeclInScope,
    EnumDeclInScope,
}

fn gensym<'a, 'src>(
    ast: &'a Node<'a, 'src>,
    id: usize,
    isglobal: bool,
    scopeid: ScopeId<'a, 'src>,
) -> Option<Result<Symbol<'a, 'src>, (SymbolTableError, CodePlace)>> {
    match ast {
        Node::Stmt(Stmt::Const { name, .. }) => Some(Ok(Symbol {
            kind: SymbolKind::Const,
            ast: Some(ast),
            id: id,
            name: name.to_string(),
            scopeid: scopeid,
        })),
        Node::Stmt(Stmt::Mut { name, .. }) => Some(Ok(Symbol {
            kind: SymbolKind::Mut,
            ast: Some(ast),
            id: id,
            name: name.to_string(),
            scopeid: scopeid,
        })),
        Node::Stmt(Stmt::Enum { enumname, pos, .. }) => {
            if !isglobal {
                Some(Err((SymbolTableError::EnumDeclInScope, *pos)))
            } else {
                Some(Ok(Symbol {
                    kind: SymbolKind::Enum,
                    ast: Some(ast),
                    id: id,
                    name: enumname.to_string(),
                    scopeid: scopeid,
                }))
            }
        }
        Node::Stmt(Stmt::Struct { name, pos, .. }) => {
            if !isglobal {
                Some(Err((SymbolTableError::StructDeclInScope, *pos)))
            } else {
                Some(Ok(Symbol {
                    kind: SymbolKind::Struct,
                    ast: Some(ast),
                    id: id,
                    name: name.to_string(),
                    scopeid: scopeid,
                }))
            }
        }
        Node::Stmt(Stmt::FunctionDefinition { name, pos, .. }) => {
            if !isglobal {
                Some(Err((SymbolTableError::FunctionDeclInScope, *pos)))
            } else {
                Some(Ok(Symbol {
                    kind: SymbolKind::Function,
                    ast: Some(ast),
                    id: id,
                    name: name.to_string(),
                    scopeid: scopeid,
                }))
            }
        }
        Node::Stmt(Stmt::Overload { op, .. }) => Some(Ok(Symbol {
            kind: SymbolKind::Overload,
            ast: Some(ast),
            id: id,
            name: format!("operator{}", op),
            scopeid: scopeid,
        })),
        _ => None,
    }
}

pub fn gensymtable<'a, 'src>(
    asts: &[&'a Node<'a, 'src>],
) -> Result<Vec<Scope<'a, 'src>>, Vec<(SymbolTableError, CodePlace)>> {
    let mut symboltable: Vec<Scope<'a, 'src>> = Vec::new();
    let mut scopenum = 1;
    let mut errs: Vec<(SymbolTableError, CodePlace)> = Vec::new();
    let mut globalscopesyms: Vec<Symbol<'a, 'src>> = Vec::new();
    let mut globid = 0;

    for ast in asts {
        ast.travel(
            &mut |n: &'a Node<'a, 'src>, parent, level| match n {
                Node::Expr(Expr::Block { expr, .. }) => {
                    let scopeid = ScopeId {
                        parent: parent,
                        owner: Some(n),
                        scopenum: scopenum,
                        isglobal: false,
                    };
                    symboltable.push(Scope {
                        scopeid: scopeid.clone(),
                        symbols: {
                            let mut syms: Vec<Symbol<'a, 'src>> = Vec::new();
                            let mut id: usize = 0;
                            for sym in expr {
                                match gensym(sym, id, false, scopeid.clone()) {
                                    Some(Ok(sym)) => {
                                        syms.push(sym);
                                        id += 1;
                                    }
                                    Some(Err(e)) => errs.push(e),
                                    _ => (),
                                }
                            }
                            syms
                        },
                    });
                    scopenum += 1;
                }
                _ if level == 0 => match gensym(
                    n,
                    globid,
                    true,
                    ScopeId {
                        parent: None,
                        owner: None,
                        scopenum: globid,
                        isglobal: true,
                    },
                ) {
                    Some(Ok(sym)) => {
                        globid += 1;
                        globalscopesyms.push(sym.clone());
                        if sym.kind == SymbolKind::Struct || sym.kind == SymbolKind::Enum {
                            let methods: &[&'a Node<'a, 'src>] = match sym.ast.unwrap() {
                                Node::Stmt(Stmt::Struct { methods, .. }) => methods.as_ref(),
                                Node::Stmt(Stmt::Enum { methods, .. }) => methods.as_ref(),
                                _ => unreachable!(),
                            };
                            let overloads: &[&'a Node<'a, 'src>] = match sym.ast.unwrap() {
                                Node::Stmt(Stmt::Struct { overloads, .. }) => overloads.as_ref(),
                                Node::Stmt(Stmt::Enum { overloads, .. }) => overloads.as_ref(),
                                _ => unreachable!(),
                            };
                            for method in methods {
                                let scopeid = ScopeId {
                                    parent: Some(sym.ast.unwrap()),
                                    owner: Some(method),
                                    scopenum: globid,
                                    isglobal: false,
                                };
                                match gensym(method, 0, true, scopeid.clone()) {
                                    Some(Ok(type_method)) => symboltable.push(Scope {
                                        scopeid: scopeid,
                                        symbols: vec![type_method],
                                    }),
                                    Some(Err(e)) => errs.push(e),
                                    _ => unreachable!(),
                                }
                            }

                            for overload in overloads {
                                let scopeid = ScopeId {
                                    parent: Some(sym.ast.unwrap()),
                                    owner: Some(overload),
                                    scopenum: globid,
                                    isglobal: false,
                                };
                                match gensym(overload, 0, true, scopeid.clone()) {
                                    Some(Ok(type_overload)) => {
                                        symboltable.push(Scope {
                                            scopeid: scopeid,
                                            symbols: vec![type_overload],
                                        });
                                        scopenum += 1;
                                        let scopeid = ScopeId {
                                            parent: Some(overload),
                                            owner: None,
                                            scopenum: scopenum,
                                            isglobal: false,
                                        };
                                        symboltable.push(Scope {
                                            scopeid: scopeid.clone(),
                                            symbols: vec![
                                                Symbol {
                                                    kind: SymbolKind::Parameter,
                                                    ast: Some(overload),
                                                    id: 0,
                                                    name: "self".to_string(),
                                                    scopeid: scopeid.clone(),
                                                },
                                                Symbol {
                                                    kind: SymbolKind::Parameter,
                                                    ast: Some(overload),
                                                    id: 1,
                                                    name: match overload {
                                                        Node::Stmt(Stmt::Overload {
                                                            othername,
                                                            ..
                                                        }) => othername.to_string(),
                                                        _ => unreachable!(),
                                                    },
                                                    scopeid: scopeid.clone(),
                                                },
                                            ],
                                        });
                                        scopenum += 1;
                                    }
                                    Some(Err(e)) => errs.push(e),
                                    _ => unreachable!(),
                                }
                            }
                        } else if sym.kind == SymbolKind::Function {
                            let scopeid = ScopeId {
                                parent: Some(n),
                                owner: None,
                                scopenum: scopenum,
                                isglobal: false,
                            };
                            symboltable.push(Scope {
                                scopeid: scopeid.clone(),
                                symbols: {
                                    let mut parameters: Vec<Symbol<'a, 'src>> = Vec::new();
                                    let mut i = 0;
                                    let args = match n {
                                        Node::Stmt(Stmt::FunctionDefinition {
                                            arguments, ..
                                        }) => arguments,
                                        _ => unreachable!(),
                                    };

                                    for arg in args {
                                        parameters.push(Symbol {
                                            kind: SymbolKind::Parameter,
                                            ast: Some(n),
                                            id: i,
                                            name: arg.0.to_string(),
                                            scopeid: scopeid.clone(),
                                        });
                                        i += 1;
                                    }

                                    parameters
                                },
                            });
                            scopenum += 1;
                        }
                    }
                    Some(Err(e)) => errs.push(e),
                    _ => (),
                },
                _ => (),
            },
            &mut |_, _, _| true,
            None,
            0,
        );
    }

    symboltable.insert(
        0,
        Scope {
            scopeid: ScopeId {
                parent: None,
                owner: None,
                scopenum: 0,
                isglobal: true,
            },
            symbols: globalscopesyms,
        },
    );

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok(symboltable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lexer::lexer;
    use crate::parser::parser::parse;
    use pretty_assertions::assert_eq;
    use typed_arena::Arena;

    #[test]
    fn gensymtable_test1() {
        let arena = Arena::new();
        let tokens = lexer(b"const x: i32;").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid = ScopeId {
            parent: None,
            owner: None,
            scopenum: 0,
            isglobal: true,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![Scope {
                scopeid: scopeid.clone(),
                symbols: vec![Symbol {
                    kind: SymbolKind::Const,
                    ast: Some(asts[0]),
                    id: 0,
                    name: "x".to_string(),
                    scopeid: scopeid,
                }],
            }]
        );
    }

    #[test]
    fn gensymtable_test2() {
        let arena = Arena::new();
        let tokens = lexer(b"mut x: i32;").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid = ScopeId {
            parent: None,
            owner: None,
            scopenum: 0,
            isglobal: true,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![Scope {
                scopeid: scopeid.clone(),
                symbols: vec![Symbol {
                    kind: SymbolKind::Mut,
                    ast: Some(asts[0]),
                    id: 0,
                    name: "x".to_string(),
                    scopeid: scopeid
                }],
            }]
        );
    }

    #[test]
    fn gensymtable_test3() {
        let arena = Arena::new();
        let tokens = lexer(b"fn x() {}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid = ScopeId {
            parent: None,
            owner: None,
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            parent: Some(asts[0]),
            owner: None,
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            parent: Some(asts[0]),
            owner: match asts[0] {
                Node::Stmt(Stmt::FunctionDefinition { body, .. }) => Some(body),
                _ => unreachable!(),
            },
            scopenum: 2,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![
                Scope {
                    scopeid: scopeid.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Function,
                        ast: Some(asts[0]),
                        id: 0,
                        name: "x".to_string(),
                        scopeid: scopeid.clone(),
                    }],
                },
                Scope {
                    scopeid: scopeid2,
                    symbols: Vec::new(),
                },
                Scope {
                    scopeid: scopeid3,
                    symbols: Vec::new(),
                }
            ],
        );
    }

    #[test]
    fn gensymtable_test4() {
        let arena = Arena::new();
        let tokens = lexer(b"struct X {}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid = ScopeId {
            parent: None,
            owner: None,
            scopenum: 0,
            isglobal: true,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![Scope {
                scopeid: scopeid.clone(),
                symbols: vec![Symbol {
                    kind: SymbolKind::Struct,
                    ast: Some(asts[0]),
                    id: 0,
                    name: "X".to_string(),
                    scopeid: scopeid.clone()
                },]
            }]
        );
    }

    #[test]
    fn gensymtable_test5() {
        let arena = Arena::new();
        let tokens = lexer(b"enum X: i32 {}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid = ScopeId {
            parent: None,
            owner: None,
            scopenum: 0,
            isglobal: true,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![Scope {
                scopeid: scopeid.clone(),
                symbols: vec![Symbol {
                    kind: SymbolKind::Enum,
                    ast: Some(asts[0]),
                    id: 0,
                    name: "X".to_string(),
                    scopeid: scopeid.clone(),
                }],
            }]
        );
    }

    #[test]
    fn gensymtable_test6() {
        let arena = Arena::new();
        let tokens = lexer(b"const x: i32 = 5; if (x > 5) {mut y: i32 = 10; const z: i32 = 15;} else {const t: i32 = 20;}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            parent: None,
            owner: None,
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            parent: match asts[1] {
                Node::Stmt(Stmt::ExprStmt { stmt: n, .. }) => Some(n),
                _ => unreachable!(),
            },
            owner: match asts[1] {
                Node::Stmt(Stmt::ExprStmt {
                    stmt: Node::Expr(Expr::If { then, .. }),
                    ..
                }) => Some(then),
                _ => unreachable!(),
            },
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            parent: match asts[1] {
                Node::Stmt(Stmt::ExprStmt { stmt: n, .. }) => Some(n),
                _ => unreachable!(),
            },
            owner: match asts[1] {
                Node::Stmt(Stmt::ExprStmt {
                    stmt: Node::Expr(Expr::If { elsebranch, .. }),
                    ..
                }) => Some(elsebranch.unwrap()),
                _ => unreachable!(),
            },
            scopenum: 2,
            isglobal: false,
        };

        assert_eq!(
            symtable.as_ref().unwrap()[0],
            Scope {
                scopeid: scopeid1.clone(),
                symbols: vec![Symbol {
                    kind: SymbolKind::Const,
                    ast: Some(asts[0]),
                    id: 0,
                    name: "x".to_string(),
                    scopeid: scopeid1.clone(),
                },],
            },
            "Assertion #1 failed."
        );
        assert_eq!(
            symtable.as_ref().unwrap()[1],
            Scope {
                scopeid: scopeid2.clone(),
                symbols: vec![
                    Symbol {
                        kind: SymbolKind::Mut,
                        ast: Some(match asts[1] {
                            Node::Stmt(Stmt::ExprStmt {
                                stmt: Node::Expr(Expr::If { then, .. }),
                                ..
                            }) => match then {
                                Node::Expr(Expr::Block { expr, .. }) => expr[0],
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        }),
                        id: 0,
                        name: "y".to_string(),
                        scopeid: scopeid2.clone(),
                    },
                    Symbol {
                        kind: SymbolKind::Const,
                        ast: Some(match asts[1] {
                            Node::Stmt(Stmt::ExprStmt {
                                stmt: Node::Expr(Expr::If { then, .. }),
                                ..
                            }) => match then {
                                Node::Expr(Expr::Block { expr, .. }) => expr[1],
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        }),
                        id: 1,
                        name: "z".to_string(),
                        scopeid: scopeid2.clone(),
                    },
                ],
            },
            "Assertion #2 failed."
        );
        assert_eq!(
            symtable.as_ref().unwrap()[2],
            Scope {
                scopeid: scopeid3.clone(),
                symbols: vec![Symbol {
                    kind: SymbolKind::Const,
                    ast: Some(match asts[1] {
                        Node::Stmt(Stmt::ExprStmt {
                            stmt: Node::Expr(Expr::If { elsebranch, .. }),
                            ..
                        }) => match elsebranch.unwrap() {
                            Node::Expr(Expr::Block { expr, .. }) => expr[0],
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    }),
                    id: 0,
                    name: "t".to_string(),
                    scopeid: scopeid3.clone(),
                },],
            },
            "Assertion #3 failed."
        );
    }

    #[test]
    fn gensymtable_test7() {
        let arena = Arena::new();
        let tokens = lexer(b"struct X { fn x(self*) {} }").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            parent: None,
            owner: None,
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            parent: Some(asts[0]),
            owner: Some(match asts[0] {
                Node::Stmt(Stmt::Struct { methods, .. }) => methods[0],
                _ => unreachable!(),
            }),
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            parent: Some(match asts[0] {
                Node::Stmt(Stmt::Struct { methods, .. }) => methods[0],
                _ => unreachable!(),
            }),
            owner: Some(match asts[0] {
                Node::Stmt(Stmt::Struct { methods, .. }) => match methods[0] {
                    Node::Stmt(Stmt::FunctionDefinition { body, .. }) => body,
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            }),
            scopenum: 1,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![
                Scope {
                    scopeid: scopeid1.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Struct,
                        ast: Some(asts[0]),
                        id: 0,
                        name: "X".to_string(),
                        scopeid: scopeid1,
                    }],
                },
                Scope {
                    scopeid: scopeid2.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Function,
                        ast: Some(match asts[0] {
                            Node::Stmt(Stmt::Struct { methods, .. }) => methods[0],
                            _ => unreachable!(),
                        }),
                        id: 0,
                        name: "x".to_string(),
                        scopeid: scopeid2,
                    }],
                },
                Scope {
                    scopeid: scopeid3.clone(),
                    symbols: Vec::new(),
                }
            ]
        );
    }

    #[test]
    fn gensymtable_test8() {
        let arena = Arena::new();
        let tokens = lexer(b"struct X { operator +(self*, other: X) -> X {} }").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            parent: None,
            owner: None,
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            parent: Some(asts[0]),
            owner: Some(match asts[0] {
                Node::Stmt(Stmt::Struct { overloads, .. }) => overloads[0],
                _ => unreachable!(),
            }),
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            parent: Some(match asts[0] {
                Node::Stmt(Stmt::Struct { overloads, .. }) => overloads[0],
                _ => unreachable!(),
            }),
            owner: None,
            scopenum: 2,
            isglobal: false,
        };
        let scopeid4 = ScopeId {
            parent: Some(match asts[0] {
                Node::Stmt(Stmt::Struct { overloads, .. }) => overloads[0],
                _ => unreachable!(),
            }),
            owner: Some(match asts[0] {
                Node::Stmt(Stmt::Struct { overloads, .. }) => match overloads[0] {
                    Node::Stmt(Stmt::Overload { block, .. }) => block,
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            }),
            scopenum: 3,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![
                Scope {
                    scopeid: scopeid1.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Struct,
                        ast: Some(asts[0]),
                        id: 0,
                        name: "X".to_string(),
                        scopeid: scopeid1,
                    }],
                },
                Scope {
                    scopeid: scopeid2.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Overload,
                        ast: Some(match asts[0] {
                            Node::Stmt(Stmt::Struct { overloads, .. }) => overloads[0],
                            _ => unreachable!(),
                        }),
                        id: 0,
                        name: "operator+".to_string(),
                        scopeid: scopeid2,
                    }],
                },
                Scope {
                    scopeid: scopeid3.clone(),
                    symbols: vec![
                        Symbol {
                            kind: SymbolKind::Parameter,
                            ast: Some(match asts[0] {
                                Node::Stmt(Stmt::Struct { overloads, .. }) => overloads[0],
                                _ => unreachable!(),
                            }),
                            id: 0,
                            name: "self".to_string(),
                            scopeid: scopeid3.clone(),
                        },
                        Symbol {
                            kind: SymbolKind::Parameter,
                            ast: Some(match asts[0] {
                                Node::Stmt(Stmt::Struct { overloads, .. }) => overloads[0],
                                _ => unreachable!(),
                            }),
                            id: 1,
                            name: "other".to_string(),
                            scopeid: scopeid3,
                        }
                    ],
                },
                Scope {
                    scopeid: scopeid4.clone(),
                    symbols: Vec::new(),
                }
            ]
        );
    }

    #[test]
    fn gensymtable_test9() {
        let arena = Arena::new();
        let tokens = lexer(b"enum X: i32 { fn x(self*) {} }").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            parent: None,
            owner: None,
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            parent: Some(asts[0]),
            owner: Some(match asts[0] {
                Node::Stmt(Stmt::Enum { methods, .. }) => methods[0],
                _ => unreachable!(),
            }),
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            parent: Some(match asts[0] {
                Node::Stmt(Stmt::Enum { methods, .. }) => methods[0],
                _ => unreachable!(),
            }),
            owner: Some(match asts[0] {
                Node::Stmt(Stmt::Enum { methods, .. }) => match methods[0] {
                    Node::Stmt(Stmt::FunctionDefinition { body, .. }) => body,
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            }),
            scopenum: 1,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![
                Scope {
                    scopeid: scopeid1.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Enum,
                        ast: Some(asts[0]),
                        id: 0,
                        name: "X".to_string(),
                        scopeid: scopeid1,
                    }],
                },
                Scope {
                    scopeid: scopeid2.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Function,
                        ast: Some(match asts[0] {
                            Node::Stmt(Stmt::Enum { methods, .. }) => methods[0],
                            _ => unreachable!(),
                        }),
                        id: 0,
                        name: "x".to_string(),
                        scopeid: scopeid2,
                    }],
                },
                Scope {
                    scopeid: scopeid3.clone(),
                    symbols: Vec::new(),
                }
            ]
        );
    }

    #[test]
    fn gensymtable_test10() {
        let arena = Arena::new();
        let tokens = lexer(b"enum X: i32 { operator +(self*, other: X) -> X {} }").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            parent: None,
            owner: None,
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            parent: Some(asts[0]),
            owner: Some(match asts[0] {
                Node::Stmt(Stmt::Enum { overloads, .. }) => overloads[0],
                _ => unreachable!(),
            }),
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            parent: Some(match asts[0] {
                Node::Stmt(Stmt::Enum { overloads, .. }) => overloads[0],
                _ => unreachable!(),
            }),
            owner: None,
            scopenum: 2,
            isglobal: false,
        };
        let scopeid4 = ScopeId {
            parent: Some(match asts[0] {
                Node::Stmt(Stmt::Enum { overloads, .. }) => overloads[0],
                _ => unreachable!(),
            }),
            owner: Some(match asts[0] {
                Node::Stmt(Stmt::Enum { overloads, .. }) => match overloads[0] {
                    Node::Stmt(Stmt::Overload { block, .. }) => block,
                    _ => unreachable!(),
                },
                _ => unreachable!(),
            }),
            scopenum: 3,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![
                Scope {
                    scopeid: scopeid1.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Enum,
                        ast: Some(asts[0]),
                        id: 0,
                        name: "X".to_string(),
                        scopeid: scopeid1,
                    }],
                },
                Scope {
                    scopeid: scopeid2.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Overload,
                        ast: Some(match asts[0] {
                            Node::Stmt(Stmt::Enum { overloads, .. }) => overloads[0],
                            _ => unreachable!(),
                        }),
                        id: 0,
                        name: "operator+".to_string(),
                        scopeid: scopeid2,
                    }],
                },
                Scope {
                    scopeid: scopeid3.clone(),
                    symbols: vec![
                        Symbol {
                            kind: SymbolKind::Parameter,
                            ast: Some(match asts[0] {
                                Node::Stmt(Stmt::Enum { overloads, .. }) => overloads[0],
                                _ => unreachable!(),
                            }),
                            id: 0,
                            name: "self".to_string(),
                            scopeid: scopeid3.clone(),
                        },
                        Symbol {
                            kind: SymbolKind::Parameter,
                            ast: Some(match asts[0] {
                                Node::Stmt(Stmt::Enum { overloads, .. }) => overloads[0],
                                _ => unreachable!(),
                            }),
                            id: 1,
                            name: "other".to_string(),
                            scopeid: scopeid3,
                        }
                    ],
                },
                Scope {
                    scopeid: scopeid4.clone(),
                    symbols: Vec::new(),
                }
            ]
        );
    }
}
