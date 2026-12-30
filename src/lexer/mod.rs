//! Converts source text into tokens, including INDENT and DEDENT.

pub mod token;

use crate::error::{err, Pos, Result, LINE_BITS};
use token::{Token, TokenKind};

const UNSUPPORTED_KEYWORDS: &[&str] = &[
];

/// Width of a line's indentation, measured twice so that a file whose block
/// structure depends on the tab size can be rejected, as CPython does.
#[derive(Clone, Copy, PartialEq)]
struct Indent {
    /// Tabs advance to the next multiple of 8.
    wide: u32,
    /// Tabs count as one column.
    narrow: u32,
}

pub fn tokenize(source: &str) -> Result<Vec<Token>> {
    tokenize_file(source, 0)
}

/// Like [`tokenize`], for the file with a certain number.
pub fn tokenize_file(source: &str, file: u32) -> Result<Vec<Token>> {
    let source = source.strip_prefix('\u{feff}').unwrap_or(source);
    let mut lexer = Lexer {
        chars: source.replace("\r\n", "\n").chars().collect(),
        index: 0,
        pos: Pos { line: file << LINE_BITS | 1, col: 1 },
        indents: vec![Indent { wide: 0, narrow: 0 }],
        brackets: Vec::new(),
        fstring_depth: 0,
        tokens: Vec::new(),
    };
    lexer.run()?;
    Ok(lexer.tokens)
}

/// Converts the digits of a number.
fn hexadecimal(text: &str, radix: u32) -> String {
    // Starts with the lowest one.
    let mut parts: Vec<u32> = Vec::new();
    for c in text.chars() {
        let mut carry = c.to_digit(radix).expect("only digits") as u64;
        for part in &mut parts {
            carry += *part as u64 * radix as u64;
            *part = carry as u32;
            carry >>= 32;
        }
        if carry > 0 {
            parts.push(carry as u32);
        }
    }
    let text: String = parts.iter().rev().map(|part| format!("{part:08x}")).collect();
    text.trim_start_matches('0').to_string()
}

/// How text represents a byte. The runtime explains the rule at `byte_char`.
fn byte_char(byte: char) -> char {
    let byte = byte as u32 & 255;
    let special = byte >= 0x80 || (0x1C..0x20).contains(&byte);
    char::from_u32(if special { 0xF700 + byte } else { byte }).expect("these are characters")
}

/// Limits recursion.
const MAX_FSTRING_DEPTH: usize = 30;

struct Lexer {
    chars: Vec<char>,
    index: usize,
    pos: Pos,
    indents: Vec<Indent>,
    /// Open brackets: newlines and indentation are ignored inside them.
    brackets: Vec<(char, Pos)>,
    /// How many expressions inside f-strings are open.
    fstring_depth: usize,
    tokens: Vec<Token>,
}

impl Lexer {
    fn peek(&self, ahead: usize) -> Option<char> {
        self.chars.get(self.index + ahead).copied()
    }

    fn advance(&mut self) -> Option<char> {
        let c = self.peek(0)?;
        self.index += 1;
        if c == '\n' {
            self.pos = Pos { line: self.pos.line + 1, col: 1 };
        } else {
            self.pos.col += 1;
        }
        Some(c)
    }

    fn push(&mut self, kind: TokenKind, pos: Pos) {
        self.tokens.push(Token { kind, pos });
    }

    fn run(&mut self) -> Result<()> {
        let mut line_start = true;
        loop {
            if line_start {
                self.indentation()?;
                line_start = false;
            }
            let Some(c) = self.peek(0) else { break };
            self.token(c, &mut line_start)?;
        }
        if let Some(&(open, pos)) = self.brackets.last() {
            return err(pos, format!("'{open}' was never closed"));
        }
        // The last line may lack a line break.
        let ends_line = |t: &Token| matches!(t.kind, TokenKind::Newline | TokenKind::Dedent);
        if self.tokens.last().is_some_and(|t| !ends_line(t)) {
            self.push(TokenKind::Newline, self.pos);
        }
        for _ in 1..self.indents.len() {
            self.push(TokenKind::Dedent, self.pos);
        }
        self.push(TokenKind::Eof, self.pos);
        Ok(())
    }

    /// Reads one token, or skips a space or comment, starting with `c`.
    fn token(&mut self, c: char, line_start: &mut bool) -> Result<()> {
        let pos = self.pos;
        match c {
            ' ' | '\t' | '\x0c' => {
                self.advance();
            }
            '#' => self.skip_comment(),
            '\n' => {
                self.advance();
                if self.brackets.is_empty() {
                    self.push(TokenKind::Newline, pos);
                    *line_start = true;
                }
            }
            '\\' => {
                self.advance();
                if self.advance() != Some('\n') {
                    return err(pos, "unexpected character after line continuation");
                }
            }
            '0'..='9' => self.number()?,
            '.' if self.peek(1).is_some_and(|c| c.is_ascii_digit()) => self.number()?,
            '"' | '\'' => self.string(false, false)?,
            c if c.is_alphabetic() || c == '_' => self.word()?,
            _ => self.operator()?,
        }
        Ok(())
    }

    fn skip_comment(&mut self) {
        while self.peek(0).is_some_and(|c| c != '\n') {
            self.advance();
        }
    }

    /// Skips blank lines, then compares the next line's indentation with the
    /// stack and emits INDENT or DEDENT tokens.
    fn indentation(&mut self) -> Result<()> {
        let indent = loop {
            let mut indent = Indent { wide: 0, narrow: 0 };
            while let Some(c @ (' ' | '\t' | '\x0c')) = self.peek(0) {
                match c {
                    ' ' => {
                        indent.wide += 1;
                        indent.narrow += 1;
                    }
                    '\t' => {
                        indent.wide = (indent.wide / 8 + 1) * 8;
                        indent.narrow += 1;
                    }
                    _ => indent = Indent { wide: 0, narrow: 0 },
                }
                self.advance();
            }
            if self.peek(0) == Some('#') {
                self.skip_comment();
            }
            match self.peek(0) {
                Some('\n') => {
                    self.advance();
                }
                None => return Ok(()),
                Some(_) => break indent,
            }
        };

        let pos = self.pos;
        let top = *self.indents.last().unwrap();
        if indent.wide.cmp(&top.wide) != indent.narrow.cmp(&top.narrow) {
            return err(pos, "inconsistent use of tabs and spaces in indentation");
        }
        if indent.wide > top.wide {
            self.indents.push(indent);
            self.push(TokenKind::Indent, pos);
            return Ok(());
        }
        while indent.wide < self.indents.last().unwrap().wide {
            self.indents.pop();
            self.push(TokenKind::Dedent, pos);
        }
        let top = *self.indents.last().unwrap();
        if indent.wide != top.wide {
            return err(pos, "unindent does not match any outer indentation level");
        }
        if indent != top {
            return err(pos, "inconsistent use of tabs and spaces in indentation");
        }
        Ok(())
    }

    fn word(&mut self) -> Result<()> {
        let pos = self.pos;
        let mut word = String::new();
        while let Some(c) = self.peek(0).filter(|c| c.is_alphanumeric() || *c == '_') {
            word.push(c);
            self.advance();
        }
        if matches!(self.peek(0), Some('"' | '\'')) {
            return match word.to_ascii_lowercase().as_str() {
                "r" => self.string(true, false),
                "u" => self.string(false, false),
                "f" => self.fstring(false, pos),
                "fr" | "rf" => self.fstring(true, pos),
                "b" => self.string(false, true),
                "br" | "rb" => self.string(true, true),
                _ => err(pos, format!("unexpected string prefix '{word}'")),
            };
        }
        let kind = match TokenKind::from_text(&word) {
            Some(keyword) => keyword,
            None if UNSUPPORTED_KEYWORDS.contains(&word.as_str()) => TokenKind::Unsupported(word),
            None => TokenKind::Identifier(word),
        };
        self.push(kind, pos);
        Ok(())
    }

    /// Consumes digits with single underscores between them.
    fn digits(&mut self, radix: u32, out: &mut String) -> Result<()> {
        while let Some(c) = self.peek(0) {
            if c.is_digit(radix) {
                out.push(c);
            } else if !(c == '_' && self.peek(1).is_some_and(|c| c.is_digit(radix))) {
                break;
            }
            self.advance();
        }
        Ok(())
    }

    fn number(&mut self) -> Result<()> {
        let pos = self.pos;
        let mut text = String::new();
        let mut is_float = false;
        let mut radix = 10;
        if self.peek(0) == Some('0') {
            radix = match self.peek(1) {
                Some('x' | 'X') => 16,
                Some('o' | 'O') => 8,
                Some('b' | 'B') => 2,
                _ => 10,
            };
        }
        if radix != 10 {
            self.advance();
            self.advance();
            if self.peek(0) == Some('_') {
                self.advance();
            }
            self.digits(radix, &mut text)?;
            if text.is_empty() {
                return err(pos, "invalid number");
            }
        } else {
            self.digits(10, &mut text)?;
            if self.peek(0) == Some('.') {
                is_float = true;
                text.push('.');
                self.advance();
                if self.peek(0).is_some_and(|c| c.is_ascii_digit()) {
                    self.digits(10, &mut text)?;
                }
            }
            if matches!(self.peek(0), Some('e' | 'E')) {
                let sign = matches!(self.peek(1), Some('+' | '-'));
                if self.peek(1 + sign as usize).is_some_and(|c| c.is_ascii_digit()) {
                    is_float = true;
                    text.push('e');
                    self.advance();
                    if sign {
                        text.push(self.advance().unwrap());
                    }
                    self.digits(10, &mut text)?;
                }
            }
        }
        if radix == 10 && matches!(self.peek(0), Some('j' | 'J')) && !self.peek(1).is_some_and(|c| c.is_alphanumeric() || c == '_') {
            self.advance();
            let Ok(value) = text.parse() else { return err(pos, "invalid number") };
            self.push(TokenKind::Imaginary(value), pos);
            return Ok(());
        }
        if self.peek(0).is_some_and(|c| c.is_alphanumeric() || c == '_') {
            return err(pos, "invalid number");
        }
        if is_float {
            // Rust accepts every form built above, including "1." and ".5".
            let Ok(value) = text.parse() else { return err(pos, "invalid number") };
            self.push(TokenKind::Float(value), pos);
            return Ok(());
        }
        if radix == 10 && text.starts_with('0') && text.contains(|c| c != '0') {
            return err(pos, "leading zeros in decimal integers are not permitted");
        }
        match i64::from_str_radix(&text, radix) {
            Ok(value) => self.push(TokenKind::Integer(value), pos),
            Err(_) => {
                if radix == 10 && text.len() > 4300 {
                    let count = text.len();
                    return err(pos, format!("Exceeds the limit (4300 digits) for integer string conversion: value has {count} digits; use hexadecimal for huge integer literals"));
                }
                self.push(TokenKind::BigInteger(hexadecimal(&text, radix)), pos);
            }
        }
        Ok(())
    }

    fn string(&mut self, raw: bool, bytes: bool) -> Result<()> {
        let pos = self.pos;
        let quote = self.advance().unwrap();
        let triple = self.peek(0) == Some(quote) && self.peek(1) == Some(quote);
        if triple {
            self.advance();
            self.advance();
        }
        let mut text = String::new();
        loop {
            let at = self.pos;
            match self.advance() {
                None => return err(pos, "unterminated string"),
                Some('\n') if !triple => return err(pos, "unterminated string"),
                Some(c) if c == quote => {
                    if !triple {
                        break;
                    }
                    if self.peek(0) == Some(quote) && self.peek(1) == Some(quote) {
                        self.advance();
                        self.advance();
                        break;
                    }
                    text.push(c);
                }
                Some('\\') if raw => {
                    text.push('\\');
                    if let Some(c) = self.advance() {
                        text.push(c);
                    }
                }
                Some('\\') if bytes && matches!(self.peek(0), Some('u' | 'U' | 'N')) => text.push('\\'),
                Some('\\') => self.escape(at, &mut text)?,
                Some(c) if bytes && !c.is_ascii() => return err(at, "bytes can only contain ASCII literal characters"),
                Some(c) => text.push(c),
            }
        }
        if bytes {
            text = text.chars().map(byte_char).collect();
            self.push(TokenKind::Bytes(text), pos);
            return Ok(());
        }
        self.push(TokenKind::Str(text), pos);
        Ok(())
    }

    fn fstring(&mut self, raw: bool, pos: Pos) -> Result<()> {
        let quote = self.advance().unwrap();
        let triple = self.peek(0) == Some(quote) && self.peek(1) == Some(quote);
        if triple {
            self.advance();
            self.advance();
        }
        self.push(TokenKind::FStringStart, pos);
        self.fstring_parts(raw, quote, triple, false, pos)?;
        self.push(TokenKind::FStringEnd, self.pos);
        Ok(())
    }

    /// Reads text and expressions: up to and including the closing quotes, or
    /// in a format spec, up to the closing brace.
    fn fstring_parts(&mut self, raw: bool, quote: char, triple: bool, in_spec: bool, start: Pos) -> Result<()> {
        let mut text = String::new();
        let mut text_pos = self.pos;
        loop {
            let at = self.pos;
            let Some(c) = self.peek(0) else { return err(start, "unterminated f-string") };
            let next = self.peek(1);
            let closes = c == quote && (!triple || (next == Some(quote) && self.peek(2) == Some(quote)));
            let ends = if in_spec { c == '}' } else { closes };
            if ends || (c == '{' && (in_spec || next != Some('{'))) {
                if !text.is_empty() {
                    self.push(TokenKind::FStringText(std::mem::take(&mut text)), text_pos);
                }
                if !ends {
                    self.fstring_expression(raw, quote, triple, start)?;
                    text_pos = self.pos;
                    continue;
                }
                if !in_spec {
                    for _ in 0..if triple { 3 } else { 1 } {
                        self.advance();
                    }
                }
                return Ok(());
            }
            match c {
                _ if closes => return err(at, "expected '}' in f-string"),
                '\n' if !triple => return err(start, "unterminated f-string"),
                '{' | '}' if next == Some(c) => {
                    self.advance();
                    text.push(c);
                }
                '}' => return err(at, "a single '}' is not allowed in an f-string; write '}}'"),
                // Does not affect a brace that follows.
                '\\' if matches!(next, Some('{' | '}')) => text.push(c),
                '\\' if raw => {
                    text.push(c);
                    if next == Some(quote) {
                        self.advance();
                        text.push(quote);
                    }
                }
                '\\' => {
                    self.advance();
                    self.escape(at, &mut text)?;
                    continue;
                }
                _ => text.push(c),
            }
            self.advance();
        }
    }

    /// Reads `{expression}` with its optional parts.
    fn fstring_expression(&mut self, raw: bool, quote: char, triple: bool, start: Pos) -> Result<()> {
        let pos = self.pos;
        // Expressions in f-strings and their formats can contain f-strings.
        if self.fstring_depth == MAX_FSTRING_DEPTH {
            return err(pos, "f-strings are nested too deeply");
        }
        self.fstring_depth += 1;
        self.advance();
        self.push(TokenKind::FStringExprStart, pos);
        // The bracket makes line breaks insignificant.
        self.brackets.push(('{', pos));
        let (depth, first) = (self.brackets.len(), self.index);
        loop {
            let Some(c) = self.peek(0) else { return err(start, "unterminated f-string") };
            if self.brackets.len() == depth {
                let next = self.peek(1);
                if c == '}' || c == ':' || (c == '!' && next != Some('=')) {
                    break;
                }
                if c == '=' && next != Some('=') {
                    let at = self.pos;
                    self.advance();
                    while self.peek(0) == Some(' ') {
                        self.advance();
                    }
                    let text = self.chars[first..self.index].iter().collect();
                    self.push(TokenKind::FStringDebug(text), at);
                    break;
                }
            }
            self.token(c, &mut false)?;
        }
        if self.peek(0) == Some('!') {
            let at = self.pos;
            self.advance();
            match self.advance() {
                Some(c @ ('r' | 's' | 'a')) => self.push(TokenKind::FStringConversion(c), at),
                _ => return err(at, "expected 'r', 's' or 'a' after '!'"),
            }
        }
        if self.peek(0) == Some(':') {
            self.push(TokenKind::FStringSpec, self.pos);
            self.advance();
            self.fstring_parts(raw, quote, triple, true, start)?;
        }
        if self.peek(0) != Some('}') {
            return err(self.pos, "expected '}' in f-string");
        }
        self.push(TokenKind::FStringExprEnd, self.pos);
        self.advance();
        self.brackets.pop();
        self.fstring_depth -= 1;
        Ok(())
    }

    /// Handles the part of an escape sequence after the backslash.
    fn escape(&mut self, at: Pos, text: &mut String) -> Result<()> {
        let Some(c) = self.advance() else { return err(at, "unterminated string") };
        let hex_digits = match c {
            '\n' => return Ok(()),
            'n' => return Ok(text.push('\n')),
            't' => return Ok(text.push('\t')),
            'r' => return Ok(text.push('\r')),
            'a' => return Ok(text.push('\x07')),
            'b' => return Ok(text.push('\x08')),
            'f' => return Ok(text.push('\x0c')),
            'v' => return Ok(text.push('\x0b')),
            '\\' | '\'' | '"' => return Ok(text.push(c)),
            '0'..='7' => {
                let mut value = c.to_digit(8).unwrap();
                for _ in 0..2 {
                    let Some(d) = self.peek(0).and_then(|c| c.to_digit(8)) else { break };
                    value = value * 8 + d;
                    self.advance();
                }
                return Ok(text.push(char::from_u32(value).unwrap()));
            }
            'x' => 2,
            'u' => 4,
            'U' => 8,
            'N' => return err(at, "\\N{...} escapes are not supported yet"),
            // Python keeps unknown escapes as they are.
            _ => {
                text.push('\\');
                text.push(c);
                return Ok(());
            }
        };
        let mut value = 0u32;
        for _ in 0..hex_digits {
            let Some(d) = self.peek(0).and_then(|c| c.to_digit(16)) else {
                return err(at, format!("\\{c} needs {hex_digits} hexadecimal digits"));
            };
            value = value.wrapping_shl(4) | d;
            self.advance();
        }
        match char::from_u32(value) {
            Some(c) => text.push(c),
            None => return err(at, "escape is not a valid Unicode character"),
        }
        Ok(())
    }

    fn operator(&mut self) -> Result<()> {
        let pos = self.pos;
        // Longest match first: `**=` before `**` before `*`.
        for len in (1..=3).rev() {
            let Some(chars) = self.chars.get(self.index..self.index + len) else { continue };
            let Some(kind) = TokenKind::from_text(&chars.iter().collect::<String>()) else { continue };
            for _ in 0..len {
                self.advance();
            }
            match kind {
                TokenKind::LeftParen => self.brackets.push(('(', pos)),
                TokenKind::LeftBracket => self.brackets.push(('[', pos)),
                TokenKind::LeftBrace => self.brackets.push(('{', pos)),
                TokenKind::RightParen => self.close('(', pos)?,
                TokenKind::RightBracket => self.close('[', pos)?,
                TokenKind::RightBrace => self.close('{', pos)?,
                _ => {}
            }
            self.push(kind, pos);
            return Ok(());
        }
        let c = self.peek(0).unwrap();
        err(pos, format!("unexpected character '{c}'"))
    }

    fn close(&mut self, open: char, pos: Pos) -> Result<()> {
        match self.brackets.pop() {
            Some((c, _)) if c == open => Ok(()),
            _ => err(pos, "closing bracket does not match"),
        }
    }
}
