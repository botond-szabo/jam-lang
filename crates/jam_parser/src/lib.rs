mod config;
mod error;
mod parser;

pub use error::ParseError;

use jam_ast::Document;

use crate::config::ParserConfig;
use crate::parser::Parser;

#[derive(Debug)]
pub struct ParseResult {
  pub document: Document,
  pub errors: Vec<ParseError>,
}

pub fn parse(source: &str) -> ParseResult {
  Parser::new(source, ParserConfig::default()).parse()
}

#[cfg(test)]
mod tests {
  use indoc::indoc;
  use jam_ast::{Import, ImportSource, JamVersion};

  use super::*;

  fn version(source: &str) -> Option<JamVersion> {
    let result = parse(source);

    assert_eq!(result.errors, Vec::<ParseError>::new());
    result.document.version
  }

  fn errors(source: &str) -> Vec<String> {
    parse(source)
      .errors
      .into_iter()
      .map(|error| error.to_string())
      .collect()
  }

  #[test]
  fn reads_a_file_with_a_version_and_imports() {
    let source = indoc! {r#"
            @jam 2.1

            @import "gh:actions/checkout.v4"
            @import "orb:circleci/node.v5.2.1" as node
        "#};

    let result = parse(source);

    assert_eq!(result.errors, Vec::<ParseError>::new());
    assert_eq!(
      result.document,
      Document {
        version: Some(JamVersion { major: 2, minor: 1 }),
        imports: vec![
          Import {
            source: ImportSource::Action,
            namespace: "actions".to_string(),
            name: "checkout".to_string(),
            version: "v4".to_string(),
            alias: None,
          },
          Import {
            source: ImportSource::Orb,
            namespace: "circleci".to_string(),
            name: "node".to_string(),
            version: "v5.2.1".to_string(),
            alias: Some("node".to_string()),
          },
        ],
      }
    );
  }

  #[test]
  fn reads_major_and_minor() {
    assert_eq!(version("@jam 2.1"), Some(JamVersion { major: 2, minor: 1 }));
  }

  #[test]
  fn minor_defaults_to_zero() {
    assert_eq!(version("@jam 3"), Some(JamVersion { major: 3, minor: 0 }));
  }

  #[test]
  fn two_point_ten_is_not_two_point_one() {
    assert_eq!(
      version("@jam 2.10"),
      Some(JamVersion {
        major: 2,
        minor: 10
      })
    );
  }

  #[test]
  fn version_is_optional() {
    assert_eq!(version(""), None);
    assert_eq!(version("name: hello"), None);
    assert_eq!(version("@import \"gh:actions/checkout@v4\""), None);
  }

  #[test]
  fn ignores_blank_lines_before_and_content_after() {
    assert_eq!(
      version("\n\n@jam 2.1\n\non: [push]\n"),
      Some(JamVersion { major: 2, minor: 1 })
    );
  }

  #[test]
  fn reports_a_missing_version_number() {
    assert_eq!(
      errors("@jam"),
      vec!["@jam needs a version, like `@jam 1` or `@jam 2.1`"]
    );
    assert_eq!(
      errors("@jam\nname: hello"),
      vec!["@jam needs a version, like `@jam 1` or `@jam 2.1`"]
    );
  }

  #[test]
  fn reports_an_invalid_version_number() {
    for source in ["@jam abc", "@jam v2", "@jam 2.", "@jam 2.1.3", "@jam -1"] {
      let found = errors(source);
      assert_eq!(found.len(), 1, "{source}");
      assert!(
        found[0].contains("is not a valid version"),
        "{source}: {found:?}"
      );
    }
  }

  #[test]
  fn reports_extra_text_after_the_version() {
    assert_eq!(
      errors("@jam 2.1 beta"),
      vec!["unexpected `beta` after the @jam version"]
    );
  }

  #[test]
  fn exposes_typed_version_errors() {
    assert_eq!(parse("@jam").errors, vec![ParseError::MissingVersion]);
    assert_eq!(
      parse("@jam bad extra").errors,
      vec![
        ParseError::InvalidVersion("bad".to_string()),
        ParseError::UnexpectedAfterVersion("extra".to_string()),
      ]
    );
  }
}
