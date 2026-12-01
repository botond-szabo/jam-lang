pub use jam_ast as ast;
pub use jam_parser::{ParseError, ParseResult, ParserConfig, parse, parse_with_config};

use jam_ast::Document;
use serde::Serialize;

#[derive(Serialize)]
struct Output {
  document: Document,
  errors: Vec<String>,
}

pub fn parse_to_json(source: &str) -> String {
  let result = parse(source);
  let output = Output {
    document: result.document,
    errors: result
      .errors
      .into_iter()
      .map(|error| error.to_string())
      .collect(),
  };

  serde_json::to_string(&output).expect("output contains only strings and numbers")
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn version_as_json() {
    assert_eq!(
      parse_to_json("@jam 2.1"),
      r#"{"document":{"version":{"major":2,"minor":1},"imports":[]},"errors":[]}"#
    );
  }

  #[test]
  fn missing_version_is_null() {
    assert_eq!(
      parse_to_json("name: hello"),
      r#"{"document":{"version":null,"imports":[]},"errors":[]}"#
    );
  }

  #[test]
  fn errors_are_included() {
    assert_eq!(
      parse_to_json("@jam"),
      r#"{"document":{"version":null,"imports":[]},"errors":["@jam needs a version, like `@jam 1` or `@jam 2.1`"]}"#
    );
  }

  #[test]
  fn import_version_is_a_string_in_json() {
    assert_eq!(
      parse_to_json("@import \"gh:actions/checkout.1.2.3-rc.1+build.5\""),
      r#"{"document":{"version":null,"imports":[{"source":"action","namespace":"actions","name":"checkout","version":"1.2.3-rc.1+build.5","alias":null}]},"errors":[]}"#
    );
  }
}
