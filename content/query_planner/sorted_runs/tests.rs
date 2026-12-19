#[track_caller]
fn check(numbers: &[i64], room: usize, expected: Vec<Vec<i64>>) {
    let what = format!("sorted_runs(&{numbers:?}, {room:?})");
    check_equal(&what, sorted_runs(numbers, room), expected);
}

fn test_the_example() {
    check(
        &[5, 2, 8, 1, 9, 4, 7, 3],
        3,
        vec![vec![2, 5, 8], vec![1, 4, 9], vec![3, 7]],
    );
}

fn test_everything_fits() {
    check(&[3, 1, 2], 10, vec![vec![1, 2, 3]]);
}

fn test_room_for_one_number() {
    check(&[3, 1, 2], 1, vec![vec![3], vec![1], vec![2]]);
}

fn test_nothing_to_sort() {
    check(&[], 4, vec![]);
}

fn main() {
    run_tests![
        test_the_example,
        test_everything_fits,
        test_room_for_one_number,
        test_nothing_to_sort,
    ];
}
