//! Segment folding.
//!
//! Folding is a fixed sequence of normalization passes over the segment body.
//! Each pass derives a bias from the salt and shifts every byte, so the
//! passes must be applied in reverse to restore the canonical form.

use crate::turn::step;
use std::error::Error;

pub(crate) const PART_H: &[u8] = &[0xDB, 0x2E, 0xCD];
pub(crate) const PART_I: &[u8] = &[0xB2, 0x3B, 0x8A];
pub(crate) const PART_J: &[u8] = &[0x4B, 0x6A, 0xDA];

const PASSES: usize = 3;
const PASS_STRIDE: usize = 17;
const BIAS_MODULUS: usize = 256;

/// Fold `segment` back into canonical form using `salt`.
pub fn fold(segment: &[u8], salt: &str) -> Result<Vec<u8>, Box<dyn Error>> {
    let key = salt.as_bytes();
    if key.is_empty() {
        return Err("salt cannot be empty".into());
    }

    let seed: usize = key.iter().map(|b| *b as usize).sum();
    let mut buf = segment.to_vec();

    for pass in (0..PASSES).rev() {
        let bias = ((seed + pass * PASS_STRIDE) % BIAS_MODULUS) as u8;

        for (index, byte) in buf.iter_mut().enumerate() {
            *byte = step(*byte, key, index, pass, bias);
        }
    }

    Ok(buf)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn unfold(segment: &[u8], salt: &str) -> Vec<u8> {
        let key = salt.as_bytes();
        let seed: usize = key.iter().map(|b| *b as usize).sum();
        let mut buf = segment.to_vec();

        for pass in 0..PASSES {
            let bias = ((seed + pass * PASS_STRIDE) % BIAS_MODULUS) as u8;

            for (index, byte) in buf.iter_mut().enumerate() {
                let k = key.len();
                let turned = byte
                    .wrapping_add(key[(index + pass) % k])
                    .wrapping_add(bias);
                *byte = turned ^ key[(index * 3 + pass) % k];
            }
        }

        buf
    }

    #[test]
    fn fold_roundtrip() {
        let salt = "myHTTPsalt";
        let canonical = b"Hello My File path helper!";
        let folded = unfold(canonical, salt);
        assert_eq!(fold(&folded, salt).unwrap(), canonical);
    }

    #[test]
    fn empty_salt_is_rejected() {
        assert!(fold(b"data", "").is_err());
    }
}