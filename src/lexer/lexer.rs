use crate::CodePlace;
use std::borrow::Cow;

#[derive(PartialEq, Debug)]
pub struct Token<'src> {
    pub toktype: TokenType<'src>,
    pub place: CodePlace,
}

#[derive(Clone, Debug, PartialEq)]
pub enum TokenType<'src> {
    Ident(&'src str),
    Keyword(&'src str),
    Operator(&'src str),
    Number(u64),
    StrLiteral(Cow<'src, [u8]>),
    Colon,
    Semicolon,
    LeftParenthesis,
    RightParenthesis,
    LeftSquareBracket,
    RightSquareBracket,
    LeftCurlyBracket,
    RightCurlyBracket,
    Comma,
    Arrow,
    FatArrow,
    Dot,
    DotDot,
    Underscore,
    Undefined,
}

#[derive(Debug, PartialEq)]
pub enum LexerError {
    InvalidToken,
    UnclosedStringLiteral,
    InvalidEscape,
    InvalidHexCode,
}

impl<'src> Token<'src> {
    pub fn get_str(&self) -> Cow<'src, str> {
        match self.toktype {
            TokenType::Ident(ref s) => Cow::Borrowed(s),
            TokenType::Keyword(ref s) => Cow::Borrowed(s),
            TokenType::Operator(ref s) => Cow::Borrowed(s),
            TokenType::Number(n) => Cow::Owned(format!("{}", n)),
            TokenType::StrLiteral(ref n) => Cow::Owned(String::from_utf8_lossy(n).to_string()),
            TokenType::Colon => Cow::Borrowed(":"),
            TokenType::Semicolon => Cow::Borrowed(";"),
            TokenType::LeftParenthesis => Cow::Borrowed("("),
            TokenType::RightParenthesis => Cow::Borrowed(")"),
            TokenType::LeftSquareBracket => Cow::Borrowed("["),
            TokenType::RightSquareBracket => Cow::Borrowed("]"),
            TokenType::LeftCurlyBracket => Cow::Borrowed("{"),
            TokenType::RightCurlyBracket => Cow::Borrowed("}"),
            TokenType::Comma => Cow::Borrowed(","),
            TokenType::Arrow => Cow::Borrowed("->"),
            TokenType::FatArrow => Cow::Borrowed("=>"),
            TokenType::Dot => Cow::Borrowed("."),
            TokenType::DotDot => Cow::Borrowed(".."),
            TokenType::Underscore => Cow::Borrowed("_"),
            TokenType::Undefined => unreachable!(),
        }
    }
}

fn is_ident(line: &str) -> bool {
    if line.len() < 1 {
        return false;
    }

    let first_char = line.chars().nth(0).unwrap();
    if !((first_char >= 'A' && first_char <= 'Z')
        || (first_char >= 'a' && first_char <= 'z')
        || (first_char == '_'))
    {
        return false;
    }

    line.chars().all(|x: char| {
        (x >= '0' && x <= '9') || (x >= 'A' && x <= 'Z') || (x >= 'a' && x <= 'z') || (x == '_')
    })
}

fn parse_ident<'src>(file: &'src str, token: &mut TokenType<'src>) -> usize {
    let mut i = 0;

    loop {
        if i >= file.len() {
            break;
        }

        if !is_ident(&file[..i + 1]) {
            break;
        }

        i += 1;
    }

    *token = TokenType::Ident(&file[..i]);

    i
}

fn parse_number(file: &str, token: &mut TokenType) -> Option<usize> {
    let mut end = 0;
    let mut i = 0;
    let mut base = 10;
    let mut begin = 0;
    let mut underscore_seen = false;
    let s: Cow<'_, str>;

    loop {
        if i >= file.len() {
            break;
        }

        let c = file.chars().nth(i).unwrap();

        if c == '_' {
            underscore_seen = true;
            end += 1;
            i += 1;
            continue;
        }

        end += 1;

        if (!c.is_ascii_digit() && !(base == 16 && c.is_ascii_hexdigit()))
            && !(i == 1 && (c == 'b' || c == 'x' || c == 'o'))
        {
            end -= 1;
            break;
        }

        if i == 1 && (c == 'b' || c == 'x' || c == 'o') {
            if file.chars().nth(i - 1).unwrap() != '0' {
                return None;
            }

            begin = 2;

            base = match c {
                'b' => 2,
                'o' => 8,
                'x' => 16,
                _ => unreachable!(),
            };
        }

        i += 1;
    }

    s = if !underscore_seen {
        Cow::Borrowed(&file[begin..end])
    } else {
        Cow::Owned((&file[begin..end]).replace("_", ""))
    };

    *token = TokenType::Number(u64::from_str_radix(&s, base).ok()?);

    Some(i)
}

fn parse_operator<'src>(
    file: &'src str,
    token: &mut TokenType<'src>,
    operators: &[&str],
) -> Option<usize> {
    let mut end = 0;
    let mut i = 0;
    let mut true_seen = false;
    let max_len = operators.iter().map(|s| s.len()).max()?;

    loop {
        if i >= file.len() {
            break;
        }

        end += 1;

        if true_seen && end > max_len {
            end -= 1;
            break;
        }

        if !true_seen && end > max_len {
            return None;
        }

        if !true_seen && operators.contains(&&file[..end]) {
            true_seen = true;
        }

        if true_seen && !operators.contains(&&file[..end]) {
            end -= 1;
            break;
        }

        i += 1;
    }

    *token = TokenType::Operator(&file[..end]);

    Some(i)
}

pub fn lexer<'src>(file: &'src str) -> Result<Vec<Token<'src>>, Vec<(LexerError, CodePlace)>> {
    let keywords = [
        "const", "struct", "fn", "if", "else", "return", "mut", "new", "local", "free", "defer",
        "or", "default", "move", "for", "foreach", "in", "panic", "try", "yield", "while", "pub",
        "attempt", "match", "enum", "operator", "continue", "break",
    ];
    let operators = [
        "->", "?", "+", "-", "*", "/", "=>", "!", "=", "==", "!=", "&&", "||", "<", ">", "<=",
        ">=", "<<", ">>", "&", "|", "~", "^", "%", "+=", "-=", "*=", "/=", "&=", "|=", "<<=",
        ">>=", "%=", "~=", "^=", "++", "--",
    ];
    let whitespace = [' ', '\t', '\r', '\n'];
    let mut i: usize = 0;
    let mut tokens = Vec::new();
    let mut place: CodePlace;
    let mut line;
    let mut token: TokenType;
    let mut strbuf: Option<Vec<u8>>;
    let mut strbegin;
    let mut strchar: char;
    let mut errors: Vec<(LexerError, CodePlace)> = Vec::new();
    let mut errors_occured;
    let mut j: usize = 1;
    let mut last_i: usize = 0;

    'main: while i < file.len() {
        if i > 0 && file.chars().nth(i - 1).unwrap_or('\x00') == '\n' {
            j = 0;
        }

        j += i - last_i;
        last_i = i;

        line = file[..i].chars().filter(|&x| x == '\n').count() + 1;
        place = CodePlace {
            beginline: line,
            begincol: Some(j),
            endline: None,
            endcol: None,
        };

        token = TokenType::Undefined;
        errors_occured = false;

        if file.chars().nth(i).unwrap() == '/'
            && i + 1 < file.len()
            && file.chars().nth(i + 1).unwrap() == '/'
        {
            i += 2;
            while i < file.len() && file.chars().nth(i).unwrap() != '\n' {
                i += 1;
            }
            continue;
        } else if file.chars().nth(i).unwrap() == '"' {
            i += 1;
            strbegin = i;
            strbuf = None;
            while file.chars().nth(i).unwrap_or_else(|| {
                errors.push((LexerError::UnclosedStringLiteral, place));
                i += 1;
                errors_occured = true;
                '"'
            }) != '"'
            {
                strchar = file.chars().nth(i).unwrap();
                if strchar == '\\' {
                    let s = match strbuf {
                        Some(_) => strbuf.as_mut().unwrap(),
                        None => {
                            strbuf = Some(file[strbegin..i].as_bytes().to_vec());
                            strbuf.as_mut().unwrap()
                        }
                    };

                    if i + 1 >= file.len() {
                        errors.push((LexerError::InvalidEscape, place));
                        continue 'main;
                    }

                    i += 1;

                    let nextch = file.chars().nth(i).unwrap();

                    s.push(match nextch {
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
                            let mut ch = file.chars().nth(i + 1).unwrap();
                            let old_i = i;

                            while (ch >= '0' && ch <= '9')
                                || (ch >= 'A' && ch <= 'F')
                                || (ch >= 'a' && ch <= 'f')
                            {
                                i += 1;
                                ch = file.chars().nth(i + 1).unwrap();
                            }

                            if old_i == i {
                                errors.push((LexerError::InvalidHexCode, place));
                                i += 1;
                                continue 'main;
                            }

                            let res = u8::from_str_radix(&file[old_i + 1..i + 1], 16);

                            if res.is_err() {
                                errors.push((LexerError::InvalidHexCode, place));
                                i += 1;
                                continue 'main;
                            }

                            res.unwrap()
                        }
                        _ => {
                            errors.push((LexerError::InvalidEscape, place));
                            i += 1;
                            continue 'main;
                        }
                    });
                } else {
                    match strbuf {
                        Some(ref mut x) => x.push(strchar as u8),
                        None => (),
                    }
                }
                i += 1;
            }

            if errors_occured {
                continue 'main;
            }

            i += 1;
            token = TokenType::StrLiteral(match strbuf {
                Some(x) => Cow::Owned(x),
                None => Cow::Borrowed(&file[strbegin..i - 1].as_bytes()),
            });
        } else {
            match file.chars().nth(i).unwrap() {
                'a'..='z' | 'A'..='Z' => {
                    i += parse_ident(&file[i..], &mut token);
                }
                '0'..='9' => {
                    i += parse_number(&file[i..], &mut token).unwrap_or_else(|| {
                        errors.push((LexerError::InvalidToken, place));
                        errors_occured = true;
                        (&file[i..])
                            .chars()
                            .position(|x| whitespace.contains(&x))
                            .unwrap_or(1)
                    });

                    if errors_occured {
                        continue 'main;
                    }
                }
                ':' => {
                    token = TokenType::Colon;
                    i += 1;
                }
                ';' => {
                    token = TokenType::Semicolon;
                    i += 1;
                }
                '(' => {
                    token = TokenType::LeftParenthesis;
                    i += 1;
                }
                ')' => {
                    token = TokenType::RightParenthesis;
                    i += 1;
                }
                '[' => {
                    token = TokenType::LeftSquareBracket;
                    i += 1;
                }
                ']' => {
                    token = TokenType::RightSquareBracket;
                    i += 1;
                }
                '{' => {
                    token = TokenType::LeftCurlyBracket;
                    i += 1;
                }
                '}' => {
                    token = TokenType::RightCurlyBracket;
                    i += 1;
                }
                ',' => {
                    token = TokenType::Comma;
                    i += 1;
                }
                '.' if file.chars().nth(i + 1).unwrap_or('\x00') == '.' => {
                    token = TokenType::DotDot;
                    i += 2;
                }
                '.' => {
                    token = TokenType::Dot;
                    i += 1;
                }
                '_' => {
                    token = TokenType::Underscore;
                    i += 1;
                }
                _ if operators
                    .iter()
                    .any(|x| x.chars().nth(0).unwrap() == file.chars().nth(i).unwrap()) =>
                {
                    i += parse_operator(&file[i..], &mut token, &operators).unwrap_or_else(|| {
                        errors.push((LexerError::InvalidToken, place));
                        errors_occured = true;
                        (&file[i..])
                            .chars()
                            .position(|x| whitespace.contains(&x))
                            .unwrap_or(1)
                    });

                    if errors_occured {
                        continue 'main;
                    }
                }
                _ if whitespace.contains(&file.chars().nth(i).unwrap()) => {
                    i += 1;
                    continue;
                }
                _ => {
                    errors.push((LexerError::InvalidToken, place));
                    i += 1;
                    continue 'main;
                }
            }
        }

        tokens.push(Token {
            toktype: token,
            place: place,
        });
    }

    if errors.len() != 0 {
        return Err(errors);
    }

    Ok(tokens
        .into_iter()
        .map(|x| match x.toktype {
            TokenType::Ident(s) => {
                if keywords.contains(&s) {
                    return Token {
                        toktype: TokenType::Keyword(s),
                        place: x.place,
                    };
                } else {
                    return Token {
                        toktype: TokenType::Ident(s),
                        place: x.place,
                    };
                }
            }
            TokenType::Operator(s) if s == "->" => {
                return Token {
                    toktype: TokenType::Arrow,
                    place: x.place,
                }
            }
            TokenType::Operator(s) if s == "=>" => {
                return Token {
                    toktype: TokenType::FatArrow,
                    place: x.place,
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
                    toktype: TokenType::Keyword("const"),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(1),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Ident("variable"),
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
                    toktype: TokenType::Ident("u32"),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(17),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Operator("="),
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
            vec![(
                LexerError::InvalidToken,
                CodePlace {
                    beginline: 1,
                    begincol: Some(7),
                    endline: None,
                    endcol: None,
                }
            )],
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
            vec![(
                LexerError::UnclosedStringLiteral,
                CodePlace {
                    beginline: 1,
                    begincol: Some(11),
                    endline: None,
                    endcol: None,
                }
            )],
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
                    toktype: TokenType::Ident("x"),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(1),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Operator("="),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(3),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::StrLiteral(Cow::Borrowed("abc".as_bytes())),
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
                toktype: TokenType::StrLiteral(Cow::Owned("abc\n".as_bytes().to_vec())),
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
            vec![(
                LexerError::UnclosedStringLiteral,
                CodePlace {
                    beginline: 1,
                    begincol: Some(1),
                    endline: None,
                    endcol: None
                }
            )],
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
                    toktype: TokenType::Ident("pri"),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(1),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Ident("ntf"),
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
                    toktype: TokenType::StrLiteral(Cow::Owned("\x07 \x08 \x0c \x0a \x0d \x09 \x0b \x00 \x01 \x02 \x03 \x04 \x05 \x06 \x07 \\ \x1b".as_bytes().to_vec())),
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

    #[test]
    fn lexer_test9() {
        let txt = "123 + 456";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Number(123),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(1),
                        endline: None,
                        endcol: None,
                    }
                },
                Token {
                    toktype: TokenType::Operator("+"),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(5),
                        endline: None,
                        endcol: None,
                    }
                },
                Token {
                    toktype: TokenType::Number(456),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(7),
                        endline: None,
                        endcol: None,
                    }
                },
            ],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test10() {
        let txt = "!maybe_val";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Operator("!"),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(1),
                        endline: None,
                        endcol: None,
                    }
                },
                Token {
                    toktype: TokenType::Ident("maybe_val"),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(2),
                        endline: None,
                        endcol: None,
                    }
                },
            ],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test11() {
        let txt = "0b100111010 0xDEADBEEF 0o472 314_159_265";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Number(314),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(1),
                        endline: None,
                        endcol: None,
                    }
                },
                Token {
                    toktype: TokenType::Number(0xDEADBEEF),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(13),
                        endline: None,
                        endcol: None,
                    }
                },
                Token {
                    toktype: TokenType::Number(314),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(24),
                        endline: None,
                        endcol: None,
                    }
                },
                Token {
                    toktype: TokenType::Number(314159265),
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(30),
                        endline: None,
                        endcol: None,
                    }
                },
            ],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test12() {
        let txt = "// This is a comment";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(tokens.unwrap(), vec![], "Lexer produced wrong tokens.");
    }

    #[test]
    fn lexer_test13() {
        let txt = "-> => . _ ..";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Arrow,
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(1),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::FatArrow,
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(4),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Dot,
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(7),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::Underscore,
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(9),
                        endline: None,
                        endcol: None,
                    },
                },
                Token {
                    toktype: TokenType::DotDot,
                    place: CodePlace {
                        beginline: 1,
                        begincol: Some(11),
                        endline: None,
                        endcol: None,
                    },
                },
            ]
        );
    }
}
