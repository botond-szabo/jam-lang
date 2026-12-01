use jam_ast::JamVersion;
use jam_lexer::TokenKind;

use super::Parser;
use crate::ParseError;

impl<'a> Parser<'a> {
  pub(super) fn parse_version(&mut self) -> Option<JamVersion> {
    if !self.at_directive("jam") {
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
}

fn parse_version_number(text: &str) -> Option<JamVersion> {
  let mut parts = text.split('.');
  let major = normalize_version_part(parts.next()?)?;
  let minor = normalize_version_part(parts.next().unwrap_or("0"))?;
  if parts.next().is_some() {
    return None;
  }

  let version = lenient_semver::parse(&format!("{major}.{minor}")).ok()?;

  Some(JamVersion {
    major: u32::try_from(version.major).ok()?,
    minor: u32::try_from(version.minor).ok()?,
  })
}

fn normalize_version_part(text: &str) -> Option<&str> {
  if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
    return None;
  }

  let trimmed = text.trim_start_matches('0');
  Some(if trimmed.is_empty() { "0" } else { trimmed })
}