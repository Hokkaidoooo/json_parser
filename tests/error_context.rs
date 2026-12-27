use json_parser::{Json, Pos};
use std::str::FromStr;

#[test]
fn scanner_errors_keep_their_own_lines_after_input_is_dropped() {
    let errors = {
        let input = String::from("[\r\n  @,\r\n  ?\r\n]");
        Json::from_str(&input).unwrap_err()
    };
    assert_eq!(errors.len(), 2);
    assert_eq!(errors[0].pos, Pos { line: 2, col: 3 });
    assert_eq!(&*errors[0].source_line, "  @,");
    assert_eq!(&*errors[1].source_line, "  ?");
    assert_eq!(errors[1].to_string(), "Unexpected token. at 3:3\n  ?\n  ^");
}

#[test]
fn parser_error_points_at_the_unexpected_token() {
    let errors = Json::from_str("[\n  \"café\" 42\n]").unwrap_err();
    assert_eq!(&*errors[0].source_line, "  \"café\" 42");
    assert_eq!(errors[0].pos, Pos { line: 2, col: 10 });
    assert!(errors[0].to_string().ends_with("\n         ^"));
}

#[test]
fn eof_has_a_position_even_on_an_empty_line() {
    for (input, line) in [("", 1), ("[1,\n", 2)] {
        let errors = Json::from_str(input).unwrap_err();
        assert_eq!(errors[0].pos, Pos { line, col: 1 });
        assert_eq!(&*errors[0].source_line, "");
        assert!(errors[0].to_string().ends_with("\n\n^"));
    }
}

#[test]
fn unterminated_string_keeps_the_opening_quote_and_indentation() {
    let errors = Json::from_str("[\n\t\"\n]").unwrap_err();
    assert_eq!(errors[0].pos, Pos { line: 2, col: 2 });
    assert!(errors[0].to_string().ends_with("\n\t\"\n\t^"));
}

#[test]
fn invalid_object_member_is_reported_at_the_value() {
    let errors = Json::from_str("{\n  \"key\" 12\n}").unwrap_err();
    assert!(errors[0].message.contains("expected ':'"));
    assert_eq!(errors[0].pos, Pos { line: 2, col: 9 });
    assert_eq!(&*errors[0].source_line, "  \"key\" 12");
}
