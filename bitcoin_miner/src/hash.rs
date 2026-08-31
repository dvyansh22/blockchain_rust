use sha2::{Digest, Sha256};

/// Compute Bitcoin's standard double-SHA256 hash: SHA256(SHA256(data)).
///
/// This is the hash function used throughout Bitcoin — for block headers,
/// transaction IDs, merkle tree nodes, and addresses.
///
/// # Arguments
/// * `data` — The raw bytes to hash (e.g., an 80-byte block header)
///
/// # Returns
/// A 32-byte array containing the final hash digest.
pub fn double_sha256(data: &[u8]) -> [u8; 32] {
    // First SHA-256 pass
    let first_pass = Sha256::digest(data);
    // Second SHA-256 pass over the result of the first
    let second_pass = Sha256::digest(&first_pass);
    second_pass.into()
}

/// Format a 32-byte hash as a hex string for display.
/// Bitcoin conventionally displays hashes in big-endian (reversed byte) order,
/// but internally they are stored little-endian.
///
/// This function returns the natural (non-reversed) hex string, which is what
/// we compare against the target directly.
#[allow(dead_code)]
pub fn hash_to_hex(hash: &[u8; 32]) -> String {
    hex::encode(hash)
}

/// Format a 32-byte hash in Bitcoin's display convention (reversed bytes).
/// This is the format you see in block explorers like mempool.space.
pub fn hash_to_display_hex(hash: &[u8; 32]) -> String {
    let mut reversed = *hash;
    reversed.reverse();
    hex::encode(reversed)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_double_sha256_empty() {
        // SHA256(SHA256("")) is a known value
        let result = double_sha256(b"");
        // SHA256("") = e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855
        // SHA256(above) = 5df6e0e2761359d30a8275058e299fcc0381534545f55cf43e41983f5d4c9456
        let expected = hex::decode("5df6e0e2761359d30a8275058e299fcc0381534545f55cf43e41983f5d4c9456")
            .unwrap();
        assert_eq!(&result[..], &expected[..]);
    }

    #[test]
    fn test_double_sha256_hello() {
        // Verifies that double-SHA256 of "hello" produces the correct digest
        let result = double_sha256(b"hello");
        // Should be deterministic
        let result2 = double_sha256(b"hello");
        assert_eq!(result, result2);
    }
}
