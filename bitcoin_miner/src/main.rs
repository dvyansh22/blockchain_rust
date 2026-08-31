mod block;
mod difficulty;
mod hash;
mod miner;

use chrono::Utc;
use clap::Parser;
use colored::Colorize;

use block::BlockHeader;
use difficulty::{count_leading_zero_bits, make_target};
use hash::hash_to_display_hex;


#[derive(Parser, Debug)]
#[command(
    name = "bitcoin_miner",
    about = "⛏  Simplified Bitcoin Miner — Proof-of-Work Demo in Rust",
    version = "0.1.0",
    long_about = None
)]
struct Args {
    /// Number of leading zero bits required in the hash (difficulty).
    /// Higher = harder. Typical range: 16–28 for quick demos.
    #[arg(short, long, default_value_t = 20)]
    difficulty: u8,

    /// How many hashes to compute between each progress update.
    #[arg(short, long, default_value_t = 200_000)]
    progress_interval: u64,

    /// Hex string for the previous block hash (64 hex chars = 32 bytes).
    /// Defaults to a well-known Genesis-like hash if not provided.
    #[arg(long)]
    prev_hash: Option<String>,
}

fn main() {
    let args = Args::parse();

    print_banner();

    // ── Build the block header ──────────────────────────────────────────────

    // Previous block hash — use supplied value or a hard-coded demo hash
    let prev_block_hash: [u8; 32] = match &args.prev_hash {
        Some(hex_str) => {
            let bytes = hex::decode(hex_str).unwrap_or_else(|_| {
                eprintln!("{}", "Invalid --prev-hash hex string. Using default.".yellow());
                vec![0u8; 32]
            });
            if bytes.len() != 32 {
                eprintln!("{}", "prev-hash must be exactly 32 bytes (64 hex chars). Using default.".yellow());
                [0u8; 32]
            } else {
                bytes.try_into().unwrap()
            }
        }
        None => {
            // Bitcoin genesis block's previous hash (all zeros)
            [0u8; 32]
        }
    };

    // Simulated Merkle root (SHA256 of "Antigravity Bitcoin Miner Demo Block")
    // In a real miner this is computed from the transaction set.
    let merkle_root: [u8; 32] = {
        use sha2::{Digest, Sha256};
        let h = Sha256::digest(b"Antigravity Bitcoin Miner Demo Block");
        h.into()
    };

    let timestamp = Utc::now().timestamp() as u32;
    // Build a direct 256-bit target: first N bits are 0, rest are 0xFF
    let target = make_target(args.difficulty);
    // Store a human-readable nBits placeholder in the header (not used for hashing in this demo)
    let bits: u32 = 0x1d00ffff; // Bitcoin mainnet genesis nBits value (for display only)

    let mut header = BlockHeader::new(1, prev_block_hash, merkle_root, timestamp, bits);

    // ── Print pre-mining info ───────────────────────────────────────────────
    println!("{}", "━".repeat(60).bright_black());
    println!(
        "  {} {}",
        "Difficulty".bold(),
        format!("{} leading zero bits", args.difficulty).cyan()
    );
    println!(
        "  {} {}",
        "Target".bold(),
        format!("{}...{}",
            hex::encode(&target[..4]),
            hex::encode(&target[28..32])
        ).dimmed()
    );
    println!(
        "  {} {}",
        "Timestamp".bold(),
        timestamp.to_string().dimmed()
    );
    println!("{}", "━".repeat(60).bright_black());
    println!();

    println!(
        "{}",
        "Starting mining loop...".bold().bright_yellow()
    );
    println!();

    // ── Mine ────────────────────────────────────────────────────────────────
    let result = miner::mine(
        &mut header,
        &target,
        args.progress_interval,
        |hashes, mhs, elapsed, partial_hash| {
            println!(
                "  {} {:>13} │ {} {:>8.3} MH/s │ {} {:>8} │ {} {}…",
                "🔄 Nonce:".bright_black(),
                format_number(hashes).cyan(),
                "Rate:".bright_black(),
                mhs.to_string().yellow(),
                "Time:".bright_black(),
                elapsed.dimmed(),
                "Hash:".bright_black(),
                partial_hash.bright_black(),
            );
        },
    );

    // ── Print result ────────────────────────────────────────────────────────
    println!();
    match result {
        Some(res) => {
            header.nonce = res.nonce;
            let hash_display = hash_to_display_hex(&res.hash);
            let leading_zeros = count_leading_zero_bits(&res.hash);

       
            println!(
                "  {}",
                "  BLOCK MINED SUCCESSFULLY!".bold().bright_green()
            );
  
            println!();
            println!("{}", "  ┌─ Block Header ─────────────────────────────────────────┐".bright_black());
            println!("{}", header.display().split('\n').map(|l| format!("  │ {}", l)).collect::<Vec<_>>().join("\n"));
            println!("{}", "  └────────────────────────────────────────────────────────┘".bright_black());
            println!();
            println!("{}", "  ┌─ Mining Result ─────────────────────────────────────────┐".bright_black());
            println!(
                "  │  {} {}",
                "Hash (display):".bold(),
                hash_display.bright_cyan()
            );
            println!(
                "  │  {} {}",
                "Hash (raw):    ".bold(),
                hex::encode(res.hash).bright_cyan()
            );
            println!(
                "  │  {} {}",
                "Leading zeros: ".bold(),
                format!("{} bits", leading_zeros).bright_yellow()
            );
            println!(
                "  │  {} {}",
                "Winning nonce: ".bold(),
                format_number(res.nonce as u64).bright_white()
            );
            println!(
                "  │  {} {}",
                "Total hashes:  ".bold(),
                format_number(res.total_hashes).bright_white()
            );
            println!(
                "  │  {} {}",
                "Elapsed time:  ".bold(),
                format!("{:.3}s", res.elapsed.as_secs_f64()).bright_white()
            );
            println!(
                "  │  {} {}",
                "Hashrate:      ".bold(),
                format!("{:.3} MH/s", res.hashrate / 1_000_000.0).bright_white()
            );
            println!("{}", "  └────────────────────────────────────────────────────────┘".bright_black());
            println!();
        }
        None => {
            println!(
                "{}",
                "  ❌  Nonce space exhausted (0..2^32) without finding a valid hash.".bold().red()
            );
            println!(
                "{}",
                "     Try a lower --difficulty value, or update the timestamp/merkle-root.".dimmed()
            );
        }
    }
}

/// Print a stylized ASCII-art banner for the miner.
fn print_banner() {
    println!();
    println!();
    println!(
        "  {}  {}",
        "⛏  Simplified Bitcoin Miner".bold().bright_white(),
        "[ Rust Edition ]".dimmed()
    );
    println!(
        "  {}",
        "  Proof-of-Work via Double-SHA256".bright_black()
    );
    println!();
}

/// Format a large number with comma separators for readability.
fn format_number(n: u64) -> String {
    let s = n.to_string();
    let mut result = String::new();
    for (i, c) in s.chars().rev().enumerate() {
        if i > 0 && i % 3 == 0 {
            result.push(',');
        }
        result.push(c);
    }
    result.chars().rev().collect()
}
