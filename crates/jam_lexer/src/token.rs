#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TokenKind {
  // Structure
  At,
  Colon,
  Newline,
  Eof,

  // Literals
  Word,
  String,
  Boolean,
  Integer,

  // Trivia
  Comment,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
  pub kind: TokenKind,
  pub start: usize,
  pub end: usize,
}

impl Token {
  pub fn text(self, source: &str) -> &str {
    &source[self.start..self.end]
  }
}
