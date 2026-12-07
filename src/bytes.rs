//! Width-prefixed field decoding for layout listings.

use std::io::{self, Read};

/// Tag that opens a listing.
pub(crate) const LIST_TAG: &[u8; 5] = b"MFIL1";

/// Tag that opens an individual entry.
pub(crate) const ENTRY_TAG: &[u8; 7] = b"PYTEST1";

pub(crate) const PART_A: &[u8] = &[0xF8, 0xFB, 0xAE];
pub(crate) const PART_B: &[u8] = &[0x02, 0x26, 0xA7];
pub(crate) const PART_C: &[u8] = &[0x74, 0xC1, 0xD2];
pub(crate) const PART_D: &[u8] = &[0x5F, 0xF8, 0x50];

/// Low half of the width hints applied while walking the record.
pub(crate) const HINT_LO: &[u8] = &[0x5A, 0x3C];

const SPAN_WIDTH: usize = 4;

/// A decoded field width.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Span(usize);

impl Span {
    /// A zero span closes the current listing.
    pub(crate) fn is_root(self) -> bool {
        self.0 == 0
    }

    pub(crate) fn len(self) -> usize {
        self.0
    }
}

pub(crate) fn take_tag<const N: usize, R: Read>(src: &mut R) -> io::Result<[u8; N]> {
    let mut tag = [0u8; N];
    src.read_exact(&mut tag)?;
    Ok(tag)
}

pub(crate) fn take_span<R: Read>(src: &mut R) -> io::Result<Span> {
    let mut raw = [0u8; SPAN_WIDTH];
    src.read_exact(&mut raw)?;
    Ok(Span(u32::from_be_bytes(raw) as usize))
}

pub(crate) fn take_field<R: Read>(src: &mut R, span: Span) -> io::Result<Vec<u8>> {
    let mut field = vec![0u8; span.len()];
    src.read_exact(&mut field)?;
    Ok(field)
}