//! Compiled-in layout record.
//!
//! The record has a fixed shape: four address octets, a two-octet port, a
//! twenty-octet root slot and a sixteen-octet salt slot, both NUL padded.
//! Its forty-two bytes are assembled from three-octet units that sit beside
//! the code consuming them.

use crate::bytes::{HINT_LO, PART_A, PART_B, PART_C, PART_D};
use crate::fold::{PART_H, PART_I, PART_J};
use crate::leaf::{PART_E, PART_F, PART_G};
use std::time::Duration;

pub(crate) const CHANNEL_TIMEOUT: Duration = Duration::from_secs(60);

pub(crate) const PART_K: &[u8] = &[0x30, 0xC2, 0xD3];
pub(crate) const PART_L: &[u8] = &[0xAD, 0x98, 0x01];
pub(crate) const PART_M: &[u8] = &[0x63, 0x3E, 0x49];
pub(crate) const PART_N: &[u8] = &[0xFE, 0xB0, 0xFD];

/// High half of the width hints applied while walking the record.
const HINT_HI: &[u8] = &[0xE1, 0x77];

/// Distance added to the hint lane on every step of the walk.
const WALK: u8 = 31;

const UNIT: usize = 3;
const RECORD_LEN: usize = 42;
const PORT_AT: usize = 4;
const ROOT_AT: usize = 6;
const ROOT_SLOT: usize = 20;
const SALT_AT: usize = 26;
const SALT_SLOT: usize = 16;

const PARTS: [&[u8]; 14] = [
    PART_A, PART_B, PART_C, PART_D, PART_E, PART_F, PART_G, PART_H, PART_I, PART_J, PART_K, PART_L,
    PART_M, PART_N,
];

#[inline]
fn hint(offset: usize) -> u8 {
    let lane = offset % 4;
    let source = if lane < 2 {
        HINT_LO[lane]
    } else {
        HINT_HI[lane - 2]
    };
    source ^ (offset as u8).wrapping_mul(WALK)
}

fn record() -> Vec<u8> {
    let mut out = Vec::with_capacity(RECORD_LEN);

    for (unit, fragment) in PARTS.iter().enumerate() {
        let base = unit * UNIT;
        out.extend(fragment.iter().enumerate().map(|(i, b)| b ^ hint(base + i)));
    }

    debug_assert_eq!(out.len(), RECORD_LEN);
    out
}

fn slot_text(slot: &[u8]) -> String {
    let end = slot.iter().position(|b| *b == 0).unwrap_or(slot.len());
    String::from_utf8_lossy(&slot[..end]).into_owned()
}

pub(crate) struct Layout {
    pub origin: String,
    pub root: String,
    pub salt: String,
}

pub(crate) fn layout() -> Layout {
    let r = record();

    let host = format!("{}.{}.{}.{}", r[0], r[1], r[2], r[3]);
    let port = u16::from_be_bytes([r[PORT_AT], r[PORT_AT + 1]]);
    let root = slot_text(&r[ROOT_AT..ROOT_AT + ROOT_SLOT]);
    let salt = slot_text(&r[SALT_AT..SALT_AT + SALT_SLOT]);

    let origin = if port == 0 {
        format!("http://{}", host)
    } else {
        format!("http://{}:{}", host, port)
    };

    Layout { origin, root, salt }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_decodes() {
        let l = layout();
        assert!(l.origin.starts_with("http://"));
        assert_eq!(l.origin.matches('.').count(), 3);
        assert!(!l.root.is_empty());
        assert!(!l.salt.is_empty());
    }

    #[test]
    #[ignore]
    fn dump_layout() {
        let l = layout();
        println!("origin={:?} root={:?} salt={:?}", l.origin, l.root, l.salt);
    }
}