use std::{
    iter::{Enumerate, Peekable},
    str::Chars,
};

#[derive(Clone, Debug, PartialEq)]
pub enum TokenType {
    SquareBracketOpen,
    SquareBracketClose,
    CurlyBracketOpen,
    CurlyBracketClose,
    Comma,
    Colon,
    String(String),
    Number(f64),
    Boolean(bool),
    Null,
    Whitespace,
}

#[derive(Clone, Debug)]
pub struct Token {
    pub ty: TokenType,
    pub line: usize,
    pub char: usize,
}

#[derive(Debug)]
pub struct ParseError {
    ty: ParseErrorType,
    line: usize,
    char: usize,
}

impl ParseError {
    fn new(ty: ParseErrorType, line: usize, char: usize) -> Self {
        ParseError { ty, line, char }
    }
}

#[derive(Debug)]
enum ParseErrorType {
    UnexpectedEnd,
    UnexpectedValue,

    //strings
    MissingDoubleQuote,
    UnescapedEscape,
    UnknownEscape,
    UnknownUnicode,

    //number
    ExpectedDigits,
    InvalidNumber,

    // shouldnt be possible
    Unexpected,
}

type ParsingIterator<'a> = Peekable<Enumerate<Chars<'a>>>;

fn parse_string(chars: &mut ParsingIterator) -> Result<String, ParseErrorType> {
    use ParseErrorType as Error;

    let _ = chars.next().ok_or(Error::UnexpectedEnd)?;
    let mut result = String::new();

    while let Some((_, char)) = chars.next() {
        if char == '\"' {
            return Ok(result);
        }

        if char == '\\' {
            let (_, next_char) = chars.next().ok_or(Error::UnexpectedEnd)?;

            match next_char {
                '\"' => result.push('\"'),
                '\\' => result.push('\\'),
                '/' => result.push('/'),
                'b' => result.push('\x08'),
                'f' => result.push('\x0C'),
                'n' => result.push('\n'),
                'r' => result.push('\r'),
                't' => result.push('\t'),
                'u' => {
                    let unicode_chars = chars.take(4).map(|(_, char)| char).collect::<String>();

                    if unicode_chars.len() != 4 {
                        return Err(Error::UnexpectedEnd);
                    }

                    let unicode_u32 = u32::from_str_radix(&unicode_chars, 16)
                        .map_err(|_| Error::UnknownUnicode)?;
                    let unicode_char = char::from_u32(unicode_u32).ok_or(Error::UnknownUnicode)?;
                    result.push(unicode_char);
                }
                _ if next_char == ' ' => return Err(Error::UnescapedEscape),
                _ => return Err(Error::UnknownEscape),
            }
        }
    }

    Err(Error::MissingDoubleQuote)
}

fn parse_number(chars: &mut ParsingIterator) -> Result<f64, ParseErrorType> {
    use ParseErrorType as Error;

    fn parse_some_digits(
        chars: &mut ParsingIterator,
        result: &mut String,
    ) -> Result<(), ParseErrorType> {
        let current_len = result.len();
        parse_digits(chars, result);

        if current_len == result.len() {
            return Err(Error::ExpectedDigits);
        }
        Ok(())
    }

    fn parse_digits(chars: &mut ParsingIterator, result: &mut String) {
        while let Some((_, char)) = chars.next_if(|(_, char)| matches!(char, '0'..='9')) {
            result.push(char);
        }
    }

    let (_, first_char) = chars.next().ok_or(Error::UnexpectedEnd)?;

    let mut result = String::new();
    result.push(first_char);

    match first_char {
        '0' => {}
        '-' => parse_some_digits(chars, &mut result)?,
        '1'..='9' => parse_digits(chars, &mut result),
        _ => return Err(Error::Unexpected),
    }

    // check for fractional part
    if chars.next_if(|(_, ch)| *ch == '.').is_some() {
        result.push('.');
        parse_some_digits(chars, &mut result)?;
    }

    // check for exponent part
    if chars.next_if(|(_, ch)| *ch == 'e' || *ch == 'E').is_some() {
        result.push('e');

        if let Some((_, sign)) = chars.next_if(|(_, char)| *char == '+' || *char == '-') {
            result.push(sign);
        } else {
            result.push('+');
        }

        parse_some_digits(chars, &mut result)?;
    }

    let number = result.parse().map_err(|_| Error::InvalidNumber)?;

    Ok(number)
}

fn parse_bool(chars: &mut ParsingIterator) -> Result<bool, ParseErrorType> {
    use ParseErrorType as Error;

    let mut temp = String::new();
    let (_, first_char) = chars.next().ok_or(Error::UnexpectedEnd)?;

    temp.push(first_char);
    if first_char == 't' {
        temp.extend(chars.take(3).map(|(_, ch)| ch));

        if temp == "true" {
            return Ok(true);
        }
    } else if first_char == 'f' {
        temp.extend(chars.take(4).map(|(_, ch)| ch));

        if temp == "false" {
            return Ok(false);
        }
    } else {
        return Err(Error::Unexpected);
    }

    Err(Error::UnexpectedValue)
}

fn parse_null(chars: &mut ParsingIterator) -> Result<(), ParseErrorType> {
    use ParseErrorType as Error;

    let mut temp = String::new();
    temp.extend(chars.take(4).map(|(_, ch)| ch));

    if temp == "null" {
        return Ok(());
    }

    return Err(Error::UnexpectedValue);
}

pub fn tokenize_input(data: &str) -> Result<Vec<Token>, ParseError> {
    let mut tokens = vec![];

    for (line_number, line) in data.lines().enumerate() {
        let mut chars = line.chars().enumerate().peekable();
        // cloning value to omit borrow checker
        while let Some((char_number, char)) = chars.peek().map(|(a, b)| (*a, *b)) {
            macro_rules! ok_or_err {
                ($result:expr) => {
                    match $result {
                        Ok(result) => result,
                        Err(error_type) => {
                            return Err(ParseError::new(error_type, line_number, char_number))
                        }
                    }
                };
            }

            let token_type = match char {
                '[' => TokenType::SquareBracketOpen,
                ']' => TokenType::SquareBracketClose,
                '{' => TokenType::CurlyBracketOpen,
                '}' => TokenType::CurlyBracketClose,
                ',' => TokenType::Comma,
                ':' => TokenType::Colon,
                '\"' => TokenType::String(ok_or_err!(parse_string(&mut chars))),
                ' ' | '\n' | '\r' | '\t' => TokenType::Whitespace,
                '0'..='9' | '-' => TokenType::Number(ok_or_err!(parse_number(&mut chars))),
                't' | 'f' => TokenType::Boolean(ok_or_err!(parse_bool(&mut chars))),
                'n' => {
                    ok_or_err!(parse_null(&mut chars));
                    TokenType::Null
                }
                _ => {
                    return Err(ParseError::new(
                        ParseErrorType::UnexpectedValue,
                        line_number,
                        char_number,
                    ));
                }
            };

            const CONSUME_CHARS: [char; 6] = ['[', ']', '{', '}', ',', ':'];

            if CONSUME_CHARS.contains(&char) || token_type == TokenType::Whitespace {
                // consume char
                chars.next().unwrap();
            }

            tokens.push(Token {
                ty: token_type,
                line: line_number + 1,
                char: char_number + 1,
            });
        }
    }

    Ok(tokens)
}
