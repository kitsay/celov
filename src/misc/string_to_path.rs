use crate::celov::Celov;
use std::io::{self, Error, ErrorKind};
use std::path::{Path, PathBuf};

impl Celov {
  /// Expands `~` and `$VARS` without requiring the path to exist.
  pub fn expand_path(path_string: &str) -> io::Result<PathBuf> {
    let expanded = shellexpand::full(path_string).map_err(|e| {
      Error::new(
        ErrorKind::InvalidInput,
        format!("failed to expand path `{path_string}`: {e}"),
      )
    })?;
    Ok(PathBuf::from(expanded.as_ref()))
  }

  /// Same as before, but reuses `expand_path` and then verifies it exists.
  pub fn string_to_path(path_string: &str) -> io::Result<PathBuf> {
    let expanded = Self::expand_path(path_string)?;
    expanded.canonicalize().map_err(|e| {
      Error::new(
        e.kind(),
        format!(
          "path `{}` does not exist or is inaccessible (from `{path_string}`): {e}",
          expanded.display()
        ),
      )
    })
  }
}
