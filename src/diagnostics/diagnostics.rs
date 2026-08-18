use crate::compiler::CompileError;
use crate::lexer::lexer::{LexerError, Token};
use crate::parser::parser::ParserError;
use crate::semanticanalysis::asttohir::asttohir::AstToHirLoweringError;
use crate::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError;
use crate::semanticanalysis::symtablegen::symtablegen::SymbolTableError;
use crate::CodePlace;
use std::collections::HashSet;
use std::fmt;
use std::io::{self, Write};

#[repr(u8)]
#[derive(Copy, Clone)]
enum Codes {
    ErrorType = 91,
    CodePosition = 96,
    DataOne = 94,
    DataTwo = 35,
    PrimaryUnderline = 31,
    SecondaryUnderline = 33,
    Note = 32,
    NoColor = 0,
}

impl fmt::Display for Codes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", *self as u8)
    }
}

fn errname<'src>(err: &CompileError<'src>) -> &'src str {
    match err {
        CompileError::Lexer(n) => match n.0 {
            LexerError::InvalidToken => "invalid token",
            LexerError::UnclosedStringLiteral => "unclosed string literal",
            LexerError::InvalidEscape => "invalid escape",
            LexerError::InvalidHexCode => "invalid hex code",
            LexerError::NonUTF8Character => "non-UTF8 character",
        },
        CompileError::Parser(n) => match n.0 {
            ParserError::UnexpectedToken => "unexpected token",
            ParserError::NoToken => "no token",
            ParserError::UnclosedParenthesis => "unclosed parenthesis",
            ParserError::UnclosedCurlyBracket => "unclosed curlyBracket",
            ParserError::UnclosedSquareBracket => "unclosed squareBracket",
            ParserError::UnexpectedField => "unexpected field",
            ParserError::FieldUsedAgain => "field used again",
            ParserError::MissingField => "missing field",
            ParserError::ExpectedSemicolon => "expected semicolon",
            ParserError::UnexpectedMatchType => "unexpected match type",
            ParserError::InclusiveRangeWithNoEnd => "inclusive range with no end",
        },
        CompileError::SymbolTable(n) => match n.0 {
            SymbolTableError::FunctionDeclInScope => "function declaration in scope",
            SymbolTableError::StructDeclInScope => "struct declaration in scope",
            SymbolTableError::EnumDeclInScope => "enum declaration in scope",
        },
        CompileError::AstToHirLowering(n) => match n.0 {
            AstToHirLoweringError::SymbolNotFound(_) => "symbol not found",
        },
        CompileError::HirToThirLowering(n) => match n.0 {
            HirToThirLoweringError::TypeMismatch { .. } => "type mismatch",
            HirToThirLoweringError::BinaryOperationOnUnsupportedTypes { .. } => {
                "binary operation on unsupported types"
            }
            HirToThirLoweringError::AssignmentOnUnsupportedTypes { .. } => {
                "assignment on unsupported types"
            }
            HirToThirLoweringError::IncrementingOnUnsupportedTypes(_) => {
                "incrementing on unsupported types"
            }
            HirToThirLoweringError::DecrementingOnUnsupportedTypes(_) => {
                "decrementing on unsupported types"
            }
            HirToThirLoweringError::NotExistingFieldInitialization { .. } => {
                "not existing field initialization"
            }
            HirToThirLoweringError::InvalidNumberOfArguments { .. } => {
                "invalid number of arguments"
            }
            HirToThirLoweringError::CallOfNoncallableType(_) => "call of noncallable type",
            HirToThirLoweringError::UseOfStructAsValue(_) => "use of struct as value",
            HirToThirLoweringError::UseOfEnumAsValue(_) => "use of enum as value",
            HirToThirLoweringError::UseOfStatementAsValue => "use of statement as value",
            HirToThirLoweringError::TypeAnnotationsRequired => "type annotations required",
            HirToThirLoweringError::ArraySizeMismatch { .. } => "array size mismatch",
            HirToThirLoweringError::NonSliceableTypeSliced(_) => "non sliceable type sliced",
            HirToThirLoweringError::NonIndexableTypeIndexed(_) => "non indexable type indexed",
            HirToThirLoweringError::NonDeferenceableTypeDereferenced(_) => {
                "non deferenceable type dereferenced"
            }
            HirToThirLoweringError::PrimitiveTypeFieldAccessing(_) => {
                "primitive type field accessing"
            }
            HirToThirLoweringError::NotAllowedTypeFieldAccessing(_) => {
                "not allowed type field accessing"
            }
            HirToThirLoweringError::NotExistingFieldAccess { .. } => "not existing field access",
            HirToThirLoweringError::OutOfBoundsInTuple { .. } => "out of bounds in tuple",
            HirToThirLoweringError::UnaryOperationOnUnsupportedType(_) => {
                "unary operation on unsupported type"
            }
            HirToThirLoweringError::EnumWithNonIntegerType => "enum with non integer type",
            HirToThirLoweringError::UnevaluatableArraySize => "unevaluatable array size",
            HirToThirLoweringError::NeedMoreContext => "need more context",
        },
    }
}

fn getdata1<'src>(err: &CompileError<'src>) -> Option<(&'src str, String)> {
    match err {
        CompileError::AstToHirLowering((AstToHirLoweringError::SymbolNotFound(n), ..)) => {
            Some(("symbol", n.to_string()))
        }
        CompileError::HirToThirLowering(n) => match &n.0 {
            HirToThirLoweringError::TypeMismatch { expected, .. } => {
                Some(("expected", expected.to_string()))
            }
            HirToThirLoweringError::BinaryOperationOnUnsupportedTypes { lhs, .. } => {
                Some(("lhs", lhs.to_string()))
            }
            HirToThirLoweringError::AssignmentOnUnsupportedTypes { lhs, .. } => {
                Some(("lhs", lhs.to_string()))
            }
            HirToThirLoweringError::IncrementingOnUnsupportedTypes(s) => {
                Some(("incremented on type", s.to_string()))
            }
            HirToThirLoweringError::DecrementingOnUnsupportedTypes(s) => {
                Some(("decremented on type", s.to_string()))
            }
            HirToThirLoweringError::NotExistingFieldInitialization { structname, .. } => {
                Some(("struct name", structname.to_string()))
            }
            HirToThirLoweringError::InvalidNumberOfArguments { expected, .. } => {
                Some(("expected", format!("{}", expected)))
            }
            HirToThirLoweringError::CallOfNoncallableType(s) => {
                Some(("called type", s.to_string()))
            }
            HirToThirLoweringError::UseOfStructAsValue(s) => Some(("used struct", s.to_string())),
            HirToThirLoweringError::UseOfEnumAsValue(s) => Some(("used enum", s.to_string())),
            HirToThirLoweringError::ArraySizeMismatch { expected, .. } => {
                Some(("expected", expected.to_string()))
            }
            HirToThirLoweringError::NonSliceableTypeSliced(s) => {
                Some(("sliced type", s.to_string()))
            }
            HirToThirLoweringError::NonIndexableTypeIndexed(s) => {
                Some(("indexed type", s.to_string()))
            }
            HirToThirLoweringError::NonDeferenceableTypeDereferenced(s) => {
                Some(("dereferenced type", s.to_string()))
            }
            HirToThirLoweringError::PrimitiveTypeFieldAccessing(s) => {
                Some(("primitive type", s.to_string()))
            }
            HirToThirLoweringError::NotAllowedTypeFieldAccessing(s) => {
                Some(("field of type accessed", s.to_string()))
            }
            HirToThirLoweringError::NotExistingFieldAccess { structname, .. } => {
                Some(("struct name", structname.to_string()))
            }
            HirToThirLoweringError::OutOfBoundsInTuple { totalsize, .. } => {
                Some(("totalsize", format!("{}", totalsize)))
            }
            HirToThirLoweringError::UnaryOperationOnUnsupportedType(s) => {
                Some(("type", s.to_string()))
            }
            _ => None,
        },
        _ => None,
    }
}

fn getdata2<'src>(err: &CompileError<'src>) -> Option<(&'src str, String)> {
    match err {
        CompileError::HirToThirLowering(n) => match &n.0 {
            HirToThirLoweringError::TypeMismatch { found, .. } => {
                Some(("found", found.to_string()))
            }
            HirToThirLoweringError::BinaryOperationOnUnsupportedTypes { rhs, .. } => {
                Some(("rhs", rhs.to_string()))
            }
            HirToThirLoweringError::AssignmentOnUnsupportedTypes { rhs, .. } => {
                Some(("rhs", rhs.to_string()))
            }
            HirToThirLoweringError::NotExistingFieldInitialization { field, .. } => {
                Some(("field", field.to_string()))
            }
            HirToThirLoweringError::InvalidNumberOfArguments { found, .. } => {
                Some(("found", found.to_string()))
            }
            HirToThirLoweringError::ArraySizeMismatch { found, .. } => {
                Some(("found", format!("{}", found)))
            }
            HirToThirLoweringError::NotExistingFieldAccess { field, .. } => {
                Some(("field", field.to_string()))
            }
            HirToThirLoweringError::OutOfBoundsInTuple { index, .. } => {
                Some(("index", format!("{}", index)))
            }
            _ => None,
        },
        _ => None,
    }
}

fn getdata2_pos<'src>(err: &CompileError<'src>) -> Option<CodePlace> {
    match err {
        CompileError::HirToThirLowering(n) => match &n.0 {
            HirToThirLoweringError::TypeMismatch { secondarypos, .. }
            | HirToThirLoweringError::BinaryOperationOnUnsupportedTypes { secondarypos, .. }
            | HirToThirLoweringError::AssignmentOnUnsupportedTypes { secondarypos, .. }
            | HirToThirLoweringError::NotExistingFieldInitialization { secondarypos, .. }
            | HirToThirLoweringError::InvalidNumberOfArguments { secondarypos, .. }
            | HirToThirLoweringError::ArraySizeMismatch { secondarypos, .. }
            | HirToThirLoweringError::NotExistingFieldAccess { secondarypos, .. }
            | HirToThirLoweringError::OutOfBoundsInTuple { secondarypos, .. } => {
                Some(*secondarypos)
            }
            _ => None,
        },
        _ => None,
    }
}

fn underlinelength_calc<'src>(
    startcol: CodePlace,
    tokens: Option<&[Token<'src>]>,
    line: &[u8],
) -> (usize, usize) {
    (
        startcol.col,
        match tokens {
            Some(n) => {
                let tokid = n.iter().position(|x| x.place == startcol).unwrap_or(0);
                let pos1 = n[tokid].place;
                let pos2 = n
                    .get(tokid + 1)
                    .map(|x| x.place)
                    .unwrap_or_else(|| CodePlace::new(pos1.line, pos1.col + 1));
                let whitespace = n
                    .get(tokid + 1)
                    .map(|_| {
                        let tok_string = n[tokid].get_str();
                        if pos1.line == pos2.line {
                            pos2.col - pos1.col - tok_string.len()
                        } else {
                            line.len() - pos1.col - tok_string.len() - 1
                        }
                    })
                    .unwrap_or(0);
                if pos1.line != pos2.line {
                    line.len() - pos1.line - whitespace
                } else {
                    pos2.col - pos1.col - whitespace
                }
            }
            None => 1,
        },
    )
}

fn write_note<'src, W: Write>(
    w: &mut W,
    msg: &str,
    colorsenabled: bool,
    spaces_before_pipe: usize,
) -> io::Result<()> {
    if colorsenabled {
        write!(w, "\x1b[{}m", Codes::Note)?;
    }

    write!(
        w,
        "{empty: <spacecount$}note",
        empty = "",
        spacecount = spaces_before_pipe
    )?;

    if colorsenabled {
        write!(w, "\x1b[{}m", Codes::NoColor)?;
    }

    writeln!(w, ":")?;
    write!(
        w,
        "{empty: <spacecount$}",
        empty = "",
        spacecount = spaces_before_pipe + 2,
    )?;
    writeln!(w, "{}", msg)?;

    Ok(())
}

fn write_diagnostic<'src, W: Write>(
    w: &mut W,
    file: &str,
    content: &[u8],
    colorsenabled: bool,
    tokens: Option<&[Token<'src>]>,
    err: &CompileError<'src>,
) -> io::Result<()> {
    let pos = match err {
        CompileError::Lexer(n) => n.1,
        CompileError::Parser(n) => n.1,
        CompileError::SymbolTable(n) => n.1,
        CompileError::AstToHirLowering(n) => n.1,
        CompileError::HirToThirLowering(n) => n.1,
    };

    let errty = errname(err);

    if colorsenabled {
        write!(w, "\x1b[{}m", Codes::ErrorType)?;
    }

    write!(w, "{}", errty)?;

    if colorsenabled {
        write!(w, "\x1b[{}m", Codes::NoColor)?;
    }

    write!(w, "\n  ")?;

    if colorsenabled {
        write!(w, "\x1b[{}m", Codes::CodePosition)?;
    }

    write!(w, "{}:{}", file, pos)?;

    if colorsenabled {
        write!(w, "\x1b[{}m", Codes::NoColor)?;
    }

    write!(w, "\n\n")?;

    let line = content
        .split(|x| *x == b'\n')
        .nth(pos.line - 1)
        .unwrap_or(b"");

    let (num, spaces_before_pipe) = {
        let num = format!("{}", pos.line);
        let length = num.len() + 4;

        (num, length)
    };

    writeln!(
        w,
        "   {} | {}",
        num,
        std::str::from_utf8(line).unwrap_or("<invalid utf-8>")
    )?;

    let (underline1start, underline1length) = underlinelength_calc(pos, tokens, line);
    let (underline2start, underline2length) = match getdata2_pos(err) {
        Some(s) => {
            let (ul2start, ul2length) = underlinelength_calc(s, tokens, line);
            (Some(ul2start), Some(ul2length))
        }
        None => (None, None),
    };

    let length1 = if underline2start.is_none() || underline1start < underline2start.unwrap() {
        underline1length
    } else {
        underline2length.unwrap_or(0)
    };
    let length2 = if underline2start.is_none() || underline1start < underline2start.unwrap() {
        underline2length.unwrap_or(0)
    } else {
        underline1length
    };
    let startcol = if underline2start.is_none() || underline1start < underline2start.unwrap() {
        underline1start
    } else {
        underline2start.unwrap_or(0)
    };
    let startcol2 = if underline2start.is_none() || underline1start < underline2start.unwrap() {
        underline2start.unwrap_or(startcol + length1)
    } else {
        underline1start
    } - startcol
        - length1;

    write!(
        w,
        "{empty: <spacecount$}|{empty: <spacecount2$}",
        empty = "",
        spacecount = spaces_before_pipe,
        spacecount2 = startcol,
    )?;

    if colorsenabled {
        if underline2start.is_none() || underline1start < underline2start.unwrap() {
            write!(w, "\x1b[{}m", Codes::PrimaryUnderline)?;
        } else {
            write!(w, "\x1b[{}m", Codes::SecondaryUnderline)?;
        }
    }

    write!(w, "{empty:^<charcount$}", empty = "", charcount = length1,)?;

    if colorsenabled {
        write!(w, "\x1b[{}m", Codes::NoColor)?;
    }

    write!(
        w,
        "{empty: <spacecount$}",
        empty = "",
        spacecount = startcol2,
    )?;

    if colorsenabled {
        if underline2start.is_none() || underline1start < underline2start.unwrap() {
            write!(w, "\x1b[{}m", Codes::SecondaryUnderline)?;
        } else {
            write!(w, "\x1b[{}m", Codes::PrimaryUnderline)?;
        }
    }

    write!(w, "{empty:^<spacecount$}", empty = "", spacecount = length2,)?;

    if colorsenabled {
        write!(w, "\x1b[{}m", Codes::NoColor)?;
    }

    write!(w, "\n")?;

    writeln!(
        w,
        "{empty: <spacecount$}|\n",
        empty = "",
        spacecount = spaces_before_pipe
    )?;

    let data1 = getdata1(err);
    let data2 = getdata2(err);

    if let Some((name, val)) = data1 {
        if colorsenabled {
            write!(w, "\x1b[{}m", Codes::DataOne)?;
        }
        write!(w, "\t{}", name)?;
        if colorsenabled {
            write!(w, "\x1b[{}m", Codes::NoColor)?;
        }
        writeln!(w, ": {}", val)?;
    }

    if let Some((name, val)) = data2 {
        if colorsenabled {
            write!(w, "\x1b[{}m", Codes::DataTwo)?;
        }
        write!(w, "\t{}", name)?;
        if colorsenabled {
            write!(w, "\x1b[{}m", Codes::NoColor)?;
        }
        writeln!(w, ": {}", val)?;
    }

    writeln!(w, "")?;
    write_note(w, "A nice note", colorsenabled, spaces_before_pipe)?;

    writeln!(w, "")?;
    w.flush()?;

    Ok(())
}

pub fn print_diagnostics<'src>(
    file: &str,
    content: &[u8],
    nocolor: bool,
    tokens: Option<&[Token<'src>]>,
    errs: &[CompileError<'src>],
) {
    let mut stderr = io::stderr();
    let mut seen = HashSet::new();
    let filtered_errs: Vec<&CompileError<'src>> =
        errs.as_ref().iter().filter(|&x| seen.insert(x)).collect();

    for err in filtered_errs {
        write_diagnostic(&mut stderr, file, content, !nocolor, tokens, err).unwrap_or_else(|_| {
            std::process::exit(1);
        });
    }

    eprintln!("Generated {} errors.", errs.len());
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lexer::lexer::lexer;
    use pretty_assertions::assert_eq;

    #[test]
    fn diagnostic_test1() {
        let mut s: Vec<u8> = Vec::new();
        let code = b"const x: i32 = true;";
        let tokens = lexer(code).unwrap();

        write_diagnostic(
            &mut s,
            "testcase.asr",
            code,
            false,
            Some(&tokens),
            &CompileError::HirToThirLowering((
                HirToThirLoweringError::TypeMismatch {
                    expected: "i32 at 1:10".to_string(),
                    found: "bool at 1:16".to_string(),
                    secondarypos: CodePlace::new(1, 10),
                },
                CodePlace::new(1, 16),
            )),
        )
        .unwrap();

        assert_eq!(
            s,
            b"type mismatch
  testcase.asr:1:16

   1 | const x: i32 = true;
     |          ^^^   ^^^^
     |

\texpected: i32 at 1:10
\tfound: bool at 1:16

"
        );
    }
}
