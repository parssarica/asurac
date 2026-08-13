use clap::Parser;

fn main() {
    let args = asurac::cli::Args::parse();
    let file = &args.files[0];
    let content = std::fs::read(file).unwrap_or_else(|_| {
        println!("ERROR: File '{}' isn't found.", file);
        std::process::exit(1);
    });
    let errors = asurac::compiler::compile(&content);

    if errors.is_err() {
        errors.unwrap_err().iter().for_each(|x| match x {
            asurac::compiler::CompileError::Lexer(e) => match e.0 {
                asurac::lexer::lexer::LexerError::InvalidToken => println!(
                    "ERROR: Invalid token found at line {}, column {}.",
                    e.1.line, e.1.col
                ),
                asurac::lexer::lexer::LexerError::UnclosedStringLiteral => println!(
                    "ERROR: Unclosed string literal found at line {}, column {}.",
                    e.1.line, e.1.col
                ),
                asurac::lexer::lexer::LexerError::InvalidEscape => println!(
                    "ERROR: Invalid escape character found at line {}, column {}.",
                    e.1.line, e.1.col
                ),
                asurac::lexer::lexer::LexerError::InvalidHexCode => println!(
                    "ERROR: Invalid hex code found at line {}, column {}.",
                    e.1.line, e.1.col
                ),
                asurac::lexer::lexer::LexerError::NonUTF8Character => println!(
                    "ERROR: Non UTF8 character found at line {}, column {}.",
                    e.1.line, e.1.col
                ),
            },
            asurac::compiler::CompileError::Parser(e) => match e.0 {
                asurac::parser::parser::ParserError::UnexpectedToken => {
                    println!("Unexpected token found at line {}.", e.1.line)
                }
                asurac::parser::parser::ParserError::NoToken => {
                    println!("No token found at line {}.", e.1.line)
                }
                asurac::parser::parser::ParserError::UnclosedParenthesis => {
                    println!("Unclosed Parenthesis found at line {}.", e.1.line)
                }
                asurac::parser::parser::ParserError::UnclosedCurlyBracket => {
                    println!("Unclosed Curly Bracket found at line {}.", e.1.line)
                }
                asurac::parser::parser::ParserError::UnclosedSquareBracket => {
                    println!("Unclosed Square Bracket found at line {}.", e.1.line)
                }
                asurac::parser::parser::ParserError::UnexpectedField => {
                    println!("Unexpected Field found at line {}.", e.1.line)
                }
                asurac::parser::parser::ParserError::FieldUsedAgain => {
                    println!("Field Used Again found at line {}.", e.1.line)
                }
                asurac::parser::parser::ParserError::MissingField => {
                    println!("Missing Field found at line {}.", e.1.line)
                }
                asurac::parser::parser::ParserError::ExpectedSemicolon => {
                    println!("Expected Semicolon at line {}.", e.1.line)
                }
                asurac::parser::parser::ParserError::UnexpectedMatchType => {
                    println!("Unexpected Match Type found at line {}.", e.1.line)
                }
                asurac::parser::parser::ParserError::InclusiveRangeWithNoEnd => {
                    println!("Inclusive range with no end found at line {}.", e.1.line)
                }
            },
            asurac::compiler::CompileError::SymbolTable(e) => match e.0 {
                asurac::semanticanalysis::symtablegen::symtablegen::SymbolTableError::FunctionDeclInScope => {
                    println!("Function declaration found at line {}.", e.1.line)
                }
                asurac::semanticanalysis::symtablegen::symtablegen::SymbolTableError::StructDeclInScope => {
                    println!("Struct declaration found at line {}.", e.1.line)
                }
                asurac::semanticanalysis::symtablegen::symtablegen::SymbolTableError::EnumDeclInScope => {
                    println!("Enum declaration found at line {}.", e.1.line)
                }
            },
            asurac::compiler::CompileError::AstToHirLowering(e) => match e.0 {
                asurac::semanticanalysis::asttohir::asttohir::AstToHirLoweringError::SymbolNotFound(s) => {
                    println!(
                        "Undeclared symbol {}'s usage found at line {}.",
                        s, e.1.line
                    );
                }
            },
            asurac::compiler::CompileError::HirToThirLowering(e) => match &e.0 {
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::TypeMismatch { expected, found } => {
                    println!("Type mismatch at line {}. Expected {}, found {}.", e.1.line, expected, found);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::BinaryOperationOnUnsupportedTypes { lhs, rhs } => {
                    println!("Binary operation on unsupported types at line {}. Left {}, Right {}.", e.1.line, lhs, rhs);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::AssignmentOnUnsupportedTypes { lhs, rhs } => {
                    println!("Assignment on unsupported types at line {}. Left {}, Right {}.", e.1.line, lhs, rhs);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::IncrementingDecrementingOnUnsupportedTypes(ty) => {
                    println!("Incrementing or decrementing on unsupported types at line {}. Done on type: {}.", e.1.line, ty);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::NotExistingFieldInitialization { structname, field } => {
                    println!("Not existing field initialization at line {}. Not existing field: {}. When initalizing struct: {}", e.1.line, field, structname);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::InvalidNumberOfArguments { expected, found } => {
                    println!("Invalid number of arguments at line {}. Expected fields: {}. Found: {}", e.1.line, expected, found);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::CallOfNoncallableType(ty) => {
                    println!("Call of noncallable type at line {}. Called type: {}", e.1.line, ty);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::UseOfStructAsValue(name) => {
                    println!("Use of struct as value at line {}. Name of type: {}", e.1.line, name);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::UseOfEnumAsValue(name) => {
                    println!("Use of enum as value at line {}. Name of type: {}", e.1.line, name);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::UseOfStatementAsValue => {
                    println!("Use of statement as value at line {}.", e.1.line);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::TypeAnnotationsRequired => {
                    println!("Type annotations required at line {}.", e.1.line);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::ArraySizeMismatch { expected, found }=> {
                    println!("Array size mismatch at line {}. Expected: {}, found: {}.", e.1.line, expected, found);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::NonIndexableTypeIndexed(ty) => {
                    println!("Non indexable type indexed at line {}. Type: {}.", e.1.line, ty);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::NonSliceableTypeSliced(ty) => {
                    println!("Non sliceable type sliced at line {}. Type: {}.", e.1.line, ty);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::NonDeferenceableTypeDereferenced(ty) => {
                    println!("Non deferenceable type dereferenced at line {}. Type: {}.", e.1.line, ty);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::PrimitiveTypeFieldAccessing(ty) => {
                    println!("Primitive type field accessing at line {}. Type: {}.", e.1.line, ty);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::NotAllowedTypeFieldAccessing(ty) => {
                    println!("Not allowed type field accessing at line {}. Type: {}.", e.1.line, ty);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::NotExistingFieldAccess { structname, field } => {
                    println!("Not existing field access at line {}. Struct name: {}. Field: {}", e.1.line, structname, field);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::OutOfBoundsInTuple { totalsize, index } => {
                    println!("Out of bounds in tuple at line {}. Total size: {}. Index: {}", e.1.line, totalsize, index);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::UnaryOperationOnUnsupportedType(ty) => {
                    println!("Unary operation on unsupported type at line {}. Type: {}.", e.1.line, ty);
                },
                asurac::semanticanalysis::hirtothir::hirtothir::HirToThirLoweringError::EnumWithNonIntegerType => {
                    println!("Enum with non integer type at line {}.", e.1.line);
                },
            },
        });
        std::process::exit(1);
    }
}
