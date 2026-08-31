use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use crate::blockchain::transaction::Transaction;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Block {
    pub index: u64,
    pub timestamp: u64,
    pub transactions: Vec<Transaction>,
    pub prev_hash: String,
    pub merkle_root: String,
    pub nonce: u64,
    pub hash: String,
    pub difficulty: u32,
    pub miner_id: String,
}

impl Block {
    pub fn genesis() -> Self {
        let mut b = Block {
            index: 0,
            timestamp: 0,
            transactions: vec![],
            prev_hash:   "0".repeat(64),
            merkle_root: "0".repeat(64),
            nonce: 0,
            hash: String::new(),
            difficulty: 0,
            miner_id: "GENESIS".to_string(),
        };
        b.hash = b.compute_hash();
        b
    }

    pub fn compute_hash(&self) -> String {
        let header = format!(
            "{}|{}|{}|{}|{}|{}|{}",
            self.index, self.timestamp, self.prev_hash,
            self.merkle_root, self.nonce, self.difficulty, self.miner_id
        );
        let first = Sha256::digest(header.as_bytes());
        hex::encode(Sha256::digest(&first))
    }

    pub fn compute_merkle_root(txs: &[Transaction]) -> String {
        if txs.is_empty() {
            return "0".repeat(64);
        }
        let mut layer: Vec<String> = txs.iter().map(|t| t.id.clone()).collect();
        while layer.len() > 1 {
            if layer.len() % 2 != 0 {
                layer.push(layer.last().unwrap().clone());
            }
            layer = layer
                .chunks(2)
                .map(|pair| {
                    let combined = format!("{}{}", pair[0], pair[1]);
                    hex::encode(Sha256::digest(combined.as_bytes()))
                })
                .collect();
        }
        layer.remove(0)
    }

    pub fn is_valid_proof(&self) -> bool {
        if self.difficulty == 0 {
            return true;
        }
        let bytes = match hex::decode(&self.hash) {
            Ok(b) => b,
            Err(_) => return false,
        };
        let mut leading_zeros = 0u32;
        for &byte in &bytes {
            if byte == 0 {
                leading_zeros += 8;
            } else {
                leading_zeros += byte.leading_zeros();
                break;
            }
        }
        leading_zeros >= self.difficulty
    }

    pub fn short_hash(&self) -> &str {
        let end = self.hash.len().min(8);
        &self.hash[..end]
    }
}

impl std::fmt::Display for Block {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "Block#{} [{}] txs={} nonce={} miner={}",
            self.index,
            self.short_hash(),
            self.transactions.len(),
            self.nonce,
            self.miner_id,
        )
    }
}
