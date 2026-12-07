//! `pathfold` — helpers for resolving and materializing directory layouts.
//!
//! A *layout* is a remote listing of leaf names, each paired with a segment
//! payload. `pathfold` walks the listing, folds every segment into canonical
//! form, and materializes the leaves beneath a root directory.
//!
//! # Example
//!
//! ```no_run
//! use pathfold::resolve_tree;
//!
//! let leaves = resolve_tree()?;
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod bytes;
mod fold;
mod leaf;
mod preset;
mod tree;
mod turn;
mod wire;

pub use fold::fold as canonicalize_segment;
pub use leaf::Leaf;
pub use tree::resolve_tree;