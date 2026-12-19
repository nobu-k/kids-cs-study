#[track_caller]
fn check(size: usize, expected: Option<usize>, expected_holes: &[Hole]) {
    let mut holes = vec![(10, 5), (30, 20), (70, 8)];
    let what = format!("allocate(&mut vec![(10, 5), (30, 20), (70, 8)], {size})");
    check_equal(&what, allocate(&mut holes, size), expected);
    check_equal("the holes after that", holes, expected_holes.to_vec());
}

fn test_the_second_hole() {
    check(12, Some(30), &[(10, 5), (42, 8), (70, 8)]);
}

fn test_the_first_hole() {
    check(3, Some(10), &[(13, 2), (30, 20), (70, 8)]);
}

fn test_a_hole_is_used_up() {
    check(5, Some(10), &[(30, 20), (70, 8)]);
    check(20, Some(30), &[(10, 5), (70, 8)]);
}

fn test_no_hole_is_large_enough() {
    check(21, None, &[(10, 5), (30, 20), (70, 8)]);
}

fn main() {
    run_tests![
        test_the_second_hole,
        test_the_first_hole,
        test_a_hole_is_used_up,
        test_no_hole_is_large_enough,
    ];
}
