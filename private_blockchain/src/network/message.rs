use serde::{Deserialize, Serialize};

use crate::blockchain::block::Block;
use crate::blockchain::transaction::Transaction;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Message {
    Hello { node_id: String, port: u16 },
    NewBlock { block: Block },
    NewTransaction { tx: Transaction },
    RequestChain,
    SendChain { chain: Vec<Block> },
    Ping,
    Pong,
}
