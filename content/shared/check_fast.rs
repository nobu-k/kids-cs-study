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

