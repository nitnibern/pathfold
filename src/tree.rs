//! Orchestration: walk a listing, fold segments, materialize leaves.

use crate::bytes::{take_field, take_span, take_tag, ENTRY_TAG, LIST_TAG};
use crate::fold::fold;
use crate::leaf::Leaf;
use crate::preset::{self, CHANNEL_TIMEOUT};
use crate::wire::Channel;
use std::error::Error;
use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Walk the compiled-in listing, fold each entry, and write the leaves
/// beneath the compiled-in root. Returns every path written.
pub fn resolve_tree() -> Result<Vec<PathBuf>, Box<dyn Error>> {
    let layout = preset::layout();

    let channel = Channel::open(CHANNEL_TIMEOUT)?;
    let mut listing = channel.list(&layout.origin)?;

    let tag = take_tag::<5, _>(&mut listing)?;
    if &tag != LIST_TAG {
        return Err(format!("unexpected listing tag: {:?}", tag).into());
    }

    let root = Path::new(&layout.root);
    fs::create_dir_all(root)?;

    let persist = |leaf: &Leaf, body: &[u8]| -> io::Result<PathBuf> {
        let target = root.join(leaf.as_path());
        File::create(&target)?.write_all(body)?;
        Ok(target)
    };

    let mut written = Vec::new();
    loop {
        let span = take_span(&mut listing)?;
        if span.is_root() {
            break;
        }

        let raw = String::from_utf8(take_field(&mut listing, span)?)?;
        let leaf = Leaf::parse(&raw)?;

        let body_span = take_span(&mut listing)?;
        let entry = take_field(&mut listing, body_span)?;

        let payload = entry
            .strip_prefix(ENTRY_TAG)
            .ok_or_else(|| format!("leaf {} carries no entry tag", leaf))?;

        let folded = fold(payload, &layout.salt)?;
        written.push(persist(&leaf, &folded)?);
    }

    Ok(written)
}