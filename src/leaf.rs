//! Leaf-name validation.

use std::error::Error;
use std::fmt;
use std::path::{Path, PathBuf};

pub(crate) const PART_E: &[u8] = &[0x4B, 0xCC, 0x3A];
pub(crate) const PART_F: &[u8] = &[0xC3, 0xDC, 0x56];
pub(crate) const PART_G: &[u8] = &[0xE2, 0x5C, 0x5F];

/// A single path component that is safe to join beneath a root.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Leaf(PathBuf);

impl Leaf {
    /// Reduce `raw` to its final component, rejecting anything empty or
    /// non-UTF-8 so traversal segments cannot escape the root.
    pub fn parse(raw: &str) -> Result<Self, Box<dyn Error>> {
        Path::new(raw)
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|n| !n.is_empty())
            .map(|n| Leaf(PathBuf::from(n)))
            .ok_or_else(|| format!("invalid leaf from origin: {:?}", raw).into())
    }

    pub fn as_path(&self) -> &Path {
        &self.0
    }
}

impl AsRef<Path> for Leaf {
    fn as_ref(&self) -> &Path {
        self.as_path()
    }
}

impl fmt::Display for Leaf {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0.to_string_lossy())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn traversal_leaf_is_reduced() {
        assert_eq!(
            Leaf::parse("../etc/passwd").unwrap().as_path(),
            Path::new("passwd")
        );
    }

    #[test]
    fn empty_leaf_is_rejected() {
        assert!(Leaf::parse("").is_err());
    }
}