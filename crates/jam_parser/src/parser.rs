use jam_ast::{Document, Import, JamVersion};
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

    let imports: Vec<Import> = self.parse_import().into_iter().collect();

    ParseResult {
      document: Document { version, imports },
      errors: self.errors,
    }
  }

  fn parse_version(&mut self) -> Option<JamVersion> {
    if self.current.kind != TokenKind::At {
      return None;
    }

    self.advance();

    if self.current.kind != TokenKind::Word || self.current_text() != "jam" {
      return None;
    }

    self.advance();

    if !matches!(self.current.kind, TokenKind::Word | TokenKind::Integer) {
      self.errors.push(ParseError::MissingVersion);

      return None;
    }

    let text: &str = self.current_text();
    let version: Option<JamVersion> = parse_version_number(text);

    if version.is_none() {
      self
        .errors
        .push(ParseError::InvalidVersion(text.to_string()));
    }

    self.advance();

    if !matches!(self.current.kind, TokenKind::Newline | TokenKind::Eof) {
      self.errors.push(ParseError::UnexpectedAfterVersion(
        self.current_text().to_string(),
      ));
    }

    version
  }

  fn parse_import(&mut self) -> Option<Import> {
    if self.current.kind != TokenKind::At {
      return None;
    }

    self.advance();

    if !self.consume_word("import") {
      return None;
    }

    if self.current.kind != TokenKind::String {
      self.errors.push(ParseError::ImportNeedsString);
      return None;
    }

    let text: &str = self.current_text();
    let import_text = text
      .strip_prefix('"')
      .and_then(|s| s.strip_suffix('"'))
      .or_else(|| text.strip_prefix('\'').and_then(|s| s.strip_suffix('\'')));

    let Some(import_text) = import_text else {
      self.errors.push(ParseError::MissingClosingQuote);
      return None;
    };

    let has_source: bool = import_text.contains(':');

    if !has_source && !self.config.allow_sourceless_imports {
      self.errors.push(ParseError::MissingImportSource);
      return None;
    }

    self.advance();

    None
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

fn parse_version_number(text: &str) -> Option<JamVersion> {
  let (major, minor) = match text.split_once('.') {
    Some((major, minor)) => (major, minor),
    None => (text, "0"),
  };

  Some(JamVersion {
    major: parse_version_part(major)?,
    minor: parse_version_part(minor)?,
  })
}

fn parse_version_part(text: &str) -> Option<u32> {
  if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
    return None;
  }

  text.parse().ok()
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
      "@import needs a quoted package string, like `@import \"gh:actions/checkout.v4\"`"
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
