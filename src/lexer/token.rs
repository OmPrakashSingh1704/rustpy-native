use crate::error::Pos;
use std::fmt;

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub pos: Pos,
}

/// Declares the payload-free tokens once: variant, printed name, source text.
macro_rules! tokens {
    ($($variant:ident $name:literal $text:literal),* $(,)?) => {
        #[derive(Debug, Clone, PartialEq)]
        pub enum TokenKind {
            Identifier(String),
            Integer(i64),
            /// One that does not fit in 64 bits, as hexadecimal digits.
            BigInteger(String),
            Float(f64),
            /// `2j`
            Imaginary(f64),
            Str(String),
            /// See `lexer::byte_char`.
            Bytes(String),
            /// An f-string is a start token, then text and expressions, then an
            /// end token. The tokens of an expression are followed by the
            /// optional debug, conversion and spec parts; the spec consists of
            /// text and expressions again.
            FStringStart,
            FStringText(String),
            FStringExprStart,
            /// `x=` as in `f"{x=}"`, with the source text up to there.
            FStringDebug(String),
            FStringConversion(char),
            FStringSpec,
            FStringExprEnd,
            FStringEnd,
            /// A Python keyword this compiler does not support yet.
            Unsupported(String),
            Newline,
            Indent,
            Dedent,
            Eof,
            $($variant),*
        }

        impl TokenKind {
            /// Looks up a keyword or operator by its exact source text.
            pub fn from_text(text: &str) -> Option<TokenKind> {
                match text {
                    $($text => Some(TokenKind::$variant),)*
                    _ => None,
                }
            }

            /// How the token is named in error messages.
            pub fn describe(&self) -> String {
                match self {
                    TokenKind::Identifier(s) => format!("'{s}'"),
                    TokenKind::Integer(n) => format!("'{n}'"),
                    TokenKind::BigInteger(_) => "a number".into(),
                    TokenKind::Float(n) => format!("'{n:?}'"),
                    TokenKind::Imaginary(n) => format!("'{n:?}j'"),
                    TokenKind::Str(_) | TokenKind::FStringStart => "a string".into(),
                    TokenKind::Bytes(_) => "bytes".into(),
                    TokenKind::FStringText(_) | TokenKind::FStringExprStart => "f-string text".into(),
                    TokenKind::FStringDebug(_) => "'='".into(),
                    TokenKind::FStringConversion(c) => format!("'!{c}'"),
                    TokenKind::FStringSpec => "':'".into(),
                    TokenKind::FStringExprEnd => "'}'".into(),
                    TokenKind::FStringEnd => "end of f-string".into(),
                    TokenKind::Unsupported(s) => format!("'{s}'"),
                    TokenKind::Newline => "end of line".into(),
                    TokenKind::Indent => "an indented block".into(),
                    TokenKind::Dedent => "end of block".into(),
                    TokenKind::Eof => "end of file".into(),
                    $(TokenKind::$variant => format!("'{}'", $text),)*
                }
            }
        }

        impl fmt::Display for TokenKind {
            fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
                match self {
                    TokenKind::Identifier(s) => write!(f, "IDENTIFIER({s:?})"),
                    TokenKind::Integer(n) => write!(f, "INTEGER({n})"),
                    TokenKind::BigInteger(s) => write!(f, "INTEGER(0x{s})"),
                    TokenKind::Float(n) => write!(f, "FLOAT({n:?})"),
                    TokenKind::Imaginary(n) => write!(f, "IMAGINARY({n:?})"),
                    TokenKind::Str(s) => write!(f, "STRING({s:?})"),
                    TokenKind::Bytes(s) => write!(f, "BYTES({s:?})"),
                    TokenKind::FStringStart => f.write_str("FSTRING_START"),
                    TokenKind::FStringText(s) => write!(f, "FSTRING_TEXT({s:?})"),
                    TokenKind::FStringExprStart => f.write_str("FSTRING_EXPR_START"),
                    TokenKind::FStringDebug(s) => write!(f, "FSTRING_DEBUG({s:?})"),
                    TokenKind::FStringConversion(c) => write!(f, "FSTRING_CONVERSION({c:?})"),
                    TokenKind::FStringSpec => f.write_str("FSTRING_SPEC"),
                    TokenKind::FStringExprEnd => f.write_str("FSTRING_EXPR_END"),
                    TokenKind::FStringEnd => f.write_str("FSTRING_END"),
                    TokenKind::Unsupported(s) => write!(f, "UNSUPPORTED({s:?})"),
                    TokenKind::Newline => f.write_str("NEWLINE"),
                    TokenKind::Indent => f.write_str("INDENT"),
                    TokenKind::Dedent => f.write_str("DEDENT"),
                    TokenKind::Eof => f.write_str("EOF"),
                    $(TokenKind::$variant => f.write_str($name),)*
                }
            }
        }
    };
}

tokens! {
    And "AND" "and",
    As "AS" "as",
    Assert "ASSERT" "assert",
    Async "ASYNC" "async",
    Await "AWAIT" "await",
    Break "BREAK" "break",
    Class "CLASS" "class",
    Continue "CONTINUE" "continue",
    Def "DEF" "def",
    Del "DEL" "del",
    Elif "ELIF" "elif",
    Else "ELSE" "else",
    Except "EXCEPT" "except",
    False "FALSE" "False",
    Finally "FINALLY" "finally",
    For "FOR" "for",
    From "FROM" "from",
    Global "GLOBAL" "global",
    If "IF" "if",
    Import "IMPORT" "import",
    In "IN" "in",
    Is "IS" "is",
    Lambda "LAMBDA" "lambda",
    None "NONE" "None",
    Nonlocal "NONLOCAL" "nonlocal",
    Not "NOT" "not",
    Or "OR" "or",
    Pass "PASS" "pass",
    Raise "RAISE" "raise",
    Return "RETURN" "return",
    True "TRUE" "True",
    Try "TRY" "try",
    While "WHILE" "while",
    With "WITH" "with",
    Yield "YIELD" "yield",
    Plus "PLUS" "+",
    Minus "MINUS" "-",
    Star "STAR" "*",
    DoubleStar "DOUBLE_STAR" "**",
    Slash "SLASH" "/",
    DoubleSlash "DOUBLE_SLASH" "//",
    Percent "PERCENT" "%",
    Ampersand "AMPERSAND" "&",
    Pipe "PIPE" "|",
    Caret "CARET" "^",
    Tilde "TILDE" "~",
    LeftShift "LEFT_SHIFT" "<<",
    RightShift "RIGHT_SHIFT" ">>",
    Equal "EQUAL" "=",
    ColonEqual "COLON_EQUAL" ":=",
    PlusEqual "PLUS_EQUAL" "+=",
    MinusEqual "MINUS_EQUAL" "-=",
    StarEqual "STAR_EQUAL" "*=",
    DoubleStarEqual "DOUBLE_STAR_EQUAL" "**=",
    AtEqual "AT_EQUAL" "@=",
    SlashEqual "SLASH_EQUAL" "/=",
    DoubleSlashEqual "DOUBLE_SLASH_EQUAL" "//=",
    PercentEqual "PERCENT_EQUAL" "%=",
    AmpersandEqual "AMPERSAND_EQUAL" "&=",
    PipeEqual "PIPE_EQUAL" "|=",
    CaretEqual "CARET_EQUAL" "^=",
    LeftShiftEqual "LEFT_SHIFT_EQUAL" "<<=",
    RightShiftEqual "RIGHT_SHIFT_EQUAL" ">>=",
    EqualEqual "EQUAL_EQUAL" "==",
    NotEqual "NOT_EQUAL" "!=",
    Less "LESS" "<",
    LessEqual "LESS_EQUAL" "<=",
    Greater "GREATER" ">",
    GreaterEqual "GREATER_EQUAL" ">=",
    LeftParen "LEFT_PAREN" "(",
    RightParen "RIGHT_PAREN" ")",
    LeftBracket "LEFT_BRACKET" "[",
    RightBracket "RIGHT_BRACKET" "]",
    LeftBrace "LEFT_BRACE" "{",
    RightBrace "RIGHT_BRACE" "}",
    Comma "COMMA" ",",
    Colon "COLON" ":",
    Semicolon "SEMICOLON" ";",
    Dot "DOT" ".",
    Arrow "ARROW" "->",
    At "AT" "@",
}
