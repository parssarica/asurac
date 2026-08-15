use crate::lexer::lexer::{lexer, LexerError, Token};
use crate::parser::parser::{parse, ParserError};
use crate::semanticanalysis::asttohir::asttohir::{asttohir, AstToHirLoweringError};
use crate::semanticanalysis::hirtothir::hirtothir::{hirtothir, HirToThirLoweringError};
use crate::semanticanalysis::symtablegen::symtablegen::{gensymtable, SymbolTableError};
use crate::CodePlace;
use typed_arena::Arena;

#[derive(Hash, PartialEq, Eq)]
pub enum CompileError<'src> {
    Lexer((LexerError, CodePlace)),
    Parser((ParserError, CodePlace)),
    SymbolTable((SymbolTableError, CodePlace)),
    AstToHirLowering((AstToHirLoweringError<'src>, CodePlace)),
    HirToThirLowering((HirToThirLoweringError<'src>, CodePlace)),
}

pub fn compile<'src>(file: &'src [u8]) -> (Option<Vec<Token<'src>>>, Vec<CompileError<'src>>) {
    let tokens = match lexer(file) {
        Ok(n) => n,
        Err(x) => {
            return (
                None,
                x.into_iter().map(|e| CompileError::Lexer(e)).collect(),
            )
        }
    };

    let arena = Arena::new();

    let asttrees = match parse(&arena, &tokens) {
        Ok(n) => n,
        Err(x) => {
            return (
                Some(tokens),
                x.into_iter().map(|e| CompileError::Parser(e)).collect(),
            )
        }
    };

    let (mut symtable, mut definitions, mut scopes) = match gensymtable(&asttrees) {
        Ok(n) => n,
        Err(x) => {
            return (
                Some(tokens),
                x.into_iter()
                    .map(|e| CompileError::SymbolTable(e))
                    .collect(),
            )
        }
    };

    let hirarena = Arena::new();

    let (hir, hirdefinitions, hirscopes) = match asttohir(
        &hirarena,
        &asttrees,
        &mut symtable,
        &mut definitions,
        &mut scopes,
    ) {
        Ok(n) => n,
        Err(x) => {
            return (
                Some(tokens),
                x.into_iter()
                    .map(|e| CompileError::AstToHirLowering(e))
                    .collect(),
            );
        }
    };

    let thirarena = Arena::new();
    let thirtypearena = Arena::new();

    let _thir = match hirtothir(
        &thirarena,
        &thirtypearena,
        &hir,
        &mut symtable,
        &hirdefinitions,
        &hirscopes,
    ) {
        Ok(n) => n,
        Err(x) => {
            return (
                Some(tokens),
                x.into_iter()
                    .map(|e| CompileError::HirToThirLowering(e))
                    .collect(),
            );
        }
    };

    (Some(tokens), Vec::new())
}
