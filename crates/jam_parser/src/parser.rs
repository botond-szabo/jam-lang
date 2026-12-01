mod import;
mod version;

use jam_ast::{Document, JamVersion};
use jam_lexer::{Lexer, Token, TokenKind};

use crate::config::ParserConfig;
use crate::{ParseError, ParseResult};

pub struct Parser<'a> {
  config: ParserConfig,
  source: &'a str,
  lexer: Lexer<'a>,
  current: Token,
  errors: Vec<ParseError>,
}

impl<'a> Parser<'a> {
  pub fn new(source: &'a str, config: ParserConfig) -> Self {
    let mut lexer = Lexer::new(source);
    let current = lexer.next_token();

    Self {
      config,
      source,
      lexer,
      current,
      errors: Vec::new(),
    }
  }

  pub fn parse(mut self) -> ParseResult {
    while self.current.kind == TokenKind::Newline {
      self.advance();
    }

    let version: Option<JamVersion> = self.parse_version();

    let mut imports = Vec::new();
    loop {
      while matches!(self.current.kind, TokenKind::Newline | TokenKind::Comment) {
        self.advance();
      }

      if !self.at_directive("import") {
        break;
      }

      match self.parse_import() {
        Some(import) => imports.push(import),
        None => break,
      }
    }

    ParseResult {
      document: Document { version, imports },
      errors: self.errors,
    }
  }

  fn at_directive(&self, name: &str) -> bool {
    if self.current.kind != TokenKind::At {
      return false;
    }

    let remaining: &str = &self.source[self.current.end..];
    let token: Token = Lexer::new(remaining).next_token();

    token.kind == TokenKind::Word && token.text(remaining) == name
  }

  fn current_text(&self) -> &'a str {
    self.current.text(self.source)
  }

  fn advance(&mut self) {
    self.current = self.lexer.next_token();
  }

  fn consume_word(&mut self, expected: &str) -> bool {
    let matches: bool = self.current.kind == TokenKind::Word && self.current_text() == expected;

    if matches {
      self.advance();
    }

    matches
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn import_without_a_quoted_string_reports_a_typed_error() {
    let mut parser = Parser::new("@import package", ParserConfig::default());

    assert_eq!(parser.parse_import(), None);
    assert_eq!(parser.errors, vec![ParseError::ImportNeedsString]);
    assert_eq!(
      parser.errors[0].to_string(),
      "@import needs a quoted package string, like `@import \"gh:actions/checkout.4.0.0\"`"
    );
  }

  #[test]
  fn import_with_an_unclosed_string_reports_a_missing_closing_quote() {
    for source in [
      "@import \"gh:actions/checkout.v4",
      "@import 'gh:actions/checkout.v4",
      "@import \"",
      "@import \"gh:actions/checkout.v4\n@jam 1",
    ] {
      let mut parser = Parser::new(source, ParserConfig::default());

      assert_eq!(parser.parse_import(), None, "{source}");
      assert_eq!(
        parser.errors,
        vec![ParseError::MissingClosingQuote],
        "{source}"
      );
    }
  }
}
