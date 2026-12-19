#[track_caller]
fn check(temperatures: &[i32], days: usize, expected: &[i32]) {
    check_equal(
        &format!("hottest({temperatures:?}, {days})"),
        hottest(temperatures, days),
        expected.to_vec(),
    );
}

fn test_the_example() {
    check(&[21, 25, 19, 18, 22, 20, 17], 3, &[25, 25, 22, 22, 22]);
}

fn test_periods_of_one_day() {
    check(&[3, 1, 2], 1, &[3, 1, 2]);
}

fn test_one_period() {
    check(&[3, 1, 4, 1], 4, &[4]);
}

fn test_it_gets_hotter() {
    check(&[1, 2, 3, 4], 2, &[2, 3, 4]);
}

fn test_it_gets_colder() {
    check(&[4, 3, 2, 1], 2, &[4, 3, 2]);
}

fn test_equal_temperatures() {
    check(&[5, 5, 1, 5, 5], 2, &[5, 5, 5, 5]);
}

fn test_below_zero() {
    check(&[-3, -5, -8, -1], 2, &[-3, -5, -1]);
}

fn test_periods_of_many_years() {
    let numbers = scrambled(400_000);
    let temperatures: Vec<i32> = numbers.into_iter().map(|number| number as i32).collect();
    check_fast(
        "hottest with 400,000 days and periods of 100,000 days",
        || {
            let lowest = hottest(&temperatures, 100_000).into_iter().min();
            check_equal("the lowest one of the results", lowest, Some(399_982));
        },
    );
}

fn main() {
    run_tests![
        test_the_example,
        test_periods_of_one_day,
        test_one_period,
        test_it_gets_hotter,
        test_it_gets_colder,
        test_equal_temperatures,
        test_below_zero,
        test_periods_of_many_years,
    ];
}
