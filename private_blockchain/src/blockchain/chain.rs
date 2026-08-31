use crate::blockchain::block::Block;

pub struct Blockchain {
    pub chain: Vec<Block>,
    #[allow(dead_code)]
    pub difficulty: u32,
}

impl Blockchain {
    pub fn new(difficulty: u32) -> Self {
        Self {
            chain: vec![Block::genesis()],
            difficulty,
        }
    }

    pub fn last_block(&self) -> &Block {
        self.chain.last().expect("chain is never empty")
    }

    pub fn height(&self) -> u64 {
        self.last_block().index
    }

    pub fn add_block(&mut self, block: Block) -> bool {
        let prev = self.last_block().clone();
        if self.is_valid_block(&block, &prev) {
            self.chain.push(block);
            true
        } else {
            false
        }
    }

    pub fn is_valid_block(&self, block: &Block, prev: &Block) -> bool {
        if block.index != prev.index + 1 { return false; }
        if block.prev_hash != prev.hash { return false; }
        if block.hash != block.compute_hash() { return false; }
        if !block.is_valid_proof() { return false; }
        if block.merkle_root != Block::compute_merkle_root(&block.transactions) { return false; }
        true
    }

    pub fn is_valid_chain(chain: &[Block]) -> bool {
        if chain.is_empty() { return false; }
        if chain[0].hash != Block::genesis().hash { return false; }

        for i in 1..chain.len() {
            let block = &chain[i];
            let prev  = &chain[i - 1];
            if block.index != prev.index + 1 { return false; }
            if block.prev_hash != prev.hash  { return false; }
            if block.hash != block.compute_hash() { return false; }
            if !block.is_valid_proof() { return false; }
            if block.merkle_root != Block::compute_merkle_root(&block.transactions) {
                return false;
            }
        }
        true
    }

    pub fn replace_chain(&mut self, new_chain: Vec<Block>) -> bool {
        if new_chain.len() > self.chain.len() && Self::is_valid_chain(&new_chain) {
            self.chain = new_chain;
            true
        } else {
            false
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::blockchain::block::Block;

    #[test]
    fn genesis_is_valid() {
        let bc = Blockchain::new(0);
        assert_eq!(bc.height(), 0);
        assert!(Blockchain::is_valid_chain(&bc.chain));
    }

    #[test]
    fn add_invalid_block_rejected() {
        let mut bc = Blockchain::new(0);
        let mut bad = Block::genesis();
        bad.index = 99;
        assert!(!bc.add_block(bad));
    }
}
