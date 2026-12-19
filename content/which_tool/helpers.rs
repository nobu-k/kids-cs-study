/// Checks that `action` takes less than a second.
#[track_caller]
fn check_fast(what: &str, action: impl FnOnce()) {
    let start = std::time::Instant::now();
    action();
    let seconds = start.elapsed().as_secs_f64();
    if seconds > 1.0 {
        panic!("{what} takes {seconds:.1} seconds.\n  There is a way that takes only a moment.");
    }
}

/// Returns the numbers from 0 up to `count` - 1 in an order that looks random.
fn scrambled(count: u32) -> Vec<u32> {
    (0..u64::from(count))
        .map(|i| ((i * 7919 + 4242) % u64::from(count)) as u32)
        .collect()
}
