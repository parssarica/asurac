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
    StrLiteral(Vec<u8>),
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
    InvalidEscape,
    InvalidHexCode,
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
        buf = Vec::<u8>::new();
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
                buf.push(file.chars().nth(i + j).unwrap() as u8);
                string_mode = false;
                j += 1;
                continue;
            }

            if string_mode {
                if file.chars().nth(i + j).unwrap() == '\\' {
                    if i + j + 1 >= file.len() {
                        return Err((LexerError::InvalidEscape, place));
                    }

                    buf.push(match file.chars().nth(i + j + 1).unwrap() {
                        'a' => 0x07,
                        'b' => 0x08,
                        'f' => 0x0C,
                        'n' => 0x0A,
                        'r' => 0x0D,
                        't' => 0x09,
                        'v' => 0x0B,
                        '0' => 0x00,
                        '1' => 0x01,
                        '2' => 0x02,
                        '3' => 0x03,
                        '4' => 0x04,
                        '5' => 0x05,
                        '6' => 0x06,
                        '7' => 0x07,
                        '\\' => 0x5C,
                        'x' => {
                            let mut buf2 = String::new();
                            let old_j = j;
                            j += 2;
                            loop {
                                if i + j >= file.len()
                                    || ({
                                        let c = file.chars().nth(i + j).unwrap();
                                        !((c >= '0' && c <= '9')
                                            || (c >= 'A' && c <= 'F')
                                            || (c >= 'a' && c <= 'f'))
                                    })
                                {
                                    j -= 2;
                                    break;
                                }
                                buf2.push(file.chars().nth(i + j).unwrap());
                                j += 1;
                            }

                            if j == old_j {
                                return Err((LexerError::InvalidEscape, place.clone()));
                            }

                            u8::from_str_radix(&buf2, 16)
                                .map_err(|_| (LexerError::InvalidHexCode, place.clone()))?
                        }
                        _ => return Err((LexerError::InvalidEscape, place)),
                    });

                    j += 1;
                } else {
                    buf.push(file.chars().nth(i + j).unwrap() as u8);
                }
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

            buf.push(file.chars().nth(i + j).unwrap() as u8);
            j += 1;
        }

        if buf.len() != 0 {
            toktype = match buf.as_slice() {
                b"=" => TokenType::Equal,
                b":" => TokenType::Colon,
                b";" => TokenType::Semicolon,
                b"(" => TokenType::LeftParanthesis,
                b")" => TokenType::RightParanthesis,
                b"[" => TokenType::LeftSquareBracket,
                b"]" => TokenType::RightSquareBracket,
                b"{" => TokenType::LeftCurlyBracket,
                b"}" => TokenType::RightCurlyBracket,
                b"," => TokenType::Comma,
                _ => 'out: {
                    let b = std::str::from_utf8(&buf)
                        .map_err(|_| (LexerError::InvalidToken, place.clone()));
                    if b.is_err() {
                        if buf.len() >= 2
                            && *(buf.iter().nth(0).unwrap()) == 34
                            && *(buf.iter().nth(buf.len() - 1).unwrap()) == 34
                        {
                            break 'out TokenType::StrLiteral((&buf[1..buf.len() - 1]).to_vec());
                        } else if *(buf.iter().nth(0).unwrap()) == 34
                            || *(buf.iter().nth(buf.len() - 1).unwrap()) == 34
                        {
                            return Err((LexerError::UnclosedStringLiteral, place));
                        } else {
                            return Err((LexerError::InvalidToken, place));
                        }
                    } else {
                        if is_ident(b.as_ref().unwrap()) {
                            break 'out TokenType::Ident(b.as_ref().unwrap().to_string());
                        } else if b.as_ref().unwrap().len() != 0
                            && b.as_ref().unwrap().chars().all(|x| x.is_ascii_digit())
                        {
                            let parsed = b.as_ref().unwrap().parse::<u64>();
                            break 'out TokenType::Number(
                                parsed.map_err(|_| (LexerError::InvalidToken, place.clone()))?,
                            );
                        } else if b.as_ref().unwrap().len() >= 2
                            && b.as_ref().unwrap().chars().nth(0).unwrap() == '"'
                            && b.as_ref()
                                .unwrap()
                                .chars()
                                .nth(b.as_ref().unwrap().len() - 1)
                                .unwrap()
                                == '"'
                        {
                            break 'out TokenType::StrLiteral((&buf[1..buf.len() - 1]).to_vec());
                        } else if b.as_ref().unwrap().chars().nth(0).unwrap() == '"'
                            || b.as_ref()
                                .unwrap()
                                .chars()
                                .nth(b.as_ref().unwrap().len() - 1)
                                .unwrap()
                                == '"'
                        {
                            return Err((LexerError::UnclosedStringLiteral, place));
                        } else {
                            return Err((LexerError::InvalidToken, place));
                        }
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
                    toktype: TokenType::StrLiteral("abc".to_string().into()),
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

    #[test]
    fn lexer_test5() {
        let txt = "\"abc\\n\"";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![Token {
                toktype: TokenType::StrLiteral("abc\n".to_string().into()),
                place: CodePlace {
                    beginline: 1,
                    begincol: Some(1),
                    endline: None,
                    endcol: None,
                },
            },],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test6() {
        let txt = "\"";
        let tokens = lexer(txt);

        assert!(tokens.is_err(), "Lexer didn't fail.");
        assert_eq!(
            tokens.unwrap_err(),
            (
                LexerError::UnclosedStringLiteral,
                CodePlace {
                    beginline: 1,
                    begincol: Some(1),
                    endline: None,
                    endcol: None
                }
            ),
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test7() {
        let txt = "pri ntf";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Ident("pri".to_string()),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(1),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Ident("ntf".to_string()),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(5),
                        endline: None,
                        endcol: None,
                    },
                }
            ],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test8() {
        let txt = "\"\\a \\b \\f \\n \\r \\t \\v \\0 \\1 \\2 \\3 \\4 \\5 \\6 \\7 \\\\ \\x1b\"";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::StrLiteral("\x07 \x08 \x0c \x0a \x0d \x09 \x0b \x00 \x01 \x02 \x03 \x04 \x05 \x06 \x07 \\ \x1b".as_bytes().to_vec()),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(1),
                        endline: None,
                        endcol: None,
                    },
                },
            ],
            "Lexer produced wrong tokens."
        );
    }
}
