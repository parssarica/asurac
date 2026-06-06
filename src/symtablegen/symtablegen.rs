use crate::common::Either;
use crate::lexer::lexer::lexer;
use crate::parser::parser::{parse, Expr, Node, Stmt};
use crate::CodePlace;
use typed_arena::Arena;

#[derive(Debug, PartialEq)]
pub struct Symbol<'a, 'src> {
    kind: SymbolKind,
    ast: &'a Node<'a, 'src>,
    id: usize,
    scope: Scope<'a, 'src>,
}

#[derive(Debug, PartialEq, Clone)]
pub struct Scope<'a, 'src> {
    parent: Option<&'a Node<'a, 'src>>,
    owner: &'a Node<'a, 'src>,
    isglobal: bool,
}

#[derive(Debug, PartialEq)]
pub enum SymbolKind {
    Function,
    Struct,
    Enum,
    GlobalConst,
    GlobalMut,
}

#[derive(Debug, PartialEq)]
pub enum SymbolTableError {
    FunctionDeclInScope,
    StructDeclInScope,
    EnumDeclInScope,
}

fn create_scopes<'a, 'src>(
    asts: &[&'a Node<'a, 'src>],
    parent: Option<&'a Node<'a, 'src>>,
) -> Vec<Scope<'a, 'src>> {
    let mut scopes: Vec<Scope<'a, 'src>> = Vec::new();

    for ast in asts {
        match ast {
            Node::Stmt(Stmt::Const { value, .. }) if value.is_some() => {
                scopes.extend(create_scopes(&[value.unwrap()], Some(ast)));
            }
            Node::Stmt(Stmt::Mut { value, .. }) if value.is_some() => {
                scopes.extend(create_scopes(&[value.unwrap()], Some(ast)));
            }
            Node::Stmt(Stmt::While { cond, body, .. }) => {
                scopes.extend(create_scopes(&[cond], Some(ast)));
                scopes.extend(create_scopes(&[body], Some(ast)));
            }
            Node::Stmt(Stmt::For {
                init,
                cond,
                update,
                body,
                ..
            }) => {
                if let Some(n) = init {
                    scopes.extend(create_scopes(&[n], Some(ast)));
                }

                if let Some(n) = cond {
                    scopes.extend(create_scopes(&[n], Some(ast)));
                }

                if let Some(n) = update {
                    scopes.extend(create_scopes(&[n], Some(ast)));
                }

                scopes.extend(create_scopes(&[body], Some(ast)));
            }
            Node::Stmt(Stmt::Foreach { iter, body, .. }) => {
                scopes.extend(create_scopes(&[iter], Some(ast)));
                scopes.extend(create_scopes(&[body], Some(ast)));
            }
            Node::Stmt(Stmt::FunctionDefinition { body, .. }) => {
                scopes.extend(create_scopes(&[body], Some(ast)));
            }
            Node::Stmt(Stmt::Struct {
                methods, overloads, ..
            })
            | Node::Stmt(Stmt::Enum {
                methods, overloads, ..
            }) => {
                for method in methods {
                    scopes.extend(create_scopes(&[method], Some(ast)));
                }

                for overload in overloads {
                    scopes.extend(create_scopes(&[overload], Some(ast)));
                }
            }
            Node::Stmt(Stmt::Defer { stmt, .. }) => {
                scopes.extend(create_scopes(&[stmt], Some(ast)));
            }
            Node::Stmt(Stmt::Overload { block, .. }) => {
                scopes.extend(create_scopes(&[block], Some(ast)));
            }
            Node::Stmt(Stmt::ExprStmt { stmt, .. }) => {
                scopes.extend(create_scopes(&[stmt], Some(ast)));
            }
            Node::Expr(Expr::Block { expr, .. }) => {
                scopes.push(Scope {
                    parent: parent,
                    owner: ast,
                    isglobal: parent.is_none(),
                });
                for i in expr {
                    scopes.extend(create_scopes(&[i], Some(ast)));
                }
            }
            Node::Expr(Expr::Tuple { expr, .. }) => {
                for i in expr {
                    scopes.extend(create_scopes(&[i], Some(ast)));
                }
            }
            Node::Expr(Expr::If {
                condition,
                then,
                elsebranch,
                ..
            }) => {
                scopes.extend(create_scopes(&[condition], Some(ast)));
                scopes.extend(create_scopes(&[then], Some(ast)));
                if let Some(n) = elsebranch {
                    scopes.extend(create_scopes(&[n], Some(ast)));
                }
            }
            Node::Expr(Expr::Call { func, args, .. }) => {
                scopes.extend(create_scopes(&[func], Some(ast)));
                for arg in args {
                    scopes.extend(create_scopes(&[arg], Some(ast)));
                }
            }
            Node::Expr(Expr::New { ty, .. }) => match ty {
                Either::Right(n) => scopes.extend(create_scopes(&[n], Some(ast))),
                _ => (),
            },
            Node::Expr(Expr::StructObj {
                structobj, fields, ..
            }) => {
                scopes.extend(create_scopes(&[structobj], Some(ast)));
                for field in fields {
                    scopes.extend(create_scopes(&[field.1], Some(ast)));
                }
            }
            Node::Expr(Expr::Member { obj, .. }) => {
                scopes.extend(create_scopes(&[obj], Some(ast)));
            }
            Node::Expr(Expr::IncrementPrefix { expr, .. }) => {
                scopes.extend(create_scopes(&[expr], Some(ast)));
            }
            Node::Expr(Expr::IncrementPostfix { expr, .. }) => {
                scopes.extend(create_scopes(&[expr], Some(ast)));
            }
            Node::Expr(Expr::DecrementPrefix { expr, .. }) => {
                scopes.extend(create_scopes(&[expr], Some(ast)));
            }
            Node::Expr(Expr::DecrementPostfix { expr, .. }) => {
                scopes.extend(create_scopes(&[expr], Some(ast)));
            }
            Node::Expr(Expr::Array { expr, .. }) => {
                for i in expr {
                    scopes.extend(create_scopes(&[i], Some(ast)));
                }
            }
            Node::Expr(Expr::Move { expr, .. }) => {
                scopes.extend(create_scopes(&[expr], Some(ast)));
            }
            Node::Expr(Expr::Index { obj, index, .. }) => {
                scopes.extend(create_scopes(&[obj], Some(ast)));
                scopes.extend(create_scopes(&[index], Some(ast)));
            }
            Node::Expr(Expr::Dereference { expr, .. }) => {
                scopes.extend(create_scopes(&[expr], Some(ast)));
            }
            Node::Expr(Expr::Attempt {
                value,
                valueexpr,
                nullfailexpr,
                ..
            }) => {
                scopes.extend(create_scopes(&[value], Some(ast)));
                scopes.extend(create_scopes(&[valueexpr], Some(ast)));
                scopes.extend(create_scopes(&[nullfailexpr], Some(ast)));
            }
            Node::Expr(Expr::Default { expr, .. }) => {
                scopes.extend(create_scopes(&[expr], Some(ast)));
            }
            Node::Expr(Expr::Return { expr, .. }) => {
                scopes.extend(create_scopes(&[expr], Some(ast)));
            }
            Node::Expr(Expr::Match { value, matches, .. }) => {
                scopes.extend(create_scopes(&[value], Some(ast)));
                for matched in matches {
                    scopes.extend(create_scopes(&[matched.1], Some(ast)));
                }
            }
            Node::Expr(Expr::Free { expr, .. }) => {
                scopes.extend(create_scopes(&[expr], Some(ast)));
            }
            Node::Expr(Expr::Yield { expr, .. }) => {
                scopes.extend(create_scopes(&[expr], Some(ast)));
            }
            _ => (),
        }
    }

    scopes
}

pub fn gensymtable<'a, 'src>(
    asts: &[&'a Node<'a, 'src>],
) -> Result<Vec<Symbol<'a, 'src>>, Vec<(SymbolTableError, CodePlace)>> {
    let mut symboltable: Vec<Symbol<'a, 'src>> = Vec::new();
    let mut id: usize = 0;
    let scopes = create_scopes(asts, None);

    for ast in asts {
        match ast {
            Node::Stmt(Stmt::Const { .. }) => {
                symboltable.push(Symbol {
                    kind: SymbolKind::GlobalConst,
                    ast: ast,
                    id: id,
                    scope: {
                        if let Some(n) = scopes.get(0) {
                            n.clone()
                        } else {
                            Scope {
                                parent: None,
                                owner: ast,
                                isglobal: true,
                            }
                        }
                    },
                });
                id += 1;
            }
            Node::Stmt(Stmt::Mut { .. }) => {
                symboltable.push(Symbol {
                    kind: SymbolKind::GlobalMut,
                    ast: ast,
                    id: id,
                    scope: {
                        if let Some(n) = scopes.get(0) {
                            n.clone()
                        } else {
                            Scope {
                                parent: None,
                                owner: ast,
                                isglobal: true,
                            }
                        }
                    },
                });
                id += 1;
            }
            Node::Stmt(Stmt::Enum { .. }) => {
                symboltable.push(Symbol {
                    kind: SymbolKind::Enum,
                    ast: ast,
                    id: id,
                    scope: {
                        if let Some(n) = scopes.get(0) {
                            n.clone()
                        } else {
                            Scope {
                                parent: None,
                                owner: ast,
                                isglobal: true,
                            }
                        }
                    },
                });
                id += 1;
            }
            Node::Stmt(Stmt::Struct { .. }) => {
                symboltable.push(Symbol {
                    kind: SymbolKind::Struct,
                    ast: ast,
                    id: id,
                    scope: {
                        if let Some(n) = scopes.get(0) {
                            n.clone()
                        } else {
                            Scope {
                                parent: None,
                                owner: ast,
                                isglobal: true,
                            }
                        }
                    },
                });
                id += 1;
            }
            Node::Stmt(Stmt::FunctionDefinition { .. }) => {
                symboltable.push(Symbol {
                    kind: SymbolKind::Function,
                    ast: ast,
                    id: id,
                    scope: {
                        if let Some(n) = scopes.get(0) {
                            n.clone()
                        } else {
                            Scope {
                                parent: None,
                                owner: ast,
                                isglobal: true,
                            }
                        }
                    },
                });
                id += 1;
            }
            _ => (),
        }
    }

    Ok(symboltable)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn gensymtable_test1() {
        let arena = Arena::new();
        let tokens = lexer(b"const x: i32;").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);

        assert_eq!(
            symtable.unwrap(),
            vec![Symbol {
                kind: SymbolKind::GlobalConst,
                ast: asts[0],
                id: 0,
                scope: Scope {
                    parent: None,
                    owner: asts[0],
                    isglobal: true,
                },
            }]
        );
    }

    #[test]
    fn gensymtable_test2() {
        let arena = Arena::new();
        let tokens = lexer(b"mut x: i32;").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);

        assert_eq!(
            symtable.unwrap(),
            vec![Symbol {
                kind: SymbolKind::GlobalMut,
                ast: asts[0],
                id: 0,
                scope: Scope {
                    parent: None,
                    owner: asts[0],
                    isglobal: true,
                },
            }]
        );
    }

    #[test]
    fn gensymtable_test3() {
        let arena = Arena::new();
        let tokens = lexer(b"fn x() {}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);
        let scope = create_scopes(&asts, None);

        assert_eq!(
            symtable.unwrap(),
            vec![Symbol {
                kind: SymbolKind::Function,
                ast: asts[0],
                id: 0,
                scope: scope[0].clone(),
            }],
        );
    }

    #[test]
    fn gensymtable_test4() {
        let arena = Arena::new();
        let tokens = lexer(b"struct X {}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);

        assert_eq!(
            symtable.unwrap(),
            vec![Symbol {
                kind: SymbolKind::Struct,
                ast: asts[0],
                id: 0,
                scope: Scope {
                    parent: None,
                    owner: asts[0],
                    isglobal: true,
                },
            }]
        );
    }

    #[test]
    fn gensymtable_test5() {
        let arena = Arena::new();
        let tokens = lexer(b"enum X: i32 {}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);

        assert_eq!(
            symtable.unwrap(),
            vec![Symbol {
                kind: SymbolKind::Enum,
                ast: asts[0],
                id: 0,
                scope: Scope {
                    parent: None,
                    owner: asts[0],
                    isglobal: true,
                },
            }]
        );
    }

    #[test]
    fn create_scopes_test1() {
        let arena = Arena::new();
        let tokens = lexer(b"if (x > 5) {} else {}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let scopes = create_scopes(&asts, None);

        assert_eq!(
            scopes,
            vec![
                Scope {
                    parent: match asts[0] {
                        Node::Stmt(Stmt::ExprStmt { stmt, .. }) => Some(stmt),
                        _ => unreachable!(),
                    },
                    owner: arena.alloc(Node::Expr(Expr::Block {
                        expr: Vec::new(),
                        pos: CodePlace::new(1, 13)
                    })),
                    isglobal: false,
                },
                Scope {
                    parent: match asts[0] {
                        Node::Stmt(Stmt::ExprStmt { stmt, .. }) => Some(stmt),
                        _ => unreachable!(),
                    },
                    owner: arena.alloc(Node::Expr(Expr::Block {
                        expr: Vec::new(),
                        pos: CodePlace::new(1, 21)
                    })),
                    isglobal: false,
                }
            ],
        );
    }

    #[test]
    fn create_scopes_test2() {
        let arena = Arena::new();
        let tokens = lexer(b"while (x > 5) {if (x > 3) {} else {} }").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let scopes = create_scopes(&asts, None);

        assert_eq!(
            scopes,
            vec![
                Scope {
                    parent: Some(asts[0]),
                    owner: arena.alloc(Node::Expr(Expr::Block {
                        expr: match asts[0] {
                            Node::Stmt(Stmt::While { body, .. }) => match body {
                                Node::Expr(Expr::Block { expr, .. }) => expr.clone(),
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        },
                        pos: CodePlace::new(1, 16)
                    })),
                    isglobal: false,
                },
                Scope {
                    parent: Some(match asts[0] {
                        Node::Stmt(Stmt::While { body, .. }) => match body {
                            Node::Expr(Expr::Block { expr, .. }) => match expr[0] {
                                Node::Stmt(Stmt::ExprStmt { stmt, .. }) => stmt,
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    }),
                    owner: arena.alloc(Node::Expr(Expr::Block {
                        expr: Vec::new(),
                        pos: CodePlace::new(1, 28)
                    })),
                    isglobal: false,
                },
                Scope {
                    parent: Some(match asts[0] {
                        Node::Stmt(Stmt::While { body, .. }) => match body {
                            Node::Expr(Expr::Block { expr, .. }) => match expr[0] {
                                Node::Stmt(Stmt::ExprStmt { stmt, .. }) => stmt,
                                _ => unreachable!(),
                            },
                            _ => unreachable!(),
                        },
                        _ => unreachable!(),
                    }),
                    owner: arena.alloc(Node::Expr(Expr::Block {
                        expr: Vec::new(),
                        pos: CodePlace::new(1, 36)
                    })),
                    isglobal: false,
                },
            ],
        );
    }
}
