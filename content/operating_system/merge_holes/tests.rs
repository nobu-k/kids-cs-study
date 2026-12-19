#[track_caller]
fn check(holes: &[Hole], expected: &[Hole]) {
    let what = format!("merge_holes(&{holes:?})");
    check_equal(&what, merge_holes(holes), expected.to_vec());
}

fn test_two_pairs() {
    let holes = [(10, 5), (15, 15), (40, 10), (50, 2)];
    check(&holes, &[(10, 20), (40, 12)]);
}

fn test_three_in_a_row() {
    check(&[(0, 5), (5, 5), (10, 5)], &[(0, 15)]);
}

fn test_no_neighbors() {
    check(&[(0, 5), (6, 5)], &[(0, 5), (6, 5)]);
    check(&[], &[]);
}

fn main() {
    run_tests![test_two_pairs, test_three_in_a_row, test_no_neighbors];
}
