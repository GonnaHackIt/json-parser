use lexer::TokenType;
use std::collections::HashMap;

mod lexer;
mod parser;

#[derive(Clone, Debug)]
pub enum JsonValue {
    Number(f64),
    String(String),
    Boolean(bool),
    Array(Vec<JsonValue>),
    Object(HashMap<String, JsonValue>),
    Null,
}

#[derive(Debug)]
pub enum Error {
    ParseError(lexer::ParseError),
    SyntaxError(parser::SyntaxError),
    Empty,
}

pub fn json_parse(data: &str) -> Result<JsonValue, Error> {
    let tokens = lexer::tokenize_input(data)
        .map_err(|err| Error::ParseError(err))?
        .into_iter()
        .peekable();
    let mut tokens = parser::Tokens::new(tokens);

    parser::parse_whitespace(&mut tokens);
    match tokens.next() {
        None => Err(Error::Empty),
        Some(token) => match token.ty {
            TokenType::CurlyBracketOpen => {
                return parser::parse_object(&mut tokens).map_err(|err| Error::SyntaxError(err));
            }
            TokenType::SquareBracketOpen | _ => {
                return parser::parse_array(&mut tokens).map_err(|err| Error::SyntaxError(err));
            }
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_json_parse_files() {
        use std::fs;

        let content = fs::read_to_string("x.json").unwrap();
        assert!(json_parse(&content).is_ok());

        let content = fs::read_to_string("x1.json").unwrap();
        assert!(json_parse(&content).is_ok());

        let content = fs::read_to_string("x2.json").unwrap();
        assert!(json_parse(&content).is_ok());

        let content = fs::read_to_string("x3.json").unwrap();
        assert!(json_parse(&content).is_ok());
    }

    #[test]
    fn test_json_parse() {
        assert!(json_parse("{}").is_ok());
        assert!(json_parse("{\"a\":\"k\"}").is_ok());
        assert!(json_parse("{,}").is_err());
        assert!(json_parse("{{}").is_err());
        assert!(json_parse("{:}").is_err());
        assert!(json_parse("{,}").is_err());
        assert!(json_parse("{\"a\":{\"b\":5.5}}").is_ok());
        assert!(json_parse("{\"a\":null}").is_ok());
        assert!(json_parse("{\"a\":false}").is_ok());
        assert!(json_parse("{\"a\":true}").is_ok());
    }
}
