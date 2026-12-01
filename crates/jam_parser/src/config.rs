pub struct ParserConfig {
  pub allow_sourceless_imports: bool,
  pub require_jam_parser_version: bool,
}

impl Default for ParserConfig {
  fn default() -> Self {
    Self {
      allow_sourceless_imports: true,
      require_jam_parser_version: false,
    }
  }
}
