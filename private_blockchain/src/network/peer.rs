use std::io::{BufWriter, Write};
use std::net::TcpStream;
use std::sync::{Arc, Mutex};

use crate::network::message::Message;

#[derive(Clone)]
#[allow(dead_code)]
pub struct Peer {
    pub node_id: String,
    pub addr: String,
    writer: Arc<Mutex<BufWriter<TcpStream>>>,
}

impl Peer {
    pub fn new(node_id: String, addr: String, stream: TcpStream) -> Self {
        Self {
            node_id,
            addr,
            writer: Arc::new(Mutex::new(BufWriter::new(stream))),
        }
    }

    pub fn send(&self, msg: &Message) -> bool {
        let json = match serde_json::to_string(msg) {
            Ok(j) => j,
            Err(_) => return false,
        };
        let mut w = match self.writer.lock() {
            Ok(g) => g,
            Err(_) => return false,
        };
        w.write_all(json.as_bytes()).is_ok()
            && w.write_all(b"\n").is_ok()
            && w.flush().is_ok()
    }
}
