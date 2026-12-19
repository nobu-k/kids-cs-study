/// Like check_equal, but for numbers that may be a tiny bit off.
#[track_caller]
fn check_close(what: &str, actual: f64, expected: f64) {
    if actual.is_nan() || (actual - expected).abs() > 0.000001 {
        check_equal(what, actual, expected);
    }
}
