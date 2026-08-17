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
    FloatingPoint(f64),
    CharLiteral(u8),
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

#[derive(Hash, Debug, PartialEq, Clone, Copy, Eq)]
pub enum LexerError {
    InvalidToken,
    UnclosedStringLiteral,
    InvalidEscape,
    InvalidHexCode,
    NonUTF8Character,
}

impl<'src> Token<'src> {
    pub fn get_str(&self) -> Cow<'src, str> {
        match self.toktype {
            TokenType::Ident(ref s) => Cow::Borrowed(s),
            TokenType::Keyword(ref s) => Cow::Borrowed(s),
            TokenType::Operator(ref s) => Cow::Borrowed(s),
            TokenType::Number(n) => Cow::Owned(format!("{}", n)),
            TokenType::FloatingPoint(n) => Cow::Owned(format!("{}", n)),
            TokenType::StrLiteral(ref n) => Cow::Owned(format!("\"{}\"", {
                let mut s = String::from_utf8_lossy(n).to_string();
                let replacements = [
                    ("\\", "\\\\"),
                    ("\x07", "\\a"),
                    ("\x08", "\\b"),
                    ("\x0c", "\\f"),
                    ("\n", "\\n"),
                    ("\r", "\\r"),
                    ("\t", "\\t"),
                    ("\x0b", "\\v"),
                    ("\0", "\\0"),
                    ("\x01", "\\1"),
                    ("\x02", "\\2"),
                    ("\x03", "\\3"),
                    ("\x04", "\\4"),
                    ("\x05", "\\5"),
                    ("\x06", "\\6"),
                ];
                for replacement in replacements {
                    s = s.replace(replacement.0, replacement.1);
                }

                s
            })),
            TokenType::CharLiteral(ref n) => Cow::Owned(format!("{}", n)),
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

fn is_ident(line: &[u8]) -> bool {
    if line.len() < 1 {
        return false;
    }

    let first_char = line[0];
    if !((first_char >= b'A' && first_char <= b'Z')
        || (first_char >= b'a' && first_char <= b'z')
        || (first_char == b'_'))
    {
        return false;
    }

    if line.len() < 2 {
        return true;
    }

    (&line[1..])
        .iter()
        .all(|x: &u8| x.is_ascii_alphanumeric() || *x == b'_')
}

fn parse_ident<'src>(file: &'src [u8], token: &mut TokenType<'src>) -> usize {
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

    *token = TokenType::Ident(str::from_utf8(&file[..i]).unwrap());

    i
}

fn parse_number(file: &[u8], token: &mut TokenType) -> Option<usize> {
    let mut end = 0;
    let mut i = 0;
    let mut base = 10;
    let mut begin = 0;
    let mut underscore_seen = false;
    let mut floatingpoint = false;
    let s: Cow<'_, str>;

    loop {
        if i >= file.len() {
            break;
        }

        let c = file[i];

        if c == b'_' {
            underscore_seen = true;
            end += 1;
            i += 1;
            continue;
        }

        end += 1;

        if (!c.is_ascii_digit() && !(base == 16 && c.is_ascii_hexdigit()))
            && !(i == 1 && (c == b'b' || c == b'x' || c == b'o' || c == b'.'))
        {
            end -= 1;
            if i == 2 && file[1] == b'.' {
                floatingpoint = false;
                end -= 1;
                i -= 1;
            }
            break;
        }

        if i == 1 && (c == b'b' || c == b'x' || c == b'o') {
            if file[i - 1] != b'0' {
                return None;
            }

            begin = 2;

            base = match c {
                b'b' => 2,
                b'o' => 8,
                b'x' => 16,
                _ => unreachable!(),
            };
        }

        if i == 1 && c == b'.' {
            floatingpoint = true;
        }

        i += 1;
    }

    s = if !underscore_seen {
        Cow::Borrowed(str::from_utf8(&file[begin..end]).unwrap())
    } else {
        Cow::Owned((str::from_utf8(&file[begin..end]).unwrap()).replace("_", ""))
    };

    *token = if floatingpoint {
        TokenType::FloatingPoint(s.parse::<f64>().ok()?)
    } else {
        TokenType::Number(u64::from_str_radix(&s, base).ok()?)
    };

    Some(i)
}

fn parse_operator<'src>(
    file: &'src [u8],
    token: &mut TokenType<'src>,
    operators: &[&[u8]],
) -> Option<usize> {
    let mut end = 0;
    let mut i = 0;
    let mut true_seen = false;
    let max_len = 3;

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

        let contained = operators.contains(&&file[..end]);

        if !true_seen && contained {
            true_seen = true;
        }

        if true_seen && !contained {
            end -= 1;
            break;
        }

        i += 1;
    }

    *token = TokenType::Operator(str::from_utf8(&file[..end]).unwrap());

    Some(i)
}

fn parse_special_char<'src>(file: &'src [u8]) -> (Result<u8, LexerError>, usize) {
    let mut i = 0;
    (
        Ok(match file[0] {
            b'a' => 0x07,
            b'b' => 0x08,
            b'f' => 0x0C,
            b'n' => 0x0A,
            b'r' => 0x0D,
            b't' => 0x09,
            b'v' => 0x0B,
            b'0' => 0x00,
            b'1' => 0x01,
            b'2' => 0x02,
            b'3' => 0x03,
            b'4' => 0x04,
            b'5' => 0x05,
            b'6' => 0x06,
            b'7' => 0x07,
            b'\\' => 0x5C,
            b'x' => {
                let mut ch = file[i + 1];
                let old_i = i;

                while (ch >= b'0' && ch <= b'9')
                    || (ch >= b'A' && ch <= b'F')
                    || (ch >= b'a' && ch <= b'f')
                {
                    i += 1;
                    ch = file[i + 1];
                }

                if old_i == i {
                    i += 1;
                    return (Err(LexerError::InvalidHexCode), i);
                }

                let res = u8::from_str_radix(str::from_utf8(&file[old_i + 1..i + 1]).unwrap(), 16);

                if res.is_err() {
                    i += 1;
                    return (Err(LexerError::InvalidHexCode), i);
                }

                res.unwrap()
            }
            _ => {
                i += 1;
                return (Err(LexerError::InvalidEscape), i);
            }
        }),
        i,
    )
}

fn parse_char_literal<'src>(file: &'src [u8]) -> (Result<u8, LexerError>, usize) {
    let mut i;
    let ch = if file[0] == b'\\' {
        if file.len() < 2 {
            return (Err(LexerError::InvalidEscape), 1);
        }
        let ch = parse_special_char(&file[1..]);
        if ch.0.is_err() {
            return (ch.0, ch.1 + 1);
        } else {
            i = ch.1 + 2;
        }
        ch.0.unwrap()
    } else {
        i = 1;
        file[0]
    };

    (
        match file.get(i) {
            Some(n) if *n == b'\'' => Ok(ch),
            _ => {
                i -= 1;
                Err(LexerError::UnclosedStringLiteral)
            }
        },
        i + 1,
    )
}

pub fn lexer<'src>(file: &'src [u8]) -> Result<Vec<Token<'src>>, Vec<(LexerError, CodePlace)>> {
    let keywords = [
        "const", "struct", "fn", "if", "else", "return", "mut", "new", "local", "free", "defer",
        "or", "default", "move", "for", "foreach", "in", "panic", "yield", "while", "pub",
        "attempt", "match", "enum", "operator", "continue", "break", "false", "true", "generic",
        "never",
    ];
    let operators: [&[u8]; _] = [
        b"->", b"?", b"+", b"-", b"*", b"/", b"=>", b"!", b"=", b"==", b"!=", b"&&", b"||", b"<",
        b">", b"<=", b">=", b"<<", b">>", b"&", b"|", b"~", b"^", b"%", b"+=", b"-=", b"*=", b"/=",
        b"&=", b"|=", b"<<=", b">>=", b"%=", b"~=", b"^=", b"++", b"--",
    ];
    let whitespace = [b' ', b'\t', b'\r', b'\n'];
    let mut i: usize = 0;
    let mut tokens = Vec::new();
    let mut place: CodePlace;
    let mut line = 1;
    let mut token: TokenType;
    let mut strbuf: Option<Vec<u8>>;
    let mut strbegin;
    let mut strchar: char;
    let mut errors: Vec<(LexerError, CodePlace)> = Vec::new();
    let mut errors_occured;
    let mut j: usize = 1;
    let mut last_i: usize = 0;
    let mut op_lookup = [false; 256];
    for x in &operators {
        op_lookup[x[0] as usize] = true;
    }

    'main: while i < file.len() {
        if i > 0 && *file.get(i - 1).unwrap_or(&b'\x00') == b'\n' {
            j = 0;
        }

        j += i - last_i;
        last_i = i;

        place = CodePlace::new(line, j);

        token = TokenType::Undefined;
        errors_occured = false;

        if file[i] == b'/' && i + 1 < file.len() && file[i + 1] == b'/' {
            i += 2;
            while i < file.len() && file[i] != b'\n' {
                i += 1;
            }
            line += 1;
            continue;
        } else if file[i] == b'\"' {
            i += 1;
            strbegin = i;
            strbuf = None;
            while *file.get(i).unwrap_or_else(|| {
                errors.push((LexerError::UnclosedStringLiteral, place));
                i += 1;
                errors_occured = true;
                &b'"'
            }) != b'"'
            {
                strchar = file[i] as char;
                if strchar == '\\' {
                    let s = match strbuf {
                        Some(_) => strbuf.as_mut().unwrap(),
                        None => {
                            strbuf = Some(file[strbegin..i].to_vec());
                            strbuf.as_mut().unwrap()
                        }
                    };

                    if i + 1 >= file.len() {
                        errors.push((LexerError::InvalidEscape, place));
                        continue 'main;
                    }

                    i += 1;

                    let ch = parse_special_char(&file[i..]);
                    i += ch.1;

                    match ch.0 {
                        Err(e) => errors.push((e, place)),
                        Ok(t) => s.push(t),
                    }
                } else {
                    match strbuf {
                        Some(ref mut x) => {
                            if x == b"\n" {
                                line += 1
                            }
                            x.push(strchar as u8)
                        }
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
                None => Cow::Borrowed(&file[strbegin..i - 1]),
            });
        } else {
            match file[i] {
                _ if whitespace.contains(&file[i]) => {
                    if file[i] == b'\n' {
                        line += 1;
                    }
                    i += 1;
                    continue;
                }
                b'a'..=b'z' | b'A'..=b'Z' => {
                    i += parse_ident(&file[i..], &mut token);
                }
                b'0'..=b'9' => {
                    i += parse_number(&file[i..], &mut token).unwrap_or_else(|| {
                        errors.push((LexerError::InvalidToken, place));
                        errors_occured = true;
                        (&file[i..])
                            .iter()
                            .position(|x| whitespace.contains(&x))
                            .unwrap_or(1)
                    });

                    if errors_occured {
                        continue 'main;
                    }
                }
                b'\'' => {
                    if i + 1 >= file.len() {
                        errors.push((LexerError::UnclosedStringLiteral, place));
                        i += 1;
                        continue 'main;
                    }
                    let ch = parse_char_literal(&file[i + 1..]);
                    i += ch.1 + 1;
                    if ch.0.is_err() {
                        i += 1;
                        errors.push((ch.0.unwrap_err(), place));
                    } else {
                        token = TokenType::CharLiteral(ch.0.unwrap());
                    }
                }
                b':' => {
                    token = TokenType::Colon;
                    i += 1;
                }
                b';' => {
                    token = TokenType::Semicolon;
                    i += 1;
                }
                b'(' => {
                    token = TokenType::LeftParenthesis;
                    i += 1;
                }
                b')' => {
                    token = TokenType::RightParenthesis;
                    i += 1;
                }
                b'[' => {
                    token = TokenType::LeftSquareBracket;
                    i += 1;
                }
                b']' => {
                    token = TokenType::RightSquareBracket;
                    i += 1;
                }
                b'{' => {
                    token = TokenType::LeftCurlyBracket;
                    i += 1;
                }
                b'}' => {
                    token = TokenType::RightCurlyBracket;
                    i += 1;
                }
                b',' => {
                    token = TokenType::Comma;
                    i += 1;
                }
                b'.' if file.len() > i + 1 && file[i + 1] == b'.' => {
                    token = TokenType::DotDot;
                    i += 2;
                }
                b'.' => {
                    token = TokenType::Dot;
                    i += 1;
                }
                b'_' => {
                    token = TokenType::Underscore;
                    i += 1;
                }
                _ if op_lookup[file[i] as usize] => {
                    i += parse_operator(&file[i..], &mut token, &operators).unwrap_or_else(|| {
                        errors.push((LexerError::InvalidToken, place));
                        errors_occured = true;
                        (&file[i..])
                            .iter()
                            .position(|x| whitespace.contains(&x))
                            .unwrap_or(1)
                    });

                    if errors_occured {
                        continue 'main;
                    }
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
    use pretty_assertions::assert_eq;

    #[test]
    fn is_ident_test1() {
        let txt = b"";

        let word = is_ident(txt);

        assert_eq!(word, false, "Function didn't work correctly.");
    }

    #[test]
    fn is_ident_test2() {
        let txt = b"print";

        let word = is_ident(txt);

        assert_eq!(word, true, "Function didn't work correctly.");
    }

    #[test]
    fn is_ident_test3() {
        let txt = b"print314";

        let word = is_ident(txt);

        assert_eq!(word, true, "Function didn't work correctly.");
    }

    #[test]
    fn is_ident_test4() {
        let txt = b"314print";

        let word = is_ident(txt);

        assert_eq!(word, false, "Function didn't work correctly.");
    }

    #[test]
    fn lexer_test1() {
        let txt = b"const variable: u32 = 314;";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Keyword("const"),
                    place: CodePlace::new(1, 1),
                },
                Token {
                    toktype: TokenType::Ident("variable"),
                    place: CodePlace::new(1, 7),
                },
                Token {
                    toktype: TokenType::Colon,
                    place: CodePlace::new(1, 15),
                },
                Token {
                    toktype: TokenType::Ident("u32"),
                    place: CodePlace::new(1, 17),
                },
                Token {
                    toktype: TokenType::Operator("="),
                    place: CodePlace::new(1, 21),
                },
                Token {
                    toktype: TokenType::Number(314),
                    place: CodePlace::new(1, 23),
                },
                Token {
                    toktype: TokenType::Semicolon,
                    place: CodePlace::new(1, 26),
                }
            ],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test2() {
        let txt = b"const @";
        let tokens = lexer(txt);

        assert!(tokens.is_err(), "Lexer didn't fail.");
        assert_eq!(
            tokens.unwrap_err(),
            vec![(LexerError::InvalidToken, CodePlace::new(1, 7))],
            "Lexer produced the wrong error."
        );
    }

    #[test]
    fn lexer_test3() {
        let txt = b"const x = \"abc";
        let tokens = lexer(txt);

        assert!(tokens.is_err(), "Lexer didn't fail.");
        assert_eq!(
            tokens.unwrap_err(),
            vec![(LexerError::UnclosedStringLiteral, CodePlace::new(1, 11))],
            "Lexer produced the wrong error."
        );
    }

    #[test]
    fn lexer_test4() {
        let txt = b"x = \"abc\";";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Ident("x"),
                    place: CodePlace::new(1, 1),
                },
                Token {
                    toktype: TokenType::Operator("="),
                    place: CodePlace::new(1, 3),
                },
                Token {
                    toktype: TokenType::StrLiteral(Cow::Borrowed("abc".as_bytes())),
                    place: CodePlace::new(1, 5),
                },
                Token {
                    toktype: TokenType::Semicolon,
                    place: CodePlace::new(1, 10),
                },
            ],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test5() {
        let txt = b"\"abc\\n\"";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![Token {
                toktype: TokenType::StrLiteral(Cow::Owned("abc\n".as_bytes().to_vec())),
                place: CodePlace::new(1, 1),
            },],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test6() {
        let txt = b"\"";
        let tokens = lexer(txt);

        assert!(tokens.is_err(), "Lexer didn't fail.");
        assert_eq!(
            tokens.unwrap_err(),
            vec![(LexerError::UnclosedStringLiteral, CodePlace::new(1, 1))],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test7() {
        let txt = b"pri ntf";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Ident("pri"),
                    place: CodePlace::new(1, 1),
                },
                Token {
                    toktype: TokenType::Ident("ntf"),
                    place: CodePlace::new(1, 5),
                }
            ],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test8() {
        let txt = b"\"\\a \\b \\f \\n \\r \\t \\v \\0 \\1 \\2 \\3 \\4 \\5 \\6 \\7 \\\\ \\x1b\"";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::StrLiteral(Cow::Owned("\x07 \x08 \x0c \x0a \x0d \x09 \x0b \x00 \x01 \x02 \x03 \x04 \x05 \x06 \x07 \\ \x1b".as_bytes().to_vec())),
                    place: CodePlace::new(1, 1),
                },
            ],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test9() {
        let txt = b"123 + 456";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Number(123),
                    place: CodePlace::new(1, 1)
                },
                Token {
                    toktype: TokenType::Operator("+"),
                    place: CodePlace::new(1, 5)
                },
                Token {
                    toktype: TokenType::Number(456),
                    place: CodePlace::new(1, 7)
                },
            ],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test10() {
        let txt = b"!maybe_val";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Operator("!"),
                    place: CodePlace::new(1, 1)
                },
                Token {
                    toktype: TokenType::Ident("maybe_val"),
                    place: CodePlace::new(1, 2)
                },
            ],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test11() {
        let txt = b"0b100111010 0xDEADBEEF 0o472 314_159_265";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Number(314),
                    place: CodePlace::new(1, 1)
                },
                Token {
                    toktype: TokenType::Number(0xDEADBEEF),
                    place: CodePlace::new(1, 13)
                },
                Token {
                    toktype: TokenType::Number(314),
                    place: CodePlace::new(1, 24)
                },
                Token {
                    toktype: TokenType::Number(314159265),
                    place: CodePlace::new(1, 30)
                },
            ],
            "Lexer produced wrong tokens."
        );
    }

    #[test]
    fn lexer_test12() {
        let txt = b"// This is a comment";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(tokens.unwrap(), vec![], "Lexer produced wrong tokens.");
    }

    #[test]
    fn lexer_test13() {
        let txt = b"-> => . _ ..";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Arrow,
                    place: CodePlace::new(1, 1),
                },
                Token {
                    toktype: TokenType::FatArrow,
                    place: CodePlace::new(1, 4),
                },
                Token {
                    toktype: TokenType::Dot,
                    place: CodePlace::new(1, 7),
                },
                Token {
                    toktype: TokenType::Underscore,
                    place: CodePlace::new(1, 9),
                },
                Token {
                    toktype: TokenType::DotDot,
                    place: CodePlace::new(1, 11),
                },
            ]
        );
    }

    #[test]
    fn lexer_test14() {
        let txt = b"3.14 3..14 never";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::FloatingPoint(3.14),
                    place: CodePlace::new(1, 1)
                },
                Token {
                    toktype: TokenType::Number(3),
                    place: CodePlace::new(1, 6)
                },
                Token {
                    toktype: TokenType::DotDot,
                    place: CodePlace::new(1, 7)
                },
                Token {
                    toktype: TokenType::Number(14),
                    place: CodePlace::new(1, 9)
                },
                Token {
                    toktype: TokenType::Keyword("never"),
                    place: CodePlace::new(1, 12)
                },
            ],
        );
    }

    #[test]
    fn lexer_test15() {
        let txt = b"'a' '\\x1b' '\\\\'";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::CharLiteral(97),
                    place: CodePlace::new(1, 1),
                },
                Token {
                    toktype: TokenType::CharLiteral(27),
                    place: CodePlace::new(1, 5),
                },
                Token {
                    toktype: TokenType::CharLiteral(92),
                    place: CodePlace::new(1, 12),
                },
            ]
        );
    }

    #[test]
    fn lexer_test16() {
        let txt = b">>=+";
        let tokens = lexer(txt);

        assert!(tokens.is_ok(), "Lexer failed for no reason.");
        assert_eq!(
            tokens.unwrap(),
            vec![
                Token {
                    toktype: TokenType::Operator(">>="),
                    place: CodePlace::new(1, 1),
                },
                Token {
                    toktype: TokenType::Operator("+"),
                    place: CodePlace::new(1, 4),
                },
            ]
        );
    }

    #[test]
    fn lexer_test17() {
        let txt = b"@'";
        let tokens = lexer(txt);

        assert!(tokens.is_err(), "Lexer didn't fail.");
    }

    #[test]
    fn lexer_test18() {
        let txt = b"1.21 \"abc\" 'a' : _";
        let tokens = lexer(txt).unwrap();

        assert_eq!(
            tokens,
            vec![
                Token {
                    toktype: TokenType::FloatingPoint(1.21),
                    place: CodePlace::new(1, 1),
                },
                Token {
                    toktype: TokenType::StrLiteral(Cow::Borrowed(b"abc")),
                    place: CodePlace::new(1, 6),
                },
                Token {
                    toktype: TokenType::CharLiteral(b'a'),
                    place: CodePlace::new(1, 12),
                },
                Token {
                    toktype: TokenType::Colon,
                    place: CodePlace::new(1, 16),
                },
                Token {
                    toktype: TokenType::Underscore,
                    place: CodePlace::new(1, 18),
                },
            ]
        );
        assert_eq!(tokens[0].get_str(), Cow::<str>::Owned("1.21".to_string()));
        assert_eq!(
            tokens[1].get_str(),
            Cow::<str>::Owned("\"abc\"".to_string())
        );
        assert_eq!(tokens[2].get_str(), Cow::<str>::Owned("97".to_string()));
        assert_eq!(tokens[3].get_str(), Cow::<str>::Borrowed(":"));
        assert_eq!(tokens[4].get_str(), Cow::<str>::Borrowed("_"));
    }

    #[test]
    fn lexer_test19() {
        let txt = b"1x1 '\\x' '\\xfff' '\\' 'a \"\xe7\"";
        let tokens = lexer(txt);

        assert_eq!(
            tokens.unwrap_err(),
            vec![
                (LexerError::InvalidToken, CodePlace::new(1, 1)),
                (LexerError::InvalidHexCode, CodePlace::new(1, 5)),
                (LexerError::InvalidHexCode, CodePlace::new(1, 10)),
                (LexerError::InvalidEscape, CodePlace::new(1, 18)),
                (LexerError::UnclosedStringLiteral, CodePlace::new(1, 22)),
            ]
        );
    }

    #[test]
    fn lexer_test20() {
        let txt = b"\"A multi-
                        line
                        s
                        t
                        r
                        i
                        n
                        g.\"";
        let tokens = lexer(txt);

        assert_eq!(
            tokens.unwrap(),
            vec![Token {
                toktype: TokenType::StrLiteral(Cow::Borrowed(&txt[1..txt.len() - 1])),
                place: CodePlace::new(1, 1),
            },]
        );
    }

    #[test]
    fn lexer_test21() {
        let txt = "\"アシュラへようこそ\"";
        let tokens = lexer(txt.as_bytes());

        assert_eq!(
            tokens.unwrap(),
            vec![Token {
                toktype: TokenType::StrLiteral(Cow::Borrowed((&txt[1..txt.len() - 1]).as_bytes())),
                place: CodePlace::new(1, 1),
            },]
        );
    }
}
