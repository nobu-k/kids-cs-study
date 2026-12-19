#[track_caller]
fn check(weights: &[u64], days: usize, expected: u64) {
    check_equal(
        &format!("smallest_truck(&{weights:?}, {days})"),
        smallest_truck(weights, days),
        expected,
    );
}

fn test_three_days() {
    check(&[3, 2, 2, 4, 1, 4], 3, 6);
}

fn test_one_day() {
    check(&[3, 2, 2, 4, 1, 4], 1, 16);
}

fn test_more_days_than_packages() {
    check(&[3, 2, 4], 10, 4);
}

fn test_the_heaviest_package_decides() {
    check(&[1, 9, 1], 2, 10);
    check(&[1, 9, 1], 3, 9);
}

fn test_ten_packages() {
    check(&[1, 2, 3, 4, 5, 6, 7, 8, 9, 10], 5, 15);
}

fn test_one_package() {
    check(&[7], 1, 7);
}

fn test_many_packages() {
    let weights: Vec<u64> = (0..10_000).map(|i| i * 7919 % 1000 + 1).collect();
    check_fast("10000 packages in 5 days", || {
        std::hint::black_box(smallest_truck(&weights, 5));
    });
    let capacity = smallest_truck(&weights, 5);
    check_equal(
        "the truck is fast enough",
        days_needed(&weights, capacity) <= 5,
        true,
    );
    check_equal(
        "a smaller truck is fast enough",
        days_needed(&weights, capacity - 1) <= 5,
        false,
    );
}

fn main() {
    run_tests![
        test_three_days,
        test_one_day,
        test_more_days_than_packages,
        test_the_heaviest_package_decides,
        test_ten_packages,
        test_one_package,
        test_many_packages,
    ];
}
