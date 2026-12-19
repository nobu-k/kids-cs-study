#[track_caller]
fn check(counts: &[f64], first: f64, width: f64, low: f64, high: f64, expected: f64) {
    let what = format!("estimate_rows(&{counts:?}, {first:?}, {width:?}, {low:?}, {high:?})");
    check_close(
        &what,
        estimate_rows(counts, first, width, low, high),
        expected,
    );
}

fn test_half_of_two_buckets() {
    check(&[400.0, 1000.0], 1800.0, 100.0, 1850.0, 1950.0, 700.0);
}

fn test_everything() {
    check(
        &[400.0, 1000.0, 50.0],
        1800.0,
        100.0,
        1800.0,
        2100.0,
        1450.0,
    );
}

fn test_a_small_part_of_one_bucket() {
    check(&[400.0, 1000.0], 1800.0, 100.0, 1910.0, 1920.0, 100.0);
}

fn test_outside() {
    check(&[400.0, 1000.0], 1800.0, 100.0, 2500.0, 2600.0, 0.0);
}

fn main() {
    run_tests![
        test_half_of_two_buckets,
        test_everything,
        test_a_small_part_of_one_bucket,
        test_outside,
    ];
}
