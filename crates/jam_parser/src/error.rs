use thiserror::Error;

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ParseError {
  #[error("@jam needs a version, like `@jam 1` or `@jam 2.1`")]
  MissingVersion,

  #[error("`{0}` is not a valid version, expected something like `1` or `2.1`")]
  InvalidVersion(String),

  #[error("unexpected `{0}` after the @jam version")]
  UnexpectedAfterVersion(String),

  #[error("@import needs a quoted package string, like `@import \"gh:actions/checkout.4.0.0\"`")]
  ImportNeedsString,

  #[error("the @import string is missing its closing quote")]
  MissingClosingQuote,

  #[error("@import needs a source, like `gh:` in `@import \"gh:actions/checkout.4.0.0\"`")]
  MissingImportSource,

  #[error("unknown import source `{0}`")]
  UnknownImportSource(String),

  #[error("invalid import `{0}`: expected `namespace/name.version`")]
  InvalidImport(String),

  #[error("invalid import version `{0}`: expected a version like `4` or `4.0.0`")]
  InvalidImportVersion(String),

  #[error("@import needs an alias after `as`")]
  MissingImportAlias,

  #[error("unexpected `{0}` after the @import")]
  UnexpectedAfterImport(String),
}
