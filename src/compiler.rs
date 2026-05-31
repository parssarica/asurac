use crate::lexer::lexer::{lexer, LexerError};
use crate::parser::parser::{parse, ParserError};
use crate::symtablegen::symtablegen::{gensymtable, SymbolTableError};
use crate::CodePlace;
use typed_arena::Arena;

pub enum CompileError {
    Lexer((LexerError, CodePlace)),
    Parser((ParserError, CodePlace)),
    SymbolTable((SymbolTableError, CodePlace)),
}

pub fn compile(file: &[u8]) -> Result<(), Vec<CompileError>> {
    let tokens = match lexer(file) {
        Ok(n) => n,
        Err(x) => return Err(x.into_iter().map(|e| CompileError::Lexer(e)).collect()),
    };

    let arena = Arena::new();

    let asttrees = match parse(&arena, &tokens) {
        Ok(n) => n,
        Err(x) => return Err(x.into_iter().map(|e| CompileError::Parser(e)).collect()),
    };

    let _symtable = match gensymtable(&asttrees) {
        Ok(n) => n,
        Err(x) => {
            return Err(x
                .into_iter()
                .map(|e| CompileError::SymbolTable(e))
                .collect())
        }
    };

    Ok(())
}
