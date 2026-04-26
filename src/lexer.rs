use crate::CodePlace;

#[derive(PartialEq, Debug)]
pub struct Token {
    pub toktype: TokenType,
    pub place: CodePlace,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TokenType {
    Ident(String),
    Keyword(String),
    Operator(String),
    Number(u64),
    StrLiteral(String),
    Equal,
    Colon,
    Semicolon,
    LeftParanthesis,
    RightParanthesis,
    LeftSquareBracket,
    RightSquareBracket,
    LeftCurlyBracket,
    RightCurlyBracket,
    Comma,
}

#[derive(Debug, PartialEq)]
pub enum LexerError {
    InvalidToken,
    UnclosedStringLiteral,
}

fn is_ident(line: &str) -> bool {
    if line.len() < 1 {
        return false;
    }

    let first_char = line.chars().nth(0).unwrap() as u8;
    if !((first_char >= 65 && first_char <= 90) || (first_char >= 97 && first_char <= 122)) {
        return false;
    }

    line.chars()
        .all(|x: char| (x >= '0' && x <= '9') || (x >= 'A' && x <= 'Z') || (x >= 'a' && x <= 'z'))
}

pub fn lexer(file: &str) -> Result<Vec<Token>, (LexerError, CodePlace)> {
    let keywords = [
        "const", "struct", "fn", "if", "else", "return", "mut", "new", "local", "free", "defer",
        "inspect",
    ];
    let operators = [
        "->", "?", ":", "+", "-", "*", "/", "..", "=>", "!!", "??", "!",
    ];
    let whitespace = [' ', '\t', '\r', '\n'];
    let mut i: usize = 0;
    let mut j: usize;
    let mut tokens = Vec::new();
    let mut buf;
    let mut string_mode = false;
    let mut toktype;
    let mut place: CodePlace;
    let mut line;
    let mut exittoken: Option<TokenType> = None;

    while i < file.len() {
        line = file[..i].chars().filter(|&x| x == '\n').count() + 1;
        buf = String::new();
        place = CodePlace {
            beginline: line,
            begincol: Some(i + 1),
            endline: None,
            endcol: None,
        };

        j = 0;
        loop {
            if i + j >= file.len() {
                break;
            }

            if string_mode && file.chars().nth(i + j).unwrap() == '"' {
                buf.push(file.chars().nth(i + j).unwrap());
                string_mode = false;
                j += 1;
                continue;
            }

            if string_mode {
                buf.push(file.chars().nth(i + j).unwrap());
                j += 1;
                continue;
            }

            if whitespace.contains(&file.chars().nth(i + j).unwrap()) {
                break;
            }

            if ['=', ':', ';', '(', ')', '[', ']', '{', '}', ',']
                .contains(&file.chars().nth(i + j).unwrap())
            {
                exittoken = Some(match file.chars().nth(i + j).unwrap() {
                    '=' => TokenType::Equal,
                    ':' => TokenType::Colon,
                    ';' => TokenType::Semicolon,
                    '(' => TokenType::LeftParanthesis,
                    ')' => TokenType::RightParanthesis,
                    '[' => TokenType::LeftSquareBracket,
                    ']' => TokenType::RightSquareBracket,
                    '{' => TokenType::LeftCurlyBracket,
                    '}' => TokenType::RightCurlyBracket,
                    ',' => TokenType::Comma,
                    _ => unreachable!(),
                });
                break;
            }

            if file.chars().nth(i + j).unwrap() == '"' {
                string_mode = true;
            }

            buf.push(file.chars().nth(i + j).unwrap());
            j += 1;
        }

        if buf.len() != 0 {
            toktype = match buf.as_str() {
                "=" => TokenType::Equal,
                ":" => TokenType::Colon,
                ";" => TokenType::Semicolon,
                "(" => TokenType::LeftParanthesis,
                ")" => TokenType::RightParanthesis,
                "[" => TokenType::LeftSquareBracket,
                "]" => TokenType::RightSquareBracket,
                "{" => TokenType::LeftCurlyBracket,
                "}" => TokenType::RightCurlyBracket,
                "," => TokenType::Comma,
                _ => 'out: {
                    if is_ident(&buf) {
                        break 'out TokenType::Ident(buf);
                    } else if buf.len() != 0 && buf.chars().all(|x| x >= '0' && x <= '9') {
                        let parsed = buf.parse::<u64>();
                        break 'out TokenType::Number(
                            parsed.map_err(|_| (LexerError::InvalidToken, place.clone()))?,
                        );
                    } else if buf.len() >= 1
                        && buf.chars().nth(0).unwrap() == '"'
                        && buf.chars().nth(buf.len() - 1).unwrap() == '"'
                    {
                        break 'out TokenType::StrLiteral((&buf[1..buf.len() - 1]).to_string());
                    } else if buf.chars().nth(0).unwrap() == '"'
                        || buf.chars().nth(buf.len() - 1).unwrap() == '"'
                    {
                        return Err((LexerError::UnclosedStringLiteral, place));
                    } else {
                        return Err((LexerError::InvalidToken, place));
                    }
                }
            };

            tokens.push(Token {
                toktype: toktype,
                place: place.clone(),
            });
        } else if exittoken.as_ref().is_none() {
            j += 1;
        }

        if exittoken.as_ref().is_some() {
            tokens.push(Token {
                toktype: exittoken.clone().unwrap(),
                place: CodePlace {
                    begincol: Some(place.begincol.unwrap() + j),
                    ..place
                },
            });
            exittoken = None;
            j += 1;
        }

        i += j;
    }

    Ok(tokens
        .into_iter()
        .map(|x| match x.toktype {
            TokenType::Ident(s) => {
                if keywords.contains(&s.as_str()) {
                    return Token {
                        toktype: TokenType::Keyword(s),
                        place: x.place,
                    };
                } else if operators.contains(&s.as_str()) {
                    return Token {
                        toktype: TokenType::Operator(s),
                        place: x.place,
                    };
                } else {
                    return Token {
                        toktype: TokenType::Ident(s),
                        place: x.place,
                    };
                }
            }
            _ => return x,
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn is_ident_test1() {
        let txt = "";

        let word = is_ident(txt);

        assert_eq!(word, false, "Function didn't work correctly.");
    }

    #[test]
    fn is_ident_test2() {
        let txt = "print";

        let word = is_ident(txt);

        assert_eq!(word, true, "Function didn't work correctly.");
    }

    #[test]
    fn is_ident_test3() {
        let txt = "print314";

        let word = is_ident(txt);

        assert_eq!(word, true, "Function didn't work correctly.");
    }

    #[test]
    fn is_ident_test4() {
        let txt = "314print";

        let word = is_ident(txt);

        assert_eq!(word, false, "Function didn't work correctly.");
    }

    #[test]
    fn lexer_test1() {
        let txt = "const variable: u32 = 314;";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Keyword("const".to_string()),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(1),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Ident("variable".to_string()),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(7),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Colon,
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(15),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Ident("u32".to_string()),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(17),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Equal,
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(21),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Number(314),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(23),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Semicolon,
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(26),
                        endline: None,
                        endcol: None,
                    },
                }
            ],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test2() {
        let txt = "const @";
        let tokens = lexer(txt);

        assert!(tokens.is_err(), "Lexer didn't fail.");
        assert_eq!(
            tokens.unwrap_err(),
            (
                LexerError::InvalidToken,
                CodePlace {
                    beginline: 1,
                    begincol: Some(7),
                    endline: None,
                    endcol: None,
                }
            ),
            "Lexer produced the wrong error."
        );
    }

    #[test]
    fn lexer_test3() {
        let txt = "const x = \"abc";
        let tokens = lexer(txt);

        assert!(tokens.is_err(), "Lexer didn't fail.");
        assert_eq!(
            tokens.unwrap_err(),
            (
                LexerError::UnclosedStringLiteral,
                CodePlace {
                    beginline: 1,
                    begincol: Some(11),
                    endline: None,
                    endcol: None,
                }
            ),
            "Lexer produced the wrong error."
        );
    }

    #[test]
    fn lexer_test4() {
        let txt = "x = \"abc\";";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Ident("x".to_string()),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(1),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Equal,
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(3),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::StrLiteral("abc".to_string()),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(5),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Semicolon,
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(10),
                        endline: None,
                        endcol: None,
                    },
                },
            ],
            "Lexer produced wrong tokens."
        );
    }
}
