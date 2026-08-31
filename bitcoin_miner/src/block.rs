/// Bitcoin Block Header — 80 bytes total, fields stored in little-endian per the Bitcoin protocol.
///
/// Field layout (as per Bitcoin wire format):
///   version       4 bytes  (little-endian)
///   prev_hash    32 bytes  (little-endian)
///   merkle_root  32 bytes  (little-endian)
///   timestamp     4 bytes  (little-endian, Unix epoch)
///   bits          4 bytes  (compact target, little-endian)
///   nonce         4 bytes  (little-endian)
#[derive(Debug, Clone)]
pub struct BlockHeader {
    /// Block version (usually 1 or 2 for early Bitcoin)
    pub version: u32,
    /// SHA-256d hash of the previous block header (32 bytes)
    pub prev_block_hash: [u8; 32],
    /// Merkle root of all transactions in this block (32 bytes)
    pub merkle_root: [u8; 32],
    /// Unix timestamp (seconds since 1970-01-01T00:00:00Z)
    pub timestamp: u32,
    /// Compact representation of the target difficulty (nBits)
    pub bits: u32,
    /// The value miners iterate to find a valid hash
    pub nonce: u32,
}

impl BlockHeader {
    /// Create a new BlockHeader with the given parameters.
    pub fn new(
        version: u32,
        prev_block_hash: [u8; 32],
        merkle_root: [u8; 32],
        timestamp: u32,
        bits: u32,
    ) -> Self {
        Self {
            version,
            prev_block_hash,
            merkle_root,
            timestamp,
            bits,
            nonce: 0,
        }
    }

    /// Serialize this header to exactly 80 bytes using Bitcoin's little-endian wire format.
    ///
    /// This is the byte sequence that gets double-SHA256'd during mining.
    pub fn to_bytes(&self) -> [u8; 80] {
        let mut buf = [0u8; 80];
        let mut offset = 0;

        // version (4 bytes, little-endian)
        buf[offset..offset + 4].copy_from_slice(&self.version.to_le_bytes());
        offset += 4;

        // prev_block_hash (32 bytes, as-is — Bitcoin stores hashes in internal byte order)
        buf[offset..offset + 32].copy_from_slice(&self.prev_block_hash);
        offset += 32;

        // merkle_root (32 bytes)
        buf[offset..offset + 32].copy_from_slice(&self.merkle_root);
        offset += 32;

        // timestamp (4 bytes, little-endian)
        buf[offset..offset + 4].copy_from_slice(&self.timestamp.to_le_bytes());
        offset += 4;

        // bits (4 bytes, little-endian)
        buf[offset..offset + 4].copy_from_slice(&self.bits.to_le_bytes());
        offset += 4;

        // nonce (4 bytes, little-endian)
        buf[offset..offset + 4].copy_from_slice(&self.nonce.to_le_bytes());

        buf
    }

    /// Pretty-print the block header fields for display purposes.
    pub fn display(&self) -> String {
        format!(
            "  Version     : {}\n\
               Prev Hash   : {}\n\
               Merkle Root : {}\n\
               Timestamp   : {}\n\
               Bits        : {:#010x}\n\
               Nonce       : {}",
            self.version,
            hex::encode(self.prev_block_hash),
            hex::encode(self.merkle_root),
            self.timestamp,
            self.bits,
            self.nonce,
        )
    }
}
