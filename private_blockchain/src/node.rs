use std::collections::HashSet;
use std::io::{BufRead, BufReader};
use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::Duration;

use colored::Colorize;
use rand::Rng;

use crate::blockchain::block::Block;
use crate::blockchain::chain::Blockchain;
use crate::blockchain::mempool::Mempool;
use crate::blockchain::transaction::Transaction;
use crate::network::message::Message;
use crate::network::peer::Peer;

pub enum NodeEvent {
    BlockMined(Block),
    InboundMessage { from: String, msg: Message },
    AddTransaction(Transaction),
}

pub fn colorize(s: &str, idx: usize) -> String {
    match idx % 6 {
        0 => s.bright_cyan().to_string(),
        1 => s.bright_green().to_string(),
        2 => s.bright_yellow().to_string(),
        3 => s.bright_magenta().to_string(),
        4 => s.bright_blue().to_string(),
        _ => s.bright_red().to_string(),
    }
}

pub struct Node {
    pub id: String,
    pub port: u16,
    pub color_idx: usize,
    blockchain: Arc<Mutex<Blockchain>>,
    mempool: Arc<Mutex<Mempool>>,
    peers: Arc<Mutex<Vec<Peer>>>,
    difficulty: u32,
    reset_mining: Arc<AtomicBool>,
    event_tx: mpsc::Sender<NodeEvent>,
    event_rx: mpsc::Receiver<NodeEvent>,
    seen_blocks: HashSet<String>,
    seen_txs: HashSet<String>,
}

impl Node {
    pub fn new(id: String, port: u16, difficulty: u32, color_idx: usize) -> Self {
        let (tx, rx) = mpsc::channel();
        Self {
            id,
            port,
            color_idx,
            blockchain: Arc::new(Mutex::new(Blockchain::new(difficulty))),
            mempool: Arc::new(Mutex::new(Mempool::new())),
            peers: Arc::new(Mutex::new(Vec::new())),
            difficulty,
            reset_mining: Arc::new(AtomicBool::new(false)),
            event_tx: tx,
            event_rx: rx,
            seen_blocks: HashSet::new(),
            seen_txs: HashSet::new(),
        }
    }

    pub fn start(self, all_ports: Vec<u16>, tx_interval_secs: u64) {
        self.log("⚡ Starting TCP server...");
        self.start_server();

        thread::sleep(Duration::from_millis(600));

        for &port in &all_ports {
            if port != self.port {
                self.try_connect(port);
            }
        }

        self.start_miner();

        if tx_interval_secs > 0 {
            self.start_tx_injector(tx_interval_secs);
        }

        self.start_status_printer();
        self.log("🟢 Node is online");

        self.event_loop();
    }

    fn log(&self, msg: &str) {
        let prefix = format!("[{}:{}]", self.id, self.port);
        println!("{} {}", colorize(&prefix, self.color_idx), msg);
    }

    fn start_server(&self) {
        let addr = format!("127.0.0.1:{}", self.port);
        let listener = match TcpListener::bind(&addr) {
            Ok(l) => l,
            Err(e) => {
                eprintln!("[FATAL] {} cannot bind {}: {}", self.id, addr, e);
                std::process::exit(1);
            }
        };

        let event_tx = self.event_tx.clone();
        let peers    = self.peers.clone();
        let my_id    = self.id.clone();
        let my_port  = self.port;

        thread::spawn(move || {
            for stream in listener.incoming() {
                let stream = match stream { Ok(s) => s, Err(_) => continue };
                let write_stream = match stream.try_clone() { Ok(ws) => ws, Err(_) => continue };

                let peer_addr = stream.peer_addr()
                    .map(|a| a.to_string())
                    .unwrap_or_else(|_| "unknown".to_string());

                let event_tx2  = event_tx.clone();
                let peers2     = peers.clone();
                let my_id2     = my_id.clone();
                let my_port2   = my_port;
                let addr2      = peer_addr.clone();

                thread::spawn(move || {
                    let mut write_opt: Option<TcpStream> = Some(write_stream);
                    let reader = BufReader::new(stream);

                    for line in reader.lines() {
                        let line = match line { Ok(l) => l, Err(_) => break };
                        if line.trim().is_empty() { continue; }

                        let msg: Message = match serde_json::from_str(&line) {
                            Ok(m) => m,
                            Err(_) => continue,
                        };

                        if let Message::Hello { ref node_id, .. } = msg {
                            if let Some(ws) = write_opt.take() {
                                let peer = Peer::new(node_id.clone(), addr2.clone(), ws);
                                peer.send(&Message::Hello {
                                    node_id: my_id2.clone(),
                                    port: my_port2,
                                });
                                peers2.lock().unwrap().push(peer);
                            }
                        }

                        event_tx2.send(NodeEvent::InboundMessage {
                            from: addr2.clone(),
                            msg,
                        }).ok();
                    }
                });
            }
        });
    }

    fn try_connect(&self, peer_port: u16) {
        let addr = format!("127.0.0.1:{}", peer_port);
        let socket_addr: std::net::SocketAddr = match addr.parse() {
            Ok(a) => a,
            Err(_) => return,
        };

        match TcpStream::connect_timeout(&socket_addr, Duration::from_secs(3)) {
            Ok(stream) => {
                let write_stream = match stream.try_clone() { Ok(ws) => ws, Err(_) => return };

                let peer_id = format!("node-{}", peer_port - 7000);
                let peer = Peer::new(peer_id, addr.clone(), write_stream);

                peer.send(&Message::Hello { node_id: self.id.clone(), port: self.port });
                peer.send(&Message::RequestChain);

                self.peers.lock().unwrap().push(peer);
                self.log(&format!("🔗 Connected → :{}", peer_port));

                let event_tx = self.event_tx.clone();
                let from = addr.clone();
                thread::spawn(move || {
                    let reader = BufReader::new(stream);
                    for line in reader.lines() {
                        let line = match line { Ok(l) => l, Err(_) => break };
                        if line.trim().is_empty() { continue; }
                        if let Ok(msg) = serde_json::from_str::<Message>(&line) {
                            event_tx.send(NodeEvent::InboundMessage {
                                from: from.clone(),
                                msg,
                            }).ok();
                        }
                    }
                });
            }
            Err(e) => {
                self.log(&format!("⚠  Cannot reach :{} — {}", peer_port, e));
            }
        }
    }

    fn start_miner(&self) {
        let node_id    = self.id.clone();
        let difficulty = self.difficulty;
        let blockchain = self.blockchain.clone();
        let mempool    = self.mempool.clone();
        let event_tx   = self.event_tx.clone();
        let reset      = self.reset_mining.clone();

        thread::spawn(move || {
            crate::miner::run_miner(node_id, difficulty, blockchain, mempool, event_tx, reset);
        });
    }

    fn start_tx_injector(&self, interval_secs: u64) {
        let event_tx = self.event_tx.clone();
        thread::spawn(move || {
            let wallets = ["Alice", "Bob", "Charlie", "Dave", "Eve", "Frank"];
            let mut rng = rand::thread_rng();
            loop {
                thread::sleep(Duration::from_secs(interval_secs));
                let si = rng.gen_range(0..wallets.len());
                let mut ri = rng.gen_range(0..wallets.len());
                while ri == si { ri = rng.gen_range(0..wallets.len()); }
                let amount = (rng.gen_range(0.001_f64..10.0) * 1000.0).round() / 1000.0;
                let tx = Transaction::new(wallets[si], wallets[ri], amount);
                event_tx.send(NodeEvent::AddTransaction(tx)).ok();
            }
        });
    }

    fn start_status_printer(&self) {
        let blockchain = self.blockchain.clone();
        let mempool    = self.mempool.clone();
        let peers      = self.peers.clone();
        let node_id    = self.id.clone();
        let color_idx  = self.color_idx;

        thread::spawn(move || {
            loop {
                thread::sleep(Duration::from_secs(5));
                let (height, tip) = {
                    let bc = blockchain.lock().unwrap();
                    (bc.height(), bc.last_block().short_hash().to_string())
                };
                let mem_size   = mempool.lock().unwrap().size();
                let peer_count = peers.lock().unwrap().len();
                let prefix     = format!("[{}]", node_id);
                println!(
                    "{} 📊 height={} tip=[{}] peers={} mempool={}",
                    colorize(&prefix, color_idx),
                    height, tip, peer_count, mem_size
                );
            }
        });
    }

    fn broadcast(&self, msg: &Message) {
        let peers = self.peers.lock().unwrap();
        for peer in peers.iter() {
            peer.send(msg);
        }
    }

    fn event_loop(mut self) {
        loop {
            let event = match self.event_rx.recv() {
                Ok(e)  => e,
                Err(_) => break,
            };
            match event {
                NodeEvent::BlockMined(block)            => self.on_block_mined(block),
                NodeEvent::InboundMessage { from, msg } => self.on_message(from, msg),
                NodeEvent::AddTransaction(tx)           => self.on_add_transaction(tx),
            }
        }
    }

    fn on_block_mined(&mut self, block: Block) {
        let hash = block.hash.clone();

        if self.seen_blocks.contains(&hash) {
            self.reset_mining.store(true, Ordering::SeqCst);
            return;
        }

        let added = self.blockchain.lock().unwrap().add_block(block.clone());

        if added {
            self.seen_blocks.insert(hash);

            let ids: Vec<String> = block.transactions.iter().map(|t| t.id.clone()).collect();
            self.mempool.lock().unwrap().remove_committed(&ids);

            let height = self.blockchain.lock().unwrap().height();
            self.log(&format!(
                "⛏  Mined ✓  #{} [{}] txs={} nonce={}  (chain height={})",
                block.index, block.short_hash(), block.transactions.len(), block.nonce, height
            ));

            self.broadcast(&Message::NewBlock { block });
        } else {
            self.log(&format!(
                "⚙  Stale block #{} discarded — restarting miner",
                block.index
            ));
        }

        self.reset_mining.store(true, Ordering::SeqCst);
    }

    fn on_message(&mut self, from: String, msg: Message) {
        match msg {
            Message::Hello { node_id, port } => {
                self.log(&format!("👋 Hello from {} (port {})", node_id, port));
            }

            Message::NewBlock { block } => {
                let hash = block.hash.clone();
                if self.seen_blocks.contains(&hash) { return; }
                self.seen_blocks.insert(hash.clone());

                let added = self.blockchain.lock().unwrap().add_block(block.clone());

                if added {
                    let ids: Vec<String> = block.transactions.iter().map(|t| t.id.clone()).collect();
                    self.mempool.lock().unwrap().remove_committed(&ids);

                    let from_short = from.get(..from.len().min(21)).unwrap_or(&from);
                    self.log(&format!(
                        "📦 Accepted #{} [{}] from {}",
                        block.index, block.short_hash(), from_short
                    ));

                    self.reset_mining.store(true, Ordering::SeqCst);
                    self.broadcast(&Message::NewBlock { block });
                } else {
                    let our_height = self.blockchain.lock().unwrap().height();
                    if block.index > our_height {
                        self.log(&format!(
                            "⚠  Fork! Peer block #{} > our height {}. Requesting chain...",
                            block.index, our_height
                        ));
                        self.broadcast(&Message::RequestChain);
                    }
                }
            }

            Message::NewTransaction { tx } => {
                if self.seen_txs.contains(&tx.id) { return; }
                let added = self.mempool.lock().unwrap().add(tx.clone());
                if added {
                    self.seen_txs.insert(tx.id.clone());
                    self.log(&format!("💸 TX  {}", tx));
                    self.broadcast(&Message::NewTransaction { tx });
                }
            }

            Message::RequestChain => {
                let chain = self.blockchain.lock().unwrap().chain.clone();
                let from_short = from.get(..from.len().min(21)).unwrap_or(&from);
                self.log(&format!(
                    "📤 Sending chain (height={}) to {}",
                    chain.len().saturating_sub(1), from_short
                ));
                self.broadcast(&Message::SendChain { chain });
            }

            Message::SendChain { chain } => {
                let new_height = chain.len().saturating_sub(1);
                let our_height = self.blockchain.lock().unwrap().height() as usize;
                let replaced   = self.blockchain.lock().unwrap().replace_chain(chain.clone());

                if replaced {
                    let committed: Vec<String> = chain.iter()
                        .flat_map(|b| b.transactions.iter().map(|t| t.id.clone()))
                        .collect();
                    self.mempool.lock().unwrap().remove_committed(&committed);

                    self.log(&format!(
                        "🔄 Chain replaced  {} → {} blocks",
                        our_height, new_height
                    ));
                    self.reset_mining.store(true, Ordering::SeqCst);
                }
            }

            Message::Ping => { self.broadcast(&Message::Pong); }
            Message::Pong => {}
        }
    }

    fn on_add_transaction(&mut self, tx: Transaction) {
        if self.seen_txs.contains(&tx.id) { return; }
        let added = self.mempool.lock().unwrap().add(tx.clone());
        if added {
            self.seen_txs.insert(tx.id.clone());
            self.log(&format!("💸 TX  {}", tx));
            self.broadcast(&Message::NewTransaction { tx });
        }
    }
}
