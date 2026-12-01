use super::Parser;
use crate::ParseError;

use jam_lexer::{TokenKind};
use jam_ast::{Import, ImportSource};

impl<'a> Parser<'a> {
  pub(super) fn parse_import(&mut self) -> Option<Import> {
    if !self.at_directive("import") {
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

    let (source, package) = match import_text.split_once(':') {
      Some((sourcePrefix, package)) => {
        let source = match sourcePrefix {
          "gh" => ImportSource::Action,
          "orb" => ImportSource::Orb,
          "docker" => ImportSource::Docker,
          _ => {
            self
              .errors
              .push(ParseError::UnknownImportSource(sourcePrefix.to_string()));
            
            return None;
          }
        };

        (Some(source), package)
      }
      None if self.config.allow_sourceless_imports => (None, import_text),
      None => {
        self.errors.push(ParseError::MissingImportSource);
        return None;
      }
    };

    let Some((namespace, name_and_version)) = package.split_once('/') else {
      self
        .errors
        .push(ParseError::InvalidImport(import_text.to_string()));
      return None;
    };

    let Some((name, version_text)) = name_and_version.split_once('.') else {
      self
        .errors
        .push(ParseError::InvalidImport(import_text.to_string()));
      return None;
    };

    if namespace.is_empty() || name.is_empty() || name.contains('/') {
      self
        .errors
        .push(ParseError::InvalidImport(import_text.to_string()));
      return None;
    }

    let version = match lenient_semver::parse(version_text) {
      Ok(version) => version,
      Err(_) => {
        self
          .errors
          .push(ParseError::InvalidImportVersion(version_text.to_string()));

        return None;
      }
    };

    self.advance();

    let alias = if self.consume_word("as") {
      if self.current.kind != TokenKind::Word {
        self.errors.push(ParseError::MissingImportAlias);
        return None;
      }

      let alias: String = self.current_text().to_string();

      self.advance();
      Some(alias)
    } else {
      None
    };

    if !matches!(
      self.current.kind,
      TokenKind::Newline | TokenKind::Comment | TokenKind::Eof
    ) {
      self.errors.push(ParseError::UnexpectedAfterImport(
        self.current_text().to_string(),
      ));

      return None;
    }

    Some(Import {
      source,
      namespace: namespace.to_string(),
      name: name.to_string(),
      version,
      alias,
    })
  }
}