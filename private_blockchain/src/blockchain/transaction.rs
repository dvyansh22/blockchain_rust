use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Transaction {
    pub id: String,
    pub sender: String,
    pub receiver: String,
    pub amount: f64,
    pub timestamp: u64,
}

impl Transaction {
    pub fn new(sender: impl Into<String>, receiver: impl Into<String>, amount: f64) -> Self {
        let sender = sender.into();
        let receiver = receiver.into();
        let timestamp = chrono::Utc::now().timestamp_millis() as u64;
        let id = Self::compute_id(&sender, &receiver, amount, timestamp);
        Self { id, sender, receiver, amount, timestamp }
    }

    fn compute_id(sender: &str, receiver: &str, amount: f64, ts: u64) -> String {
        let raw = format!("{}{}{:.8}{}", sender, receiver, amount, ts);
        let first = Sha256::digest(raw.as_bytes());
        hex::encode(Sha256::digest(&first))
    }
}

impl std::fmt::Display for Transaction {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{} → {} ({:.4} BTC)", self.sender, self.receiver, self.amount)
    }
}
