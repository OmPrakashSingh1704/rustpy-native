// ---- Hashes of texts ----

// The compiler uses this file too, for the texts in the program.

fn mix(state: u64, word: u64) -> u64 {
    let product = ((state ^ word) as u128).wrapping_mul(0x9e37_79b9_7f4a_7c15_f39c_c060_5ced_c835);
    (product as u64) ^ ((product >> 64) as u64)
}

/// The hash of a text as a key. The highest bit is always set.
pub fn hash_bytes(bytes: &[u8]) -> u64 {
    let mut chunks = bytes.chunks_exact(8);
    let mut hash = bytes.len() as u64;
    for chunk in &mut chunks {
        hash = mix(hash, u64::from_le_bytes(chunk.try_into().unwrap()));
    }
    let tail = chunks.remainder().iter().fold(0, |tail, byte| tail << 8 | *byte as u64);
    mix(hash, tail) | 1 << 63
}
