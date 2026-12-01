pub struct ParserConfig {
  pub allow_sourceless_imports: bool,
}

impl Default for ParserConfig {
  fn default() -> Self {
    Self {
      allow_sourceless_imports: true,
    }
  }
}
