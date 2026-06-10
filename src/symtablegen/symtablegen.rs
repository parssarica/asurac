use crate::parser::parser::{Expr, Node, Stmt};
use crate::CodePlace;

#[derive(Debug, PartialEq, Clone)]
pub struct ScopeId<'a, 'src> {
    parent: Option<&'a Node<'a, 'src>>,
    owner: &'a Node<'a, 'src>,
    scopenum: usize,
    isglobal: bool,
}

#[derive(Debug, PartialEq)]
pub struct Symbol<'a, 'src> {
    kind: SymbolKind,
    ast: &'a Node<'a, 'src>,
    id: usize,
    name: &'src str,
    scopeid: ScopeId<'a, 'src>,
}

#[derive(Debug, PartialEq)]
pub struct Scope<'a, 'src> {
    scopeid: ScopeId<'a, 'src>,
    symbols: Vec<Symbol<'a, 'src>>,
}

#[derive(Debug, PartialEq)]
pub enum SymbolKind {
    Function,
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
            ast: ast,
            id: id,
            name: name,
            scopeid: scopeid,
        })),
        Node::Stmt(Stmt::Mut { name, .. }) => Some(Ok(Symbol {
            kind: SymbolKind::Mut,
            ast: ast,
            id: id,
            name: name,
            scopeid: scopeid,
        })),
        Node::Stmt(Stmt::Enum { enumname, pos, .. }) => {
            if !isglobal {
                Some(Err((SymbolTableError::EnumDeclInScope, *pos)))
            } else {
                Some(Ok(Symbol {
                    kind: SymbolKind::Enum,
                    ast: ast,
                    id: id,
                    name: enumname,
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
                    ast: ast,
                    id: id,
                    name: name,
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
                    ast: ast,
                    id: id,
                    name: name,
                    scopeid: scopeid,
                }))
            }
        }
        _ => None,
    }
}

pub fn gensymtable<'a, 'src>(
    asts: &[&'a Node<'a, 'src>],
) -> Result<Vec<Scope<'a, 'src>>, Vec<(SymbolTableError, CodePlace)>> {
    let mut symboltable: Vec<Scope<'a, 'src>> = Vec::new();
    let mut scopenum = 0;
    let mut globid = 0;
    let mut errs: Vec<(SymbolTableError, CodePlace)> = Vec::new();

    for ast in asts {
        ast.travel(
            &mut |n: &'a Node<'a, 'src>, parent, level| match n {
                Node::Expr(Expr::Block { expr, .. }) => {
                    let scopeid = ScopeId {
                        parent: parent,
                        owner: n,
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
                        owner: n,
                        scopenum: scopenum,
                        isglobal: true,
                    },
                ) {
                    Some(Ok(sym)) => {
                        symboltable.push(Scope {
                            scopeid: ScopeId {
                                parent: None,
                                owner: n,
                                scopenum: scopenum,
                                isglobal: true,
                            },
                            symbols: vec![sym],
                        });
                        globid += 1;
                        scopenum += 1;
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
            owner: asts[0],
            scopenum: 0,
            isglobal: true,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![Scope {
                scopeid: scopeid.clone(),
                symbols: vec![Symbol {
                    kind: SymbolKind::Const,
                    ast: asts[0],
                    id: 0,
                    name: "x",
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
            owner: asts[0],
            scopenum: 0,
            isglobal: true,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![Scope {
                scopeid: scopeid.clone(),
                symbols: vec![Symbol {
                    kind: SymbolKind::Mut,
                    ast: asts[0],
                    id: 0,
                    name: "x",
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
            owner: asts[0],
            scopenum: 0,
            isglobal: true,
        };
        let scopeid2 = ScopeId {
            parent: Some(asts[0]),
            owner: match asts[0] {
                Node::Stmt(Stmt::FunctionDefinition { body, .. }) => body,
                _ => unreachable!(),
            },
            scopenum: 1,
            isglobal: false,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![
                Scope {
                    scopeid: scopeid.clone(),
                    symbols: vec![Symbol {
                        kind: SymbolKind::Function,
                        ast: asts[0],
                        id: 0,
                        name: "x",
                        scopeid: scopeid.clone(),
                    }],
                },
                Scope {
                    scopeid: scopeid2.clone(),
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
            owner: asts[0],
            scopenum: 0,
            isglobal: true,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![Scope {
                scopeid: scopeid.clone(),
                symbols: vec![Symbol {
                    kind: SymbolKind::Struct,
                    ast: asts[0],
                    id: 0,
                    name: "X",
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
            owner: asts[0],
            scopenum: 0,
            isglobal: true,
        };

        assert_eq!(
            symtable.unwrap(),
            vec![Scope {
                scopeid: scopeid.clone(),
                symbols: vec![Symbol {
                    kind: SymbolKind::Enum,
                    ast: asts[0],
                    id: 0,
                    name: "X",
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
            owner: asts[0],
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
                }) => then,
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
                }) => elsebranch.unwrap(),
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
                    ast: asts[0],
                    id: 0,
                    name: "x",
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
                        ast: match asts[1] {
                            Node::Stmt(Stmt::ExprStmt {
                                stmt: Node::Expr(Expr::If { then, .. }),
                                ..
                            }) => match then {
                                Node::Expr(Expr::Block { expr, .. }) => expr[0],
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        },
                        id: 0,
                        name: "y",
                        scopeid: scopeid2.clone(),
                    },
                    Symbol {
                        kind: SymbolKind::Const,
                        ast: match asts[1] {
                            Node::Stmt(Stmt::ExprStmt {
                                stmt: Node::Expr(Expr::If { then, .. }),
                                ..
                            }) => match then {
                                Node::Expr(Expr::Block { expr, .. }) => expr[1],
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        },
                        id: 1,
                        name: "z",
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
                    ast: match asts[1] {
                        Node::Stmt(Stmt::ExprStmt {
                            stmt: Node::Expr(Expr::If { elsebranch, .. }),
                            ..
                        }) => match elsebranch.unwrap() {
                            Node::Expr(Expr::Block { expr, .. }) => expr[0],
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    },
                    id: 0,
                    name: "t",
                    scopeid: scopeid3.clone(),
                },],
            },
            "Assertion #3 failed."
        );
    }
}
