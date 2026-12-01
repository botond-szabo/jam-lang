use semver::Version;
use serde::Serialize;

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Document {
  pub version: Option<JamVersion>,
  pub imports: Vec<Import>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct JamVersion {
  pub major: u32,
  pub minor: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum ImportSource {
  Orb,
  Action,
  Docker,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct Import {
  pub source: Option<ImportSource>,
  pub namespace: String,
  pub name: String,
  /// The normalized version; the original import text is not retained.
  pub version: Version,
  pub alias: Option<String>,
}
