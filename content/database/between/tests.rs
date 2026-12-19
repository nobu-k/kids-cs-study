#[track_caller]
fn check(low: u32, high: u32, expected: &[u32]) {
    let prices = [5, 7, 12, 30, 30, 99];
    let what = format!("between(&{prices:?}, {low}, {high})");
    check_equal(&what, between(&prices, low, high), expected);
}

fn test_the_example() {
    check(10, 50, &[12, 30, 30]);
}

fn test_the_limits_belong_to_it() {
    check(7, 30, &[7, 12, 30, 30]);
    check(5, 5, &[5]);
}

fn test_nothing_fits() {
    check(13, 29, &[]);
    check(100, 200, &[]);
}

fn test_it_is_fast() {
    let prices: Vec<u32> = (0..2000000).step_by(2).collect();
    check_fast("asking 10000 questions about a million prices", || {
        for low in (0..1000000).step_by(100) {
            check_equal(
                "the number of prices",
                between(&prices, low, low + 10).len(),
                6,
            );
        }
    });
}

fn main() {
    run_tests![
        test_the_example,
        test_the_limits_belong_to_it,
        test_nothing_fits,
        test_it_is_fast,
    ];
}
