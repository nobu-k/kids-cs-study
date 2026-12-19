#[track_caller]
fn check(seconds_for_1000: f64, seconds_for_2000: f64, photos: usize, expected: f64) {
    check_equal(
        &format!("waiting_time({seconds_for_1000}, {seconds_for_2000}, {photos})"),
        waiting_time(seconds_for_1000, seconds_for_2000, photos),
        expected,
    );
}

fn test_the_two_measured_times() {
    check(1.0, 4.0, 1000, 1.0);
    check(1.0, 4.0, 2000, 4.0);
}

fn test_the_next_photos_take_4_times_as_long() {
    check(1.0, 4.0, 4000, 16.0);
    check(1.0, 4.0, 8000, 64.0);
}

fn test_the_64000_photos_take_more_than_an_hour() {
    check(1.0, 4.0, 64000, 4096.0);
}

fn test_a_program_that_takes_2_times_as_long() {
    check(1.0, 2.0, 4000, 4.0);
    check(3.0, 6.0, 8000, 24.0);
    check(1.0, 2.0, 64000, 64.0);
}

fn test_a_program_that_always_takes_the_same_time() {
    check(5.0, 5.0, 64000, 5.0);
}

fn test_a_fast_computer() {
    check(0.5, 2.0, 4000, 8.0);
    check(0.25, 0.5, 8000, 2.0);
}

fn test_a_million_photos_take_12_days() {
    check(1.0, 4.0, 1024000, 1048576.0);
}

fn test_with_a_better_program_they_take_17_minutes() {
    check(1.0, 2.0, 1024000, 1024.0);
}

fn main() {
    run_tests![
        test_the_two_measured_times,
        test_the_next_photos_take_4_times_as_long,
        test_the_64000_photos_take_more_than_an_hour,
        test_a_program_that_takes_2_times_as_long,
        test_a_program_that_always_takes_the_same_time,
        test_a_fast_computer,
        test_a_million_photos_take_12_days,
        test_with_a_better_program_they_take_17_minutes,
    ];
}
