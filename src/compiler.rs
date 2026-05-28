use crate::lexer::lexer::{lexer, LexerError};
use crate::parser::parser::{parse, ParserError};
use crate::CodePlace;
use typed_arena::Arena;

pub enum CompileError {
    Lexer((LexerError, CodePlace)),
    Parser((ParserError, CodePlace)),
}

pub fn compile(file: &[u8]) -> Result<(), Vec<CompileError>> {
    let tokens = match lexer(file) {
        Ok(n) => n,
        Err(x) => return Err(x.into_iter().map(|e| CompileError::Lexer(e)).collect()),
    };

    let arena = Arena::new();

    let _asttrees = match parse(&arena, &tokens) {
        Ok(n) => n,
        Err(x) => return Err(x.into_iter().map(|e| CompileError::Parser(e)).collect()),
    };

    Ok(())
}
