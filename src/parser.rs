use crate::{
    JsonValue,
    lexer::{Token, TokenType},
};
use std::{collections::HashMap, iter::Peekable, vec::IntoIter};

#[derive(Debug)]
pub struct SyntaxError {
    ty: SyntaxErrorType,
    line: usize,
    char: usize,
}

impl SyntaxError {
    fn new(ty: SyntaxErrorType, line: usize, char: usize) -> Self {
        SyntaxError { ty, line, char }
    }
}

#[derive(Debug)]
enum SyntaxErrorType {
    UnexpectedEnd,
    UnexpectedToken,
}

#[derive(Clone)]
pub struct Tokens {
    inner: Peekable<IntoIter<Token>>,
    last_line: usize,
    last_char: usize,
}

impl Tokens {
    pub fn new(tokens: Peekable<IntoIter<Token>>) -> Self {
        Tokens {
            inner: tokens,
            last_line: 0,
            last_char: 0,
        }
    }
    fn next_expect(&mut self, func: impl FnOnce(&Token) -> bool) -> Result<Token, SyntaxError> {
        if let Some(token) = self.inner.next() {
            if func(&token) {
                return Ok(token);
            } else {
                return Err(SyntaxError {
                    ty: SyntaxErrorType::UnexpectedToken,
                    line: self.last_line,
                    char: self.last_char,
                });
            }
        }

        Err(SyntaxError {
            ty: SyntaxErrorType::UnexpectedEnd,
            line: self.last_line,
            char: self.last_char,
        })
    }
    pub fn next(&mut self) -> Option<Token> {
        let token = self.inner.next();

        if let Some(token) = token {
            self.last_line = token.line;
            self.last_char = token.char;
            return Some(token);
        }

        None
    }
    fn next_if(&mut self, func: impl FnOnce(&Token) -> bool) -> Option<Token> {
        if let Some(token) = self.inner.next_if(func) {
            self.last_line = token.line;
            self.last_char = token.char;
            return Some(token);
        };

        None
    }
    pub fn peek(&mut self) -> Option<&Token> {
        self.inner.peek()
    }
}

pub fn parse_object(tokens: &mut Tokens) -> Result<JsonValue, SyntaxError> {
    use TokenType::*;

    let mut result = HashMap::new();

    //let _ = tokens.next_expect(|token| matches!(token.ty, CurlyBracketOpen))?;

    loop {
        parse_whitespace(tokens);

        let Some(token) = tokens.peek() else { break };
        if token.ty == CurlyBracketClose {
            break;
        }

        // parse key and value
        let ident = tokens.next_expect(|token| matches!(token.ty, String(_)))?;
        let String(ident) = ident.ty else {
            unreachable!()
        };

        parse_whitespace(tokens);
        let _ = tokens.next_expect(|token| matches!(token.ty, Colon))?;

        let value = parse_value(tokens)?;
        result.insert(ident, value);

        // check for next
        if tokens.next_if(|token| matches!(token.ty, Comma)).is_none() {
            break;
        }
    }

    let _ = tokens.next_expect(|token| matches!(token.ty, CurlyBracketClose))?;

    Ok(JsonValue::Object(result))
}

pub fn parse_array(tokens: &mut Tokens) -> Result<JsonValue, SyntaxError> {
    use TokenType::*;
    let mut result = Vec::new();

    //let _ = tokens.next_expect(|token| matches!(token.ty, SquareBracketOpen))?;

    parse_whitespace(tokens);

    loop {
        let Some(token) = tokens.peek() else { break };
        if token.ty == SquareBracketClose {
            break;
        }

        let value = parse_value(tokens)?;
        result.push(value);

        // check for next
        if tokens.next_if(|token| matches!(token.ty, Comma)).is_none() {
            break;
        }
    }

    let _ = tokens.next_expect(|token| matches!(token.ty, SquareBracketClose))?;

    Ok(JsonValue::Array(result))
}

fn parse_value(tokens: &mut Tokens) -> Result<JsonValue, SyntaxError> {
    use TokenType::*;

    parse_whitespace(tokens);

    let Some(token) = tokens.next() else {
        return Err(SyntaxError::new(
            SyntaxErrorType::UnexpectedEnd,
            tokens.last_line,
            tokens.last_char,
        ));
    };

    let result = match token.ty {
        String(content) => JsonValue::String(content),
        Number(number) => JsonValue::Number(number),
        CurlyBracketOpen => parse_object(tokens)?,
        SquareBracketOpen => parse_array(tokens)?,
        Boolean(bool) => JsonValue::Boolean(bool),
        Null => JsonValue::Null,
        _ => {
            return Err(SyntaxError::new(
                SyntaxErrorType::UnexpectedToken,
                tokens.last_line,
                tokens.last_char,
            ));
        }
    };

    parse_whitespace(tokens);

    Ok(result)
}
pub fn parse_whitespace(tokens: &mut Tokens) {
    while let Some(token) = tokens.peek() {
        if matches!(token.ty, TokenType::Whitespace) {
            tokens.next();
        } else {
            break;
        }
    }
}
