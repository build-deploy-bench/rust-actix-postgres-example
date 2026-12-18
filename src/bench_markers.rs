//! The runtime markers that the benchmark parsers read (see BENCH.md).
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};

static START_MS: AtomicU64 = AtomicU64::new(0);
static LISTENING_MS: AtomicU64 = AtomicU64::new(0);
static REPRINTED: AtomicBool = AtomicBool::new(false);

/// Prints `::bench::start`: the start of app boot. The binary is the whole start command.
pub fn start() {
    let ms = epoch_ms();
    START_MS.store(ms, Ordering::Relaxed);
    println!("::bench::start {ms}");
}

/// Prints `::bench::listening`: the port accepts connections.
pub fn listening() {
    let ms = epoch_ms();
    LISTENING_MS.store(ms, Ordering::Relaxed);
    println!("::bench::listening {ms}");
}

/// Workaround: Railway sometimes drops the first lines that a container prints, the markers included. The first
/// /version request comes after the app is up, and Railway keeps lines printed that late, so the handler calls this
/// to print both markers again with their original times. The parsers use the first copy of each marker.
pub fn reprint_once() {
    if !REPRINTED.swap(true, Ordering::Relaxed) {
        println!("::bench::start {}", START_MS.load(Ordering::Relaxed));
        println!(
            "::bench::listening {}",
            LISTENING_MS.load(Ordering::Relaxed)
        );
    }
}

fn epoch_ms() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("system clock is before 1970")
        .as_millis() as u64
}
