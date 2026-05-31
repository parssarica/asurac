use crate::lexer::lexer::lexer;
use crate::parser::parser::{parse, Node, Stmt};
use crate::CodePlace;
use typed_arena::Arena;

#[derive(Debug, PartialEq)]
pub struct Symbol<'a, 'src> {
    kind: SymbolKind,
    ast: &'a Node<'a, 'src>,
    id: usize,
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

pub fn gensymtable<'a, 'src>(
    asts: &[&'a Node<'a, 'src>],
) -> Result<Vec<Symbol<'a, 'src>>, Vec<(SymbolTableError, CodePlace)>> {
    let mut symboltable: Vec<Symbol<'a, 'src>> = Vec::new();
    let mut id: usize = 0;

    for ast in asts {
        match ast {
            Node::Stmt(Stmt::Const { .. }) => {
                symboltable.push(Symbol {
                    kind: SymbolKind::GlobalConst,
                    ast: ast,
                    id: id,
                });
                id += 1;
            }
            Node::Stmt(Stmt::Mut { .. }) => {
                symboltable.push(Symbol {
                    kind: SymbolKind::GlobalMut,
                    ast: ast,
                    id: id,
                });
                id += 1;
            }
            Node::Stmt(Stmt::Enum { .. }) => {
                symboltable.push(Symbol {
                    kind: SymbolKind::Enum,
                    ast: ast,
                    id: id,
                });
                id += 1;
            }
            Node::Stmt(Stmt::Struct { .. }) => {
                symboltable.push(Symbol {
                    kind: SymbolKind::Struct,
                    ast: ast,
                    id: id,
                });
                id += 1;
            }
            Node::Stmt(Stmt::FunctionDefinition { .. }) => {
                symboltable.push(Symbol {
                    kind: SymbolKind::Function,
                    ast: ast,
                    id: id,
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
            }]
        );
    }

    #[test]
    fn gensymtable_test3() {
        let arena = Arena::new();
        let tokens = lexer(b"fn x() {}").unwrap();
        let asts = parse(&arena, &tokens).unwrap();
        let symtable = gensymtable(&asts);

        assert_eq!(
            symtable.unwrap(),
            vec![Symbol {
                kind: SymbolKind::Function,
                ast: asts[0],
                id: 0,
            }]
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
            }]
        );
    }
}
