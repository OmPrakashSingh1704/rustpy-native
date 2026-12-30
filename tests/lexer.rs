use rustpy_native::lexer::tokenize;

fn tokens(source: &str) -> String {
    tokenize(source).unwrap().iter().map(|t| t.kind.to_string()).collect::<Vec<_>>().join(" ")
}

fn error(source: &str) -> String {
    let e = tokenize(source).unwrap_err();
    format!("{}:{} {}", e.pos.line, e.pos.col, e.message)
}

#[test]
fn assignment() {
    assert_eq!(tokens("x = 10 + 20\n"), r#"IDENTIFIER("x") EQUAL INTEGER(10) PLUS INTEGER(20) NEWLINE EOF"#);
}

#[test]
fn for_loop() {
    assert_eq!(
        tokens("for i in range(5):\n    print(i)\n"),
        "FOR IDENTIFIER(\"i\") IN IDENTIFIER(\"range\") LEFT_PAREN INTEGER(5) RIGHT_PAREN COLON NEWLINE \
         INDENT IDENTIFIER(\"print\") LEFT_PAREN IDENTIFIER(\"i\") RIGHT_PAREN NEWLINE DEDENT EOF"
    );
}

#[test]
fn several_dedents_and_no_final_newline() {
    assert_eq!(
        tokens("if 1:\n  if 2:\n    pass\npass"),
        "IF INTEGER(1) COLON NEWLINE INDENT IF INTEGER(2) COLON NEWLINE INDENT PASS NEWLINE \
         DEDENT DEDENT PASS NEWLINE EOF"
    );
    assert_eq!(tokens("if 1:\n  pass"), "IF INTEGER(1) COLON NEWLINE INDENT PASS NEWLINE DEDENT EOF");
}

#[test]
fn blank_lines_and_comments_do_not_affect_indentation() {
    assert_eq!(
        tokens("if 1:\n    pass\n\n  # odd comment\n\n    pass\n   \n"),
        "IF INTEGER(1) COLON NEWLINE INDENT PASS NEWLINE PASS NEWLINE DEDENT EOF"
    );
    assert_eq!(tokens(""), "EOF");
    assert_eq!(tokens("# only a comment"), "EOF");
}

#[test]
fn brackets_join_lines() {
    assert_eq!(tokens("(1 +\n      2)\n"), "LEFT_PAREN INTEGER(1) PLUS INTEGER(2) RIGHT_PAREN NEWLINE EOF");
}

#[test]
fn windows_line_endings() {
    assert_eq!(tokens("if 1:\r\n  pass\r\n"), tokens("if 1:\n  pass\n"));
}

#[test]
fn numbers() {
    assert_eq!(tokens("1_000 0xFF 0b101 1.5 .5 1. 1e3 2E-2"),
        "INTEGER(1000) INTEGER(255) INTEGER(5) FLOAT(1.5) FLOAT(0.5) FLOAT(1.0) FLOAT(1000.0) FLOAT(0.02) NEWLINE EOF");
}

#[test]
fn longest_operator_wins() {
    assert_eq!(tokens("a **= b ** c // d"),
        r#"IDENTIFIER("a") DOUBLE_STAR_EQUAL IDENTIFIER("b") DOUBLE_STAR IDENTIFIER("c") DOUBLE_SLASH IDENTIFIER("d") NEWLINE EOF"#);
}

#[test]
fn bitwise_operators_and_walrus() {
    assert_eq!(tokens("a &= b | c ^ ~d << 1 >> 2"),
        r#"IDENTIFIER("a") AMPERSAND_EQUAL IDENTIFIER("b") PIPE IDENTIFIER("c") CARET TILDE IDENTIFIER("d") LEFT_SHIFT INTEGER(1) RIGHT_SHIFT INTEGER(2) NEWLINE EOF"#);
    assert_eq!(tokens("(a := 1) <<= 2"),
        r#"LEFT_PAREN IDENTIFIER("a") COLON_EQUAL INTEGER(1) RIGHT_PAREN LEFT_SHIFT_EQUAL INTEGER(2) NEWLINE EOF"#);
}

#[test]
fn fstrings() {
    assert_eq!(tokens("f'a{{{x!r:>{w}}b'"),
        "FSTRING_START FSTRING_TEXT(\"a{\") FSTRING_EXPR_START IDENTIFIER(\"x\") FSTRING_CONVERSION('r') FSTRING_SPEC \
         FSTRING_TEXT(\">\") FSTRING_EXPR_START IDENTIFIER(\"w\") FSTRING_EXPR_END FSTRING_EXPR_END \
         FSTRING_TEXT(\"b\") FSTRING_END NEWLINE EOF");
    // The same quotes can be used inside, and == is not a debug '='.
    assert_eq!(tokens("f'{x == ''}{y = }'"),
        "FSTRING_START FSTRING_EXPR_START IDENTIFIER(\"x\") EQUAL_EQUAL STRING(\"\") FSTRING_EXPR_END \
         FSTRING_EXPR_START IDENTIFIER(\"y\") FSTRING_DEBUG(\"y = \") FSTRING_EXPR_END FSTRING_END NEWLINE EOF");
    assert_eq!(error("f'{1'\n"), "1:5 unterminated string");
    assert_eq!(error("f'abc\n"), "1:1 unterminated f-string");
    assert_eq!(error("f'}'\n"), "1:3 a single '}' is not allowed in an f-string; write '}}'");
    assert_eq!(error("f'{x!z}'\n"), "1:5 expected 'r', 's' or 'a' after '!'");
    assert!(error(&"f'{".repeat(100_000)).contains("nested too deeply"));
    assert!(error(&format!("f'{}", "{x:".repeat(100_000))).contains("nested too deeply"));
}

#[test]
fn errors() {
    assert_eq!(error("if 1:\n    pass\n  pass\n"), "3:3 unindent does not match any outer indentation level");
    assert_eq!(error("if 1:\n        pass\n\tpass\n"), "3:2 inconsistent use of tabs and spaces in indentation");
    assert_eq!(error("x = 'abc\n"), "1:5 unterminated string");
    assert_eq!(error("x = (1\n"), "1:5 '(' was never closed");
    assert_eq!(error("x = 1)\n"), "1:6 closing bracket does not match");
    assert_eq!(error("x = 12abc\n"), "1:5 invalid number");
    assert_eq!(error("x = 1__0\n"), "1:5 invalid number");
    assert_eq!(error("x = 010\n"), "1:5 leading zeros in decimal integers are not permitted");
    assert_eq!(error("x = 9223372036854775808\n"),
        "1:5 integer does not fit in 64 bits (big integers are not supported yet)");
    assert_eq!(error("x = $\n"), "1:5 unexpected character '$'");
}
