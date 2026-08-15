use crate::parser::parser::{AttemptType, Expr, Node, Stmt};
use crate::CodePlace;

#[derive(Debug, PartialEq, Clone)]
pub struct ScopeId {
    pub scopenum: usize,
    pub isglobal: bool,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Symbol {
    pub kind: SymbolKind,
    pub id: usize,
    pub name: String,
    pub scopeid: ScopeId,
}

#[derive(Debug, PartialEq)]
pub struct Scope {
    pub scopeid: ScopeId,
    pub symbols: Vec<Symbol>,
}

#[derive(Debug, PartialEq, Clone)]
pub enum SymbolKind {
    ForeachLoop,
    Attempt,
    Function,
    Overload,
    Parameter,
    Struct,
    Enum,
    Const,
    Mut,
}

#[derive(Hash, Debug, PartialEq, Eq)]
pub enum SymbolTableError {
    FunctionDeclInScope,
    StructDeclInScope,
    EnumDeclInScope,
}

fn gensym<'a, 'src>(
    ast: &'a Node<'a, 'src>,
    id: usize,
    isglobal: bool,
    scopeid: ScopeId,
) -> Option<Result<Symbol, (SymbolTableError, CodePlace)>> {
    match ast {
        Node::Stmt(Stmt::Const { name, .. }) => Some(Ok(Symbol {
            kind: SymbolKind::Const,
            id: id,
            name: name.to_string(),
            scopeid: scopeid,
        })),
        Node::Stmt(Stmt::Mut { name, .. }) => Some(Ok(Symbol {
            kind: SymbolKind::Mut,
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
                    id: id,
                    name: name.to_string(),
                    scopeid: scopeid,
                }))
            }
        }
        Node::Stmt(Stmt::Overload { op, .. }) => Some(Ok(Symbol {
            kind: SymbolKind::Overload,
            id: id,
            name: format!("operator{}", op),
            scopeid: scopeid,
        })),
        Node::Stmt(Stmt::Foreach { .. }) => Some(Ok(Symbol {
            kind: SymbolKind::ForeachLoop,
            id: id,
            name: "".to_string(),
            scopeid: scopeid,
        })),
        _ => None,
    }
}

pub fn gensymtable<'a, 'src>(
    asts: &[&'a Node<'a, 'src>],
) -> Result<
    (
        Vec<Scope>,
        Vec<Option<&'a Node<'a, 'src>>>,
        Vec<Option<&'a Node<'a, 'src>>>,
    ),
    Vec<(SymbolTableError, CodePlace)>,
> {
    let mut symboltable: Vec<Scope> = Vec::new();
    let mut errs: Vec<(SymbolTableError, CodePlace)> = Vec::new();
    let mut globalscopesyms: Vec<Symbol> = Vec::new();
    let mut definitions: Vec<Option<&'a Node<'a, 'src>>> = Vec::new();
    let mut scopes: Vec<Option<&'a Node<'a, 'src>>> = Vec::new();

    for ast in asts {
        ast.travel(
            &mut |n: &'a Node<'a, 'src>, _, level| match n {
                Node::Expr(Expr::Block { expr, .. }) => {
                    let scopeid = ScopeId {
                        scopenum: scopes.len() + 1,
                        isglobal: false,
                    };
                    let mut newsyms: Vec<Scope> = Vec::new();
                    scopes.push(Some(n));
                    let symbols = {
                        let mut syms: Vec<Symbol> = Vec::new();
                        for sym in expr {
                            match gensym(sym, definitions.len(), false, scopeid.clone()) {
                                Some(Ok(symentry)) => {
                                    match symentry.kind {
                                        SymbolKind::ForeachLoop => {
                                            let scopeid = ScopeId {
                                                scopenum: scopes.len() + 1,
                                                isglobal: false,
                                            };
                                            scopes.push(Some(match sym {
                                                Node::Stmt(Stmt::Foreach { body, .. }) => body,
                                                _ => unreachable!(),
                                            }));
                                            newsyms.push(Scope {
                                                scopeid: scopeid.clone(),
                                                symbols: vec![Symbol {
                                                    kind: SymbolKind::ForeachLoop,
                                                    id: definitions.len() - 1,
                                                    name: "".to_string(),
                                                    scopeid: scopeid,
                                                }],
                                            });
                                        }
                                        _ => (),
                                    }
                                    definitions.push(Some(sym));
                                    syms.push(symentry);
                                }
                                Some(Err(e)) => errs.push(e),
                                _ => (),
                            }
                        }
                        syms
                    };
                    symboltable.push(Scope {
                        scopeid: scopeid.clone(),
                        symbols: symbols,
                    });
                    symboltable.extend(newsyms);
                }
                _ if level == 0 => match gensym(
                    n,
                    definitions.len(),
                    true,
                    ScopeId {
                        scopenum: 0,
                        isglobal: true,
                    },
                ) {
                    Some(Ok(sym)) => {
                        definitions.push(Some(n));
                        globalscopesyms.push(sym.clone());
                        if sym.kind == SymbolKind::Struct || sym.kind == SymbolKind::Enum {
                            let methods: &[&'a Node<'a, 'src>] = match definitions[sym.id].unwrap()
                            {
                                Node::Stmt(Stmt::Struct { methods, .. })
                                | Node::Stmt(Stmt::Enum { methods, .. }) => methods.as_ref(),
                                _ => unreachable!(),
                            };
                            let overloads: &[&'a Node<'a, 'src>] = match definitions[sym.id]
                                .unwrap()
                            {
                                Node::Stmt(Stmt::Struct { overloads, .. })
                                | Node::Stmt(Stmt::Enum { overloads, .. }) => overloads.as_ref(),
                                _ => unreachable!(),
                            };
                            for method in methods {
                                let scopeid = ScopeId {
                                    scopenum: scopes.len() + 1,
                                    isglobal: false,
                                };
                                match gensym(method, definitions.len(), true, scopeid.clone()) {
                                    Some(Ok(type_method)) => {
                                        let method_parameters = match method {
                                            Node::Stmt(Stmt::FunctionDefinition {
                                                arguments,
                                                ..
                                            }) => arguments,
                                            _ => unreachable!(),
                                        };
                                        let mut symbols: Vec<Symbol> = vec![type_method];
                                        definitions.push(Some(method));
                                        for parameter in method_parameters {
                                            symbols.push(Symbol {
                                                kind: SymbolKind::Parameter,
                                                id: definitions.len(),
                                                name: parameter.0.to_string(),
                                                scopeid: scopeid.clone(),
                                            });
                                            definitions.push(Some(method));
                                        }

                                        symboltable.push(Scope {
                                            scopeid: scopeid,
                                            symbols: symbols,
                                        });
                                    }
                                    Some(Err(e)) => errs.push(e),
                                    _ => unreachable!(),
                                }
                                scopes.push(Some(method));
                            }

                            for overload in overloads {
                                let scopeid = ScopeId {
                                    scopenum: scopes.len() + 1,
                                    isglobal: false,
                                };
                                match gensym(overload, definitions.len(), true, scopeid.clone()) {
                                    Some(Ok(type_overload)) => {
                                        scopes.push(Some(overload));
                                        definitions.push(Some(overload));
                                        symboltable.push(Scope {
                                            scopeid: scopeid,
                                            symbols: vec![type_overload],
                                        });
                                        let scopeid = ScopeId {
                                            scopenum: scopes.len() + 1,
                                            isglobal: false,
                                        };
                                        symboltable.push(Scope {
                                            scopeid: scopeid.clone(),
                                            symbols: {
                                                let mut overloadsymbols = vec![Symbol {
                                                    kind: SymbolKind::Parameter,
                                                    id: {
                                                        definitions.push(Some(overload));
                                                        definitions.len() - 1
                                                    },
                                                    name: "self".to_string(),
                                                    scopeid: scopeid.clone(),
                                                }];

                                                let param2name = match overload {
                                                    Node::Stmt(Stmt::Overload {
                                                        other: Some(other),
                                                        ..
                                                    }) => Some(other.0.to_string()),
                                                    _ => None,
                                                };

                                                if let Some(n) = param2name {
                                                    overloadsymbols.push(Symbol {
                                                        kind: SymbolKind::Parameter,
                                                        id: {
                                                            definitions.push(Some(overload));
                                                            definitions.len() - 1
                                                        },
                                                        name: n.to_string(),
                                                        scopeid: scopeid.clone(),
                                                    });
                                                }

                                                overloadsymbols
                                            },
                                        });
                                        scopes.push(Some(overload));
                                    }
                                    Some(Err(e)) => errs.push(e),
                                    _ => unreachable!(),
                                }
                            }
                        } else if sym.kind == SymbolKind::Function {
                            let scopeid = ScopeId {
                                scopenum: scopes.len() + 1,
                                isglobal: false,
                            };
                            scopes.push(Some(n));
                            symboltable.push(Scope {
                                scopeid: scopeid.clone(),
                                symbols: {
                                    let mut parameters: Vec<Symbol> = Vec::new();
                                    let args = match n {
                                        Node::Stmt(Stmt::FunctionDefinition {
                                            arguments, ..
                                        }) => arguments,
                                        _ => unreachable!(),
                                    };

                                    for arg in args {
                                        parameters.push(Symbol {
                                            kind: SymbolKind::Parameter,
                                            id: definitions.len(),
                                            name: arg.0.to_string(),
                                            scopeid: scopeid.clone(),
                                        });
                                        definitions.push(Some(n));
                                    }

                                    parameters
                                },
                            });
                        } else if sym.kind == SymbolKind::ForeachLoop {
                            let scopeid = ScopeId {
                                scopenum: scopes.len() + 1,
                                isglobal: false,
                            };
                            scopes.push(Some(n));
                            symboltable.push(Scope {
                                scopeid: scopeid.clone(),
                                symbols: Vec::new(),
                            });
                        }
                    }
                    Some(Err(e)) => errs.push(e),
                    _ => (),
                },
                Node::Expr(Expr::Attempt { attempts, .. }) => {
                    for attempt in attempts {
                        match attempt.0 {
                            AttemptType::ValueMatch(Some(name))
                            | AttemptType::FailMatch(Some(name)) => {
                                let scopeid = ScopeId {
                                    scopenum: scopes.len() + 1,
                                    isglobal: false,
                                };
                                let sym = Symbol {
                                    kind: SymbolKind::Attempt,
                                    id: definitions.len(),
                                    name: name.to_string(),
                                    scopeid: scopeid.clone(),
                                };
                                symboltable.push(Scope {
                                    scopeid: scopeid,
                                    symbols: vec![sym],
                                });
                                definitions.push(Some(n));
                            }
                            _ => (),
                        }
                        scopes.push(Some(n));
                    }
                }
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
                scopenum: 0,
                isglobal: true,
            },
            symbols: globalscopesyms,
        },
    );
    scopes.insert(0, None);

    if errs.len() != 0 {
        Err(errs)
    } else {
        Ok((symboltable, definitions, scopes))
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
            scopenum: 0,
            isglobal: true,
        };

        assert_eq!(
            symtable.unwrap(),
            (
                vec![Scope {
                    scopeid: scopeid.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Const,
                        id: 0,
                        name: "x".to_string(),
                        scopeid: scopeid,
                    }],
                }],
                vec![Some(asts[0])],
                vec![None]
            )
        );
    }

    #[test]
    fn gensymtable_test2() {
        let arena = Arena::new();
        let tokens = lexer(b"mut x: i32;").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid = ScopeId {
            scopenum: 0,
            isglobal: true,
        };

        assert_eq!(
            symtable.unwrap(),
            (
                vec![Scope {
                    scopeid: scopeid.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Mut,
                        id: 0,
                        name: "x".to_string(),
                        scopeid: scopeid
                    }],
                }],
                vec![Some(asts[0])],
                vec![None]
            )
        );
    }

    #[test]
    fn gensymtable_test3() {
        let arena = Arena::new();
        let tokens = lexer(b"fn x() {}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid = ScopeId {
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            scopenum: 1,
            isglobal: false,
        };
        let fncbody = match asts[0] {
            Node::Stmt(Stmt::FunctionDefinition { body, .. }) => Some(*body),
            _ => unreachable!(),
        };
        let scopeid3 = ScopeId {
            scopenum: 2,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            (
                vec![
                    Scope {
                        scopeid: scopeid.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::Function,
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
                vec![Some(asts[0])],
                vec![None, Some(asts[0]), fncbody]
            ),
        );
    }

    #[test]
    fn gensymtable_test4() {
        let arena = Arena::new();
        let tokens = lexer(b"struct X {}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid = ScopeId {
            scopenum: 0,
            isglobal: true,
        };

        assert_eq!(
            symtable.unwrap(),
            (
                vec![Scope {
                    scopeid: scopeid.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Struct,
                        id: 0,
                        name: "X".to_string(),
                        scopeid: scopeid.clone()
                    },]
                }],
                vec![Some(asts[0])],
                vec![None]
            )
        );
    }

    #[test]
    fn gensymtable_test5() {
        let arena = Arena::new();
        let tokens = lexer(b"enum X: i32 {}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid = ScopeId {
            scopenum: 0,
            isglobal: true,
        };

        assert_eq!(
            symtable.unwrap(),
            (
                vec![Scope {
                    scopeid: scopeid.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Enum,
                        id: 0,
                        name: "X".to_string(),
                        scopeid: scopeid.clone(),
                    }],
                }],
                vec![Some(asts[0])],
                vec![None]
            )
        );
    }

    #[test]
    fn gensymtable_test6() {
        let arena = Arena::new();
        let tokens = lexer(b"const x: i32 = 5; if (x > 5) {mut y: i32 = 10; const z: i32 = 15;} else {const t: i32 = 20;}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            scopenum: 2,
            isglobal: false,
        };

        assert_eq!(
            symtable.as_ref().unwrap().1,
            vec![
                Some(asts[0]),
                Some(match asts[1] {
                    Node::Stmt(Stmt::ExprStmt {
                        stmt: Node::Expr(Expr::If { then, .. }),
                        ..
                    }) => match then {
                        Node::Expr(Expr::Block { expr, .. }) => expr[0],
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }),
                Some(match asts[1] {
                    Node::Stmt(Stmt::ExprStmt {
                        stmt: Node::Expr(Expr::If { then, .. }),
                        ..
                    }) => match then {
                        Node::Expr(Expr::Block { expr, .. }) => expr[1],
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                }),
                Some(match asts[1] {
                    Node::Stmt(Stmt::ExprStmt {
                        stmt: Node::Expr(Expr::If { elsebranch, .. }),
                        ..
                    }) => match elsebranch.unwrap() {
                        Node::Expr(Expr::Block { expr, .. }) => expr[0],
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                })
            ],
            "Assertion #1 failed."
        );
        assert_eq!(
            symtable.as_ref().unwrap().2,
            vec![
                None,
                match asts[1] {
                    Node::Stmt(Stmt::ExprStmt {
                        stmt: Node::Expr(Expr::If { then, .. }),
                        ..
                    }) => Some(*then),
                    _ => unreachable!(),
                },
                match asts[1] {
                    Node::Stmt(Stmt::ExprStmt {
                        stmt: Node::Expr(Expr::If { elsebranch, .. }),
                        ..
                    }) => Some(elsebranch.unwrap()),
                    _ => unreachable!(),
                }
            ],
            "Assertion #2 failed."
        );
        assert_eq!(
            symtable.as_ref().unwrap().0[0],
            Scope {
                scopeid: scopeid1.clone(),
                symbols: vec![Symbol {
                    kind: SymbolKind::Const,
                    id: 0,
                    name: "x".to_string(),
                    scopeid: scopeid1.clone(),
                },],
            },
            "Assertion #3 failed."
        );
        assert_eq!(
            symtable.as_ref().unwrap().0[1],
            Scope {
                scopeid: scopeid2.clone(),
                symbols: vec![
                    Symbol {
                        kind: SymbolKind::Mut,
                        id: 1,
                        name: "y".to_string(),
                        scopeid: scopeid2.clone(),
                    },
                    Symbol {
                        kind: SymbolKind::Const,
                        id: 2,
                        name: "z".to_string(),
                        scopeid: scopeid2.clone(),
                    },
                ],
            },
            "Assertion #4 failed."
        );
        assert_eq!(
            symtable.as_ref().unwrap().0[2],
            Scope {
                scopeid: scopeid3.clone(),
                symbols: vec![Symbol {
                    kind: SymbolKind::Const,
                    id: 3,
                    name: "t".to_string(),
                    scopeid: scopeid3.clone(),
                },],
            },
            "Assertion #5 failed."
        );
    }

    #[test]
    fn gensymtable_test7() {
        let arena = Arena::new();
        let tokens = lexer(b"struct X { fn x(self*) {} }").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            scopenum: 2,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            (
                vec![
                    Scope {
                        scopeid: scopeid1.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::Struct,
                            id: 0,
                            name: "X".to_string(),
                            scopeid: scopeid1,
                        }],
                    },
                    Scope {
                        scopeid: scopeid2.clone(),
                        symbols: vec![
                            Symbol {
                                kind: SymbolKind::Function,
                                id: 1,
                                name: "x".to_string(),
                                scopeid: scopeid2.clone(),
                            },
                            Symbol {
                                kind: SymbolKind::Parameter,
                                id: 2,
                                name: "self".to_string(),
                                scopeid: scopeid2,
                            }
                        ],
                    },
                    Scope {
                        scopeid: scopeid3.clone(),
                        symbols: Vec::new(),
                    }
                ],
                vec![
                    Some(asts[0]),
                    Some(match asts[0] {
                        Node::Stmt(Stmt::Struct { methods, .. }) => methods[0],
                        _ => unreachable!(),
                    }),
                    Some(match asts[0] {
                        Node::Stmt(Stmt::Struct { methods, .. }) => methods[0],
                        _ => unreachable!(),
                    })
                ],
                vec![
                    None,
                    match asts[0] {
                        Node::Stmt(Stmt::Struct { methods, .. }) => Some(methods[0]),
                        _ => unreachable!(),
                    },
                    match asts[0] {
                        Node::Stmt(Stmt::Struct { methods, .. }) => match methods[0] {
                            Node::Stmt(Stmt::FunctionDefinition { body, .. }) => Some(body),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    }
                ]
            )
        );
    }

    #[test]
    fn gensymtable_test8() {
        let arena = Arena::new();
        let tokens = lexer(b"struct X { operator +(self*, other: X) -> X {} }").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            scopenum: 2,
            isglobal: false,
        };
        let scopeid4 = ScopeId {
            scopenum: 3,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            (
                vec![
                    Scope {
                        scopeid: scopeid1.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::Struct,
                            id: 0,
                            name: "X".to_string(),
                            scopeid: scopeid1,
                        }],
                    },
                    Scope {
                        scopeid: scopeid2.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::Overload,
                            id: 1,
                            name: "operator+".to_string(),
                            scopeid: scopeid2,
                        }],
                    },
                    Scope {
                        scopeid: scopeid3.clone(),
                        symbols: vec![
                            Symbol {
                                kind: SymbolKind::Parameter,
                                id: 2,
                                name: "self".to_string(),
                                scopeid: scopeid3.clone(),
                            },
                            Symbol {
                                kind: SymbolKind::Parameter,
                                id: 3,
                                name: "other".to_string(),
                                scopeid: scopeid3,
                            }
                        ],
                    },
                    Scope {
                        scopeid: scopeid4.clone(),
                        symbols: Vec::new(),
                    }
                ],
                vec![
                    Some(asts[0]),
                    match asts[0] {
                        Node::Stmt(Stmt::Struct { overloads, .. }) => Some(overloads[0]),
                        _ => unreachable!(),
                    },
                    match asts[0] {
                        Node::Stmt(Stmt::Struct { overloads, .. }) => Some(overloads[0]),
                        _ => unreachable!(),
                    },
                    match asts[0] {
                        Node::Stmt(Stmt::Struct { overloads, .. }) => Some(overloads[0]),
                        _ => unreachable!(),
                    }
                ],
                vec![
                    None,
                    Some(match asts[0] {
                        Node::Stmt(Stmt::Struct { overloads, .. }) => overloads[0],
                        _ => unreachable!(),
                    }),
                    Some(match asts[0] {
                        Node::Stmt(Stmt::Struct { overloads, .. }) => overloads[0],
                        _ => unreachable!(),
                    }),
                    Some(match asts[0] {
                        Node::Stmt(Stmt::Struct { overloads, .. }) => match overloads[0] {
                            Node::Stmt(Stmt::Overload { block, .. }) => block,
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    }),
                ],
            )
        );
    }

    #[test]
    fn gensymtable_test9() {
        let arena = Arena::new();
        let tokens = lexer(b"enum X: i32 { fn x(self*) {} }").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            scopenum: 2,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            (
                vec![
                    Scope {
                        scopeid: scopeid1.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::Enum,
                            id: 0,
                            name: "X".to_string(),
                            scopeid: scopeid1,
                        }],
                    },
                    Scope {
                        scopeid: scopeid2.clone(),
                        symbols: vec![
                            Symbol {
                                kind: SymbolKind::Function,
                                id: 1,
                                name: "x".to_string(),
                                scopeid: scopeid2.clone(),
                            },
                            Symbol {
                                kind: SymbolKind::Parameter,
                                id: 2,
                                name: "self".to_string(),
                                scopeid: scopeid2,
                            }
                        ],
                    },
                    Scope {
                        scopeid: scopeid3.clone(),
                        symbols: Vec::new(),
                    }
                ],
                vec![
                    Some(asts[0]),
                    Some(match asts[0] {
                        Node::Stmt(Stmt::Enum { methods, .. }) => methods[0],
                        _ => unreachable!(),
                    }),
                    Some(match asts[0] {
                        Node::Stmt(Stmt::Enum { methods, .. }) => methods[0],
                        _ => unreachable!(),
                    })
                ],
                vec![
                    None,
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { methods, .. }) => Some(methods[0]),
                        _ => unreachable!(),
                    },
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { methods, .. }) => match methods[0] {
                            Node::Stmt(Stmt::FunctionDefinition { body, .. }) => Some(body),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    }
                ]
            )
        );
    }

    #[test]
    fn gensymtable_test10() {
        let arena = Arena::new();
        let tokens = lexer(b"enum X: i32 { operator +(self*, other: X) -> X {} }").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            scopenum: 2,
            isglobal: false,
        };
        let scopeid4 = ScopeId {
            scopenum: 3,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            (
                vec![
                    Scope {
                        scopeid: scopeid1.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::Enum,
                            id: 0,
                            name: "X".to_string(),
                            scopeid: scopeid1,
                        }],
                    },
                    Scope {
                        scopeid: scopeid2.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::Overload,
                            id: 1,
                            name: "operator+".to_string(),
                            scopeid: scopeid2,
                        }],
                    },
                    Scope {
                        scopeid: scopeid3.clone(),
                        symbols: vec![
                            Symbol {
                                kind: SymbolKind::Parameter,
                                id: 2,
                                name: "self".to_string(),
                                scopeid: scopeid3.clone(),
                            },
                            Symbol {
                                kind: SymbolKind::Parameter,
                                id: 3,
                                name: "other".to_string(),
                                scopeid: scopeid3,
                            }
                        ],
                    },
                    Scope {
                        scopeid: scopeid4.clone(),
                        symbols: Vec::new(),
                    }
                ],
                vec![
                    Some(asts[0]),
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { overloads, .. }) => Some(overloads[0]),
                        _ => unreachable!(),
                    },
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { overloads, .. }) => Some(overloads[0]),
                        _ => unreachable!(),
                    },
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { overloads, .. }) => Some(overloads[0]),
                        _ => unreachable!(),
                    }
                ],
                vec![
                    None,
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { overloads, .. }) => Some(overloads[0]),
                        _ => unreachable!(),
                    },
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { overloads, .. }) => Some(overloads[0]),
                        _ => unreachable!(),
                    },
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { overloads, .. }) => match overloads[0] {
                            Node::Stmt(Stmt::Overload { block, .. }) => Some(block),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    }
                ]
            )
        );
    }

    #[test]
    fn gensymtable_test11() {
        let arena = Arena::new();
        let tokens = lexer(b"foreach (x: i32 in arr) {}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            scopenum: 2,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            (
                vec![
                    Scope {
                        scopeid: scopeid1.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::ForeachLoop,
                            id: 0,
                            name: "".to_string(),
                            scopeid: scopeid1.clone(),
                        }],
                    },
                    Scope {
                        scopeid: scopeid2.clone(),
                        symbols: Vec::new(),
                    },
                    Scope {
                        scopeid: scopeid3.clone(),
                        symbols: Vec::new(),
                    },
                ],
                vec![Some(asts[0])],
                vec![
                    None,
                    Some(asts[0]),
                    match asts[0] {
                        Node::Stmt(Stmt::Foreach { body, .. }) => Some(body),
                        _ => unreachable!(),
                    },
                ]
            )
        );
    }

    #[test]
    fn gensymtable_test12() {
        let arena = Arena::new();
        let tokens = lexer(b"enum X: i32 { operator ++(self*) -> X {} }").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            scopenum: 2,
            isglobal: false,
        };
        let scopeid4 = ScopeId {
            scopenum: 3,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            (
                vec![
                    Scope {
                        scopeid: scopeid1.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::Enum,
                            id: 0,
                            name: "X".to_string(),
                            scopeid: scopeid1,
                        }],
                    },
                    Scope {
                        scopeid: scopeid2.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::Overload,
                            id: 1,
                            name: "operator++".to_string(),
                            scopeid: scopeid2,
                        }],
                    },
                    Scope {
                        scopeid: scopeid3.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::Parameter,
                            id: 2,
                            name: "self".to_string(),
                            scopeid: scopeid3.clone(),
                        },],
                    },
                    Scope {
                        scopeid: scopeid4.clone(),
                        symbols: Vec::new(),
                    }
                ],
                vec![
                    Some(asts[0]),
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { overloads, .. }) => Some(overloads[0]),
                        _ => unreachable!(),
                    },
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { overloads, .. }) => Some(overloads[0]),
                        _ => unreachable!(),
                    },
                ],
                vec![
                    None,
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { overloads, .. }) => Some(overloads[0]),
                        _ => unreachable!(),
                    },
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { overloads, .. }) => Some(overloads[0]),
                        _ => unreachable!(),
                    },
                    match asts[0] {
                        Node::Stmt(Stmt::Enum { overloads, .. }) => match overloads[0] {
                            Node::Stmt(Stmt::Overload { block, .. }) => Some(block),
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    }
                ]
            )
        );
    }

    #[test]
    fn gensymtable_test13() {
        let arena = Arena::new();
        let tokens = lexer(b"attempt (x) { value(n) => (), fail(e) => (), }").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scopeid1 = ScopeId {
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            scopenum: 1,
            isglobal: false,
        };
        let scopeid3 = ScopeId {
            scopenum: 2,
            isglobal: false,
        };
        let attempt = Some(match asts[0] {
            Node::Stmt(Stmt::ExprStmt { stmt, .. }) => *stmt,
            _ => unreachable!(),
        });

        assert_eq!(
            symtable.unwrap(),
            (
                vec![
                    Scope {
                        scopeid: scopeid1.clone(),
                        symbols: Vec::new(),
                    },
                    Scope {
                        scopeid: scopeid2.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::Attempt,
                            id: 0,
                            name: "n".to_string(),
                            scopeid: scopeid2.clone(),
                        }],
                    },
                    Scope {
                        scopeid: scopeid3.clone(),
                        symbols: vec![Symbol {
                            kind: SymbolKind::Attempt,
                            id: 1,
                            name: "e".to_string(),
                            scopeid: scopeid3.clone(),
                        }],
                    }
                ],
                vec![attempt, attempt,],
                vec![None, attempt, attempt]
            )
        );
    }
}
