//! Compile-time errors that point at a place in the source.

/// A 1-based source position.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct Pos {
    pub line: u32,
    pub col: u32,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CompileError {
    pub pos: Pos,
    pub message: String,
}

pub type Result<T> = std::result::Result<T, CompileError>;

/// Shorthand for `Err(CompileError { .. })`.
pub fn err<T>(pos: Pos, message: impl Into<String>) -> Result<T> {
    Err(CompileError { pos, message: message.into() })
}

impl CompileError {
    /// Formats the error with the offending source line and a caret.
    pub fn render(&self, file: &str, source: &str) -> String {
        let Pos { line, col } = self.pos;
        let mut out = format!("{file}:{line}:{col}: error: {}", self.message);
        if let Some(text) = source.lines().nth(line.saturating_sub(1) as usize) {
            // Keep tabs in the padding so that the caret lines up.
            let pad: String = text
                .chars()
                .take(col.saturating_sub(1) as usize)
                .map(|c| if c == '\t' { '\t' } else { ' ' })
                .collect();
            out.push_str(&format!("\n    {text}\n    {pad}^"));
        }
        out
    }
}
