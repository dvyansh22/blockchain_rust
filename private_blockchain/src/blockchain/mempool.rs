use std::collections::HashMap;

use crate::blockchain::transaction::Transaction;

pub struct Mempool {
    pending: HashMap<String, Transaction>,
}

impl Mempool {
    pub fn new() -> Self {
        Self { pending: HashMap::new() }
    }

    pub fn add(&mut self, tx: Transaction) -> bool {
        if self.pending.contains_key(&tx.id) {
            return false;
        }
        self.pending.insert(tx.id.clone(), tx);
        true
    }

    pub fn take_up_to(&self, n: usize) -> Vec<Transaction> {
        self.pending.values().take(n).cloned().collect()
    }

    pub fn remove_committed(&mut self, tx_ids: &[String]) {
        for id in tx_ids {
            self.pending.remove(id);
        }
    }

    pub fn size(&self) -> usize {
        self.pending.len()
    }
}
