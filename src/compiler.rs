use crate::{lexer, parser, CodePlace};
use typed_arena::Arena;

pub enum CompileError {
    Lexer((lexer::LexerError, CodePlace)),
    Parser((parser::ParserError, CodePlace)),
}

pub fn compile(file: &str) -> Result<(), Vec<CompileError>> {
    let tokens = match lexer::lexer(file) {
        Ok(n) => n,
        Err(x) => return Err(x.into_iter().map(|e| CompileError::Lexer(e)).collect()),
    };

    let arena = Arena::new();

    let _asttrees = match parser::parse(&arena, &tokens) {
        Ok(n) => n,
        Err(x) => return Err(x.into_iter().map(|e| CompileError::Parser(e)).collect()),
    };

    Ok(())
}
