use std::string::String;

use crate::Token::*;
use crate::{Diagnostic, Json, Token};

pub(crate) struct Parser<'a> {
    tokens: &'a [Token<'a>],
    current: usize,
}

impl<'a> Parser<'a> {
    pub(crate) fn new(tokens: &'a [Token]) -> Self {
        Parser { tokens, current: 0 }
    }

    pub(crate) fn parse(&mut self) -> Result<Json, Diagnostic> {
        self.json()
    }

    fn json(&mut self) -> Result<Json, Diagnostic> {
        let token = self.advance();
        match token {
            LeftBrace { .. } => self.obj(),
            LeftBracket { .. } => self.arr(),
            Token::String { val, .. } => {
                let s = val.to_string();
                Ok(self.str(s))
            }
            Number { val, .. } => {
                let n = *val;
                Ok(self.num(n))
            }
            Token::Bool { val, .. } => {
                let b = *val;
                Ok(self.boolean(b))
            }
            Token::Null { .. } => Ok(self.null()),
            _ => {
                let pos = token.pos();
                Err(Diagnostic {
                    message: "Invalid Json".to_string(),
                    pos,
                })
            }
        }
    }

    fn obj(&mut self) -> Result<Json, Diagnostic> {
        let mut m: Vec<(String, Json)> = Vec::new();

        if matches!(self.peek(), RightBrace { .. }) {
            self.advance();
            return Ok(Json::Obj(m));
        }

        loop {
            m.push(self.member()?);
            if !matches!(self.peek(), Comma { .. }) {
                break;
            }
            self.advance();
        }

        if matches!(self.peek(), RightBrace { .. }) {
            self.advance();
            Ok(Json::Obj(m))
        } else {
            let pos = self.peek().pos();
            Err(Diagnostic {
                message: "Invalid token: expected '}'".to_string(),
                pos,
            })
        }
    }

    fn arr(&mut self) -> Result<Json, Diagnostic> {
        let mut elements: Vec<Json> = Vec::new();
        if matches!(self.peek(), RightBracket { .. }) {
            self.advance();
            return Ok(Json::Arr(elements));
        }

        loop {
            let e = self.json()?;
            elements.push(e);

            if !matches!(self.peek(), Comma { .. }) {
                break;
            }
            self.advance();
        }

        if matches!(self.peek(), RightBracket { .. }) {
            self.advance();
            Ok(Json::Arr(elements))
        } else {
            let pos = self.peek().pos();
            Err(Diagnostic {
                message: "Invalid token: expected ']'".to_string(),
                pos,
            })
        }
    }

    fn member(&mut self) -> Result<(String, Json), Diagnostic> {
        let key = match self.advance() {
            Token::String { val, .. } => val.to_string(),
            token => {
                return Err(Diagnostic {
                    message: "Invalid token: expected string".to_string(),
                    pos: token.pos(),
                });
            }
        };

        let val = match self.advance() {
            Colon { .. } => self.json()?,
            token => {
                return Err(Diagnostic {
                    message: "Invalid token: expected ':'".to_string(),
                    pos: token.pos(),
                });
            }
        };

        Ok((key, val))
    }

    fn str(&mut self, s: String) -> Json {
        Json::Str(s)
    }

    fn num(&mut self, n: f64) -> Json {
        Json::Num(n)
    }

    fn boolean(&mut self, b: bool) -> Json {
        Json::Bool(b)
    }

    fn null(&mut self) -> Json {
        Json::Null
    }

    fn advance(&mut self) -> &Token<'_> {
        let index = self.current;
        if !self.is_at_end() {
            self.current += 1;
        }
        &self.tokens[index]
    }

    fn is_at_end(&self) -> bool {
        matches!(*self.peek(), Token::Eof(_))
    }

    fn peek(&self) -> &Token<'_> {
        &self.tokens[self.current]
    }
}
