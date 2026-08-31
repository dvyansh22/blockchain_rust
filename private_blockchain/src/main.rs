mod blockchain;
mod miner;
mod network;
mod node;

use std::thread;
use std::time::Duration;

use clap::Parser;
use colored::Colorize;

use node::{colorize, Node};

#[derive(Parser, Debug)]
#[command(
    name    = "private_blockchain",
    version = "0.1.0",
    about   = "⛓  Local Private Blockchain Network Simulation in Rust",
)]
struct Args {
    #[arg(short, long, default_value_t = 3,
          value_parser = clap::value_parser!(u8).range(2..=8))]
    nodes: u8,

    #[arg(short, long, default_value_t = 16)]
    difficulty: u32,

    #[arg(short, long, default_value_t = 3)]
    tx_interval: u64,
}

fn main() {
    let args = Args::parse();

    print_banner();

    let base_port: u16 = 7001;
    let ports: Vec<u16> = (0..args.nodes as u16).map(|i| base_port + i).collect();

    println!("{}", "━".repeat(72).bright_black());
    println!(
        "  {}   nodes={}  ports={}  difficulty={}  tx-interval={}s",
        "Network config:".bold(),
        args.nodes.to_string().bright_cyan(),
        ports.iter().map(|p| p.to_string()).collect::<Vec<_>>().join(", ").bright_cyan(),
        args.difficulty.to_string().bright_yellow(),
        args.tx_interval.to_string().bright_green(),
    );
    println!("{}", "━".repeat(72).bright_black());
    println!();

    let mut handles = vec![];

    for i in 0..args.nodes as usize {
        let node_id    = format!("node-{}", i + 1);
        let port       = ports[i];
        let all_ports  = ports.clone();
        let difficulty = args.difficulty;
        let tx_int     = args.tx_interval;
        let color_idx  = i;

        let handle = thread::spawn(move || {
            let node = Node::new(node_id, port, difficulty, color_idx);
            node.start(all_ports, tx_int);
        });

        handles.push(handle);

        thread::sleep(Duration::from_millis(150));
    }

    thread::sleep(Duration::from_millis(300));
    println!();
    println!("{}", "━".repeat(72).bright_black());
    print_node_legend(args.nodes as usize, &ports);
    println!(
        "  {}  {}",
        "Blockchain network is live.".bold().bright_white(),
        "Press Ctrl+C to stop.".dimmed()
    );
    println!("{}", "━".repeat(72).bright_black());
    println!();

    for handle in handles {
        handle.join().ok();
    }
}

fn print_banner() {
    println!();
    println!("{}", "  ╔══════════════════════════════════════════════════════════════════════╗".bright_blue());
    println!("{}", "  ║       ⛓  LOCAL PRIVATE BLOCKCHAIN NETWORK — RUST EDITION            ║".bright_blue());
    println!("{}", "  ║   TCP P2P  ·  Double-SHA256 PoW  ·  Gossip  ·  Nakamoto Consensus   ║".bright_blue());
    println!("{}", "  ╚══════════════════════════════════════════════════════════════════════╝".bright_blue());
    println!();
}

fn print_node_legend(n: usize, ports: &[u16]) {
    println!("  {}", "Node Legend:".bold());
    for i in 0..n {
        let label = format!("    node-{}  port:{}", i + 1, ports[i]);
        println!("{}", colorize(&label, i));
    }
    println!();
}
