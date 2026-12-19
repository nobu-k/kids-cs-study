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
