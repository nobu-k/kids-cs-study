#[track_caller]
fn check(centers: &[Point], point: Point, expected: usize) {
    let what = format!("nearest_center(&{centers:?}, {point:?})");
    check_equal(&what, nearest_center(centers, point), expected);
}

fn test_the_example() {
    check(&[(2.0, 2.0), (8.0, 5.0)], (3.0, 1.0), 0);
    check(&[(2.0, 2.0), (8.0, 5.0)], (7.0, 7.0), 1);
}

fn test_exactly_at_a_center() {
    check(&[(2.0, 2.0), (8.0, 5.0), (4.0, 9.0)], (4.0, 9.0), 2);
}

fn test_a_diagonal() {
    check(&[(5.0, 0.0), (3.0, 3.0)], (0.0, 0.0), 1);
}

fn main() {
    run_tests![test_the_example, test_exactly_at_a_center, test_a_diagonal];
}
