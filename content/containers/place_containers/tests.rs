#[track_caller]
fn check(needs: &[u32], rooms: &[u32], expected: Vec<Option<usize>>) {
    let what = format!("place_containers(&{needs:?}, &{rooms:?})");
    check_equal(&what, place_containers(needs, rooms), expected);
}

fn test_the_example() {
    check(
        &[3, 4, 5, 4],
        &[8, 8],
        vec![Some(0), Some(0), Some(1), None],
    );
}

fn test_the_largest_ones_first() {
    check(
        &[5, 4, 4, 3],
        &[8, 8],
        vec![Some(0), Some(1), Some(1), Some(0)],
    );
}

fn test_a_small_one_still_fits() {
    check(&[7, 7, 1], &[7, 2], vec![Some(0), None, Some(1)]);
}

fn test_no_computers() {
    check(&[1], &[], vec![None]);
}

fn test_no_containers() {
    check(&[], &[8], vec![]);
}

fn main() {
    run_tests![
        test_the_example,
        test_the_largest_ones_first,
        test_a_small_one_still_fits,
        test_no_computers,
        test_no_containers,
    ];
}
