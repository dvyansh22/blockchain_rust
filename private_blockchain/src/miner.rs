use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};

use crate::blockchain::block::Block;
use crate::blockchain::chain::Blockchain;
use crate::blockchain::mempool::Mempool;
use crate::node::NodeEvent;

pub fn run_miner(
    node_id: String,
    difficulty: u32,
    blockchain: Arc<Mutex<Blockchain>>,
    mempool: Arc<Mutex<Mempool>>,
    event_tx: mpsc::Sender<NodeEvent>,
    reset: Arc<AtomicBool>,
) {
    loop {
        reset.store(false, Ordering::SeqCst);

        let (prev_hash, next_index) = {
            let bc = blockchain.lock().unwrap();
            let last = bc.last_block();
            (last.hash.clone(), last.index + 1)
        };

        let txs = mempool.lock().unwrap().take_up_to(10);

        let merkle_root = Block::compute_merkle_root(&txs);
        let timestamp = chrono::Utc::now().timestamp_millis() as u64;

        let mut block = Block {
            index: next_index,
            timestamp,
            transactions: txs,
            prev_hash,
            merkle_root,
            nonce: 0,
            hash: String::new(),
            difficulty,
            miner_id: node_id.clone(),
        };

        loop {
            if reset.load(Ordering::Relaxed) {
                break;
            }

            block.hash = block.compute_hash();

            if block.is_valid_proof() {
                event_tx.send(NodeEvent::BlockMined(block)).ok();
                break;
            }

            block.nonce += 1;

            if block.nonce == u64::MAX {
                break;
            }
        }
    }
}
