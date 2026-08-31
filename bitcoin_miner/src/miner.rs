use std::time::{Duration, Instant};

use crate::block::BlockHeader;
use crate::difficulty::meets_target;
use crate::hash::double_sha256;

/// The result returned when a valid block is found.
#[derive(Debug)]
pub struct MineResult {
    /// The winning nonce value
    pub nonce: u32,
    /// The double-SHA256 hash that met the target
    pub hash: [u8; 32],
    /// Total wall-clock time taken to find the solution
    pub elapsed: Duration,
    /// Total number of hashes computed (= nonce + 1)
    pub total_hashes: u64,
    /// Average hashrate in hashes per second
    pub hashrate: f64,
}

/// Live mining statistics printed periodically to the terminal.
#[allow(dead_code)]
pub struct MinerStats {
    pub start_time: Instant,
    pub hashes_done: u64,
}

impl MinerStats {
    pub fn new() -> Self {
        Self {
            start_time: Instant::now(),
            hashes_done: 0,
        }
    }

    /// Returns the current hashrate in MH/s (megahashes per second).
    pub fn hashrate_mhs(&self) -> f64 {
        let elapsed = self.start_time.elapsed().as_secs_f64();
        if elapsed < 1e-9 {
            return 0.0;
        }
        (self.hashes_done as f64) / elapsed / 1_000_000.0
    }

    /// Returns elapsed time as a human-readable string.
    pub fn elapsed_str(&self) -> String {
        let secs = self.start_time.elapsed().as_secs_f64();
        if secs < 60.0 {
            format!("{:.2}s", secs)
        } else {
            format!("{:.0}m {:.1}s", secs / 60.0, secs % 60.0)
        }
    }
}

/// The main mining function. Iterates over nonce values from 0 to u32::MAX,
/// computing the double-SHA256 of the serialized block header at each step.
///
/// Prints live progress every `progress_interval` hashes.
///
/// # Returns
/// - `Some(MineResult)` if a valid nonce is found
/// - `None` if the entire 32-bit nonce space is exhausted without a solution
///   (this means the difficulty is set too high for this timestamp + data combo)
pub fn mine(
    header: &mut BlockHeader,
    target: &[u8; 32],
    progress_interval: u64,
    on_progress: impl Fn(u64, f64, &str, &str),
) -> Option<MineResult> {
    let stats = MinerStats::new();

    for nonce in 0u32..=u32::MAX {
        header.nonce = nonce;
        let header_bytes = header.to_bytes();
        let hash = double_sha256(&header_bytes);

        if meets_target(&hash, target) {
            let elapsed = stats.start_time.elapsed();
            let total_hashes = nonce as u64 + 1;
            let elapsed_secs = elapsed.as_secs_f64();
            let hashrate = if elapsed_secs > 1e-9 {
                total_hashes as f64 / elapsed_secs
            } else {
                0.0
            };

            return Some(MineResult {
                nonce,
                hash,
                elapsed,
                total_hashes,
                hashrate,
            });
        }

        // Periodic progress update (every `progress_interval` hashes)
        if (nonce as u64 + 1) % progress_interval == 0 {
            let hashes_so_far = nonce as u64 + 1;
            let elapsed_secs = stats.start_time.elapsed().as_secs_f64();
            let mhs = if elapsed_secs > 1e-9 {
                hashes_so_far as f64 / elapsed_secs / 1_000_000.0
            } else {
                0.0
            };

            let elapsed_str = {
                let s = elapsed_secs;
                if s < 60.0 {
                    format!("{:.2}s", s)
                } else {
                    format!("{:.0}m {:.1}s", s / 60.0, s % 60.0)
                }
            };
            let hash_hex = hex::encode(&hash[..4]); // show first 4 bytes for progress
            on_progress(hashes_so_far, mhs, &elapsed_str, &hash_hex);
        }
    }

    None // Nonce space exhausted — increase timestamp or change merkle root
}
