// The code below measures the times. The page draws a chart from the lines that
// begin with "@".

/// Calls `action` and returns how long that takes.
fn time_of<T>(action: impl FnOnce() -> T) -> std::time::Duration {
    let start = std::time::Instant::now();
    // Without black_box, the compiler could leave out a calculation whose result
    // is not used.
    std::hint::black_box(action());
    start.elapsed()
}

/// Returns `count` numbers. They look random, but are the same each time.
fn random_numbers(count: usize) -> Vec<i64> {
    let mut state = count as u64 + 1;
    let mut next = || {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (state >> 33) as i64 % 1000000
    };
    (0..count).map(|_| next()).collect()
}

/// A name, and a function that gets the size and returns the time it has measured.
type Case = (&'static str, fn(usize) -> std::time::Duration);

/// Measures each of the `cases` with each of the `sizes`. The page also estimates the
/// times for much larger sizes, unless the program has printed "@bounded" before.
fn measure(title: &str, x_label: &str, sizes: &[usize], cases: &[Case]) {
    println!("@chart\t{title}\t{x_label}");
    for (name, case) in cases {
        for &size in sizes {
            // Other programs can disturb the measurement, so take the best of three.
            let best = (0..3).map(|_| case(size)).min().unwrap_or_default();
            let milliseconds = best.as_secs_f64() * 1000.0;
            println!("@point\t{name}\t{size}\t{milliseconds:.4}");
            if milliseconds > 200.0 && Some(&size) != sizes.last() {
                println!("{name}: stopped at {size}, because more would take too long.");
                break;
            }
        }
    }
}

fn main() {
    measure_all();
}
