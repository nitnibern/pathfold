//! Per-byte turning step used by the folding passes.

#[inline(always)]
pub(crate) fn step(byte: u8, key: &[u8], index: usize, pass: usize, bias: u8) -> u8 {
    let k = key.len();
    let turned = byte ^ key[(index * 3 + pass) % k];
    turned
        .wrapping_sub(key[(index + pass) % k])
        .wrapping_sub(bias)
}