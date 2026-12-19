// The code below runs the tests and prints the results.
use std::fmt::Debug;
use std::panic::{self, AssertUnwindSafe};
use std::sync::Mutex;

#[track_caller]
fn check_equal<T: PartialEq + Debug>(what: &str, actual: T, expected: T) {
    if actual != expected {
        panic!("{what}:\n  expected {expected:?}\n  got      {actual:?}");
    }
}

#[track_caller]
fn check_panics(what: &str, action: impl FnOnce()) {
    if panic::catch_unwind(AssertUnwindSafe(action)).is_ok() {
        panic!("{what}: expected a panic");
    }
}

/// Calls `run` for inputs that get larger, and checks the result for the last one.
/// The page shows the times, and how long it takes if the last one never finishes.
#[track_caller]
fn check_finishes<T: PartialEq + Debug>(
    name: &str,
    sizes: &[usize],
    run: impl Fn(usize) -> T,
    expected: T,
) {
    let mut last = None;
    for &size in sizes {
        println!("@try\t{name}\t{size}");
        let start = std::time::Instant::now();
        let result = std::hint::black_box(run(std::hint::black_box(size)));
        println!("@time\t{:.4}", 1000.0 * start.elapsed().as_secs_f64());
        last = Some((size, result));
    }
    let (size, result) = last.expect("at least one size");
    check_equal(&format!("the result for {size} {name}"), result, expected);
}

/// Shows a picture on the page. Several pictures in a test are an animation.
///
/// Each character of a row is a cell. The digits 0 to 9 are gray, from black to white.
/// The letters r, g, b, y, o, p, c and m are colors, # is the color of the text, and
/// everything else is empty.
fn show_picture<Row: AsRef<str>>(caption: &str, rows: &[Row]) {
    let rows: Vec<&str> = rows.iter().map(AsRef::as_ref).collect();
    println!("@picture\t{caption}\t{}", rows.join("/"));
}

/// Runs the given test functions.
macro_rules! run_tests {
    ($($test:ident),* $(,)?) => {
        run_all(&[$((stringify!($test), $test as fn())),*])
    };
}
use run_tests;

/// Describes the last panic.
static FAILURE: Mutex<String> = Mutex::new(String::new());

fn run_all(tests: &[(&str, fn())]) {
    panic::set_hook(Box::new(|info| {
        let message = info.payload_as_str().unwrap_or("panic");
        let line = info.location().map_or(0, |location| location.line());
        *FAILURE.lock().unwrap() = format!("{message}\n  line {line}");
    }));
    let mut passed = 0;
    for (name, test) in tests {
        let name = name.trim_start_matches("test_").replace('_', " ");
        if panic::catch_unwind(test).is_ok() {
            println!("ok    {name}");
            passed += 1;
        } else {
            println!("FAIL  {name}");
            for line in FAILURE.lock().unwrap().lines() {
                println!("      {line}");
            }
        }
    }
    if passed < tests.len() {
        println!("\n{passed} of {} tests passed.", tests.len());
        std::process::exit(1);
    }
    println!("\nAll {passed} tests passed.");
}
