mod parser;
mod scanner;
mod token;

use coloring::Color;
use std::{collections::HashMap, fmt::Display, str::FromStr, sync::Arc};

use parser::Parser;
use scanner::Scanner;
use token::Token;

#[derive(Copy, Clone, Debug, PartialEq)]
pub struct Pos {
    pub line: usize,
    pub col: usize,
}

impl Display for Pos {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        f.write_fmt(format_args!("{}:{}", self.line, self.col))
    }
}

#[derive(Debug, Clone)]
pub struct Error {
    pub message: String,
    pub pos: Pos,
    /// The line containing the error, without its line ending.
    pub source_line: Arc<str>,
}

impl Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        writeln!(f, "{} at {}", self.message, self.pos)?;
        writeln!(f, "{}", self.source_line)?;
        for ch in self
            .source_line
            .chars()
            .take(self.pos.col.saturating_sub(1))
        {
            f.write_str(if ch == '\t' { "\t" } else { " " })?;
        }
        f.write_str("^")
    }
}

// The scanner and parser only need positions. Copy source lines on failure
// and share a line when several errors refer to it.
#[derive(Debug, Clone)]
struct Diagnostic {
    message: String,
    pos: Pos,
}

fn with_source(input: &str, errors: &[Diagnostic]) -> Vec<Error> {
    let lines: Vec<_> = input.lines().collect();
    let mut snippets = HashMap::<usize, Arc<str>>::new();
    errors
        .iter()
        .map(|err| {
            let line = err.pos.line;
            let source_line = snippets
                .entry(line)
                .or_insert_with(|| Arc::from(lines.get(line - 1).copied().unwrap_or("")));
            Error {
                message: err.message.clone(),
                pos: err.pos,
                source_line: Arc::clone(source_line),
            }
        })
        .collect()
}

#[derive(Debug, PartialEq)]
pub enum Json {
    Null,
    Bool(bool),
    Num(f64),
    Str(String),
    Obj(Vec<(String, Json)>),
    Arr(Vec<Json>),
}

impl FromStr for Json {
    type Err = Vec<Error>;

    fn from_str(s: &str) -> Result<Self, Vec<Error>> {
        let mut scanner = Scanner::new(s);
        let tokens = match scanner.scan_tokens() {
            Ok(tokens) => tokens,
            Err(errors) => return Err(with_source(s, errors)),
        };

        let mut parser = Parser::new(tokens);
        match parser.parse() {
            Ok(json) => Ok(json),
            Err(error) => Err(with_source(s, &[error])),
        }
    }
}

impl Display for Json {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        const TAB: &str = "    ";
        fn indent_first(level: usize, is_under_key: bool) -> String {
            TAB.repeat(if is_under_key { 0 } else { level })
        }

        fn indent_body(level: usize) -> String {
            TAB.repeat(level + 1)
        }

        fn indent_last(level: usize) -> String {
            TAB.repeat(level)
        }

        fn fmt_object(
            f: &mut std::fmt::Formatter<'_>,
            obj: &[(String, Json)],
            level: usize,
            is_under_key: bool,
        ) -> std::fmt::Result {
            let indent_first = indent_first(level, is_under_key);
            let indent_body = indent_body(level);
            let indent_last = indent_last(level);

            match obj {
                [] => f.write_fmt(format_args!("{indent_first}{{}}")),
                [h, tail @ ..] => {
                    f.write_fmt(format_args!("{indent_first}{{\n"))?;
                    let (k, v) = h;
                    f.write_fmt(format_args!("{indent_body}\"{}\": ", k.bright_green()))?;
                    fmt_level(f, v, level + 1, true)?;
                    for (k, v) in tail {
                        f.write_fmt(format_args!(",\n{indent_body}\"{}\": ", k.bright_green()))?;
                        fmt_level(f, v, level + 1, true)?;
                    }
                    f.write_fmt(format_args!("\n{indent_last}}}"))
                }
            }
        }

        fn fmt_array(
            f: &mut std::fmt::Formatter<'_>,
            arr: &[Json],
            level: usize,
            is_under_key: bool,
        ) -> std::fmt::Result {
            let indent_first = indent_first(level, is_under_key);
            let indent_last = indent_last(level);

            match arr {
                [] => f.write_fmt(format_args!("{indent_first}[]")),
                [h, tail @ ..] => {
                    f.write_fmt(format_args!("{indent_first}[\n"))?;
                    fmt_level(f, h, level + 1, false)?;
                    for e in tail {
                        f.write_str(",\n")?;
                        fmt_level(f, e, level + 1, false)?;
                    }
                    f.write_fmt(format_args!("\n{indent_last}]"))
                }
            }
        }

        fn fmt_level(
            f: &mut std::fmt::Formatter<'_>,
            json: &Json,
            level: usize,
            is_under_key: bool,
        ) -> std::fmt::Result {
            let indent_first = indent_first(level, is_under_key);

            match json {
                Json::Null => f.write_fmt(format_args!("{indent_first}{}", "null".bright_yellow())),
                Json::Bool(v) => f.write_fmt(format_args!(
                    "{indent_first}{}",
                    v.to_string().bright_cyan()
                )),
                Json::Num(v) => f.write_fmt(format_args!(
                    "{indent_first}{}",
                    v.to_string().bright_magenta()
                )),
                Json::Str(v) => f.write_fmt(format_args!("{indent_first}\"{}\"", v.bright_blue())),
                Json::Obj(m) => fmt_object(f, m, level, is_under_key),
                Json::Arr(arr) => fmt_array(f, arr, level, is_under_key),
            }
        }

        fmt_level(f, self, 0, false)
    }
}

#[cfg(test)]
mod test {
    use indoc::indoc;
    use p_test::p_test;
    use strip_ansi_escapes::strip;

    use crate::{Json, Pos};
    use std::str::FromStr;

    #[test]
    fn test_pos_display() {
        let pos = Pos { line: 5, col: 30 };

        assert_eq!("5:30", pos.to_string());
    }

    #[p_test(
        empty_obj, ("{}"),
        empty_arr, ("[]"),
        null, ("null"),
        boolean_true, ("true"),
        boolean_false, ("false"),
        number, ("100"),
        string, (r#""hello""#),

        arr_short, (indoc!(r#"
            [
                1,
                2,
                3
            ]
        "#)),
        obj_simple, (indoc!(r#"
            {
                "a": 10,
                "b": 20
            }
        "#)),
    )]
    fn test_json_display(input: &str) {
        let input = input.trim();
        let json = Json::from_str(input).unwrap();

        assert_eq!(input, String::from_utf8(strip(json.to_string())).unwrap())
    }

    #[test]
    fn test_json_err() {
        let input = indoc!(
            r#"
            {
                "a": 10,
                "b": 20,
            }
        "#
        ); // additional comma
        assert!(matches!(Json::from_str(input), Err(_)));
    }
}
