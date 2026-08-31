/// Build a 256-bit target threshold directly from a desired number of leading zero bits.
///
/// The target is a 32-byte big-endian integer where the first `leading_zeros` bits
/// are 0 and all remaining bits are 1 (0xFF). This represents the **maximum** hash
/// value that still satisfies the difficulty requirement.
///
/// A hash satisfies difficulty N if `hash <= target`, i.e., the hash has at least
/// N leading zero bits.
///
/// # Example
/// `make_target(20)` produces: `00000FFF FFFFFFFF ... FFFFFFFF` (20 leading zero bits)
pub fn make_target(leading_zeros: u8) -> [u8; 32] {
    let mut target = [0xFFu8; 32];

    let full_zero_bytes = (leading_zeros / 8) as usize;
    let remaining_bits = leading_zeros % 8;

    // Zero out the full bytes
    for i in 0..full_zero_bytes.min(32) {
        target[i] = 0x00;
    }

    // Partially zero out the boundary byte
    if full_zero_bytes < 32 && remaining_bits > 0 {
        // e.g. remaining_bits=4 → mask = 0b0000_1111 = 0x0F
        target[full_zero_bytes] = 0xFF >> remaining_bits;
    }

    target
}

/// Convert a compact `nBits` value (Bitcoin's difficulty representation) to a
/// 256-bit target threshold stored as a big-endian 32-byte array.
///
/// The `nBits` compact format encodes the target as:
///   target = coefficient * 256^(exponent - 3)
/// where:
///   - the top byte of nBits is the exponent
///   - the lower 3 bytes are the coefficient (mantissa)
///
/// See: https://developer.bitcoin.org/reference/block_chain.html#target-nbits
#[allow(dead_code)]
pub fn bits_to_target(bits: u32) -> [u8; 32] {
    let exponent = (bits >> 24) as usize; // top byte
    let mantissa = bits & 0x00FF_FFFF;    // lower 3 bytes

    let mut target = [0u8; 32];

    if exponent == 0 || exponent > 32 {
        return target; // degenerate / out-of-range
    }

    // Place the 3-byte mantissa at the right position within the 32-byte target.
    // Bitcoin's target is stored big-endian: byte 0 is the most significant.
    let start = exponent.saturating_sub(3);

    if start < 32 {
        target[start] = ((mantissa >> 16) & 0xFF) as u8;
    }
    if start + 1 < 32 {
        target[start + 1] = ((mantissa >> 8) & 0xFF) as u8;
    }
    if start + 2 < 32 {
        target[start + 2] = (mantissa & 0xFF) as u8;
    }

    target
}

/// Check whether a computed hash is less than or equal to the difficulty target.
///
/// Both the hash and target are treated as 256-bit big-endian integers.
/// Returns `true` if the hash meets the proof-of-work requirement.
pub fn meets_target(hash: &[u8; 32], target: &[u8; 32]) -> bool {
    // Compare byte-by-byte from most significant (index 0) to least significant
    for i in 0..32 {
        match hash[i].cmp(&target[i]) {
            std::cmp::Ordering::Less => return true,
            std::cmp::Ordering::Greater => return false,
            std::cmp::Ordering::Equal => continue,
        }
    }
    true // hash == target (also valid)
}

/// Count the number of leading zero bits in a 32-byte hash (big-endian).
pub fn count_leading_zero_bits(hash: &[u8; 32]) -> u32 {
    let mut count = 0u32;
    for &byte in hash.iter() {
        if byte == 0 {
            count += 8;
        } else {
            count += byte.leading_zeros();
            break;
        }
    }
    count
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_make_target_20_bits() {
        let t = make_target(20);
        // First 2 bytes must be 0x00, third byte must be 0x0F, rest 0xFF
        assert_eq!(t[0], 0x00);
        assert_eq!(t[1], 0x00);
        assert_eq!(t[2], 0x0F);
        assert_eq!(t[3], 0xFF);
    }

    #[test]
    fn test_make_target_8_bits() {
        let t = make_target(8);
        assert_eq!(t[0], 0x00);
        assert_eq!(t[1], 0xFF);
    }

    #[test]
    fn test_meets_target_all_zeros_hash() {
        let hash = [0u8; 32];
        let target = [0xFF; 32];
        assert!(meets_target(&hash, &target));
    }

    #[test]
    fn test_meets_target_hash_too_large() {
        let hash = [0xFF; 32];
        let target = [0x00; 32];
        assert!(!meets_target(&hash, &target));
    }

    #[test]
    fn test_meets_target_equal() {
        let val = [0x12u8; 32];
        assert!(meets_target(&val, &val));
    }

    #[test]
    fn test_leading_zero_bits() {
        let mut hash = [0u8; 32];
        hash[0] = 0b0000_1000; // 4 leading zeros then a 1
        assert_eq!(count_leading_zero_bits(&hash), 4);
    }
}
