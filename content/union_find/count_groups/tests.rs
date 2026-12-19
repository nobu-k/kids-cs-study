#[track_caller]
fn check(parents: &[usize], expected: usize) {
    check_equal(
        &format!("count_groups(&{parents:?})"),
        count_groups(parents),
        expected,
    );
}

fn test_the_example() {
    check(&[1, 1, 1, 2, 5, 5, 6], 3);
}

fn test_each_element_is_a_group() {
    check(&[0, 1, 2, 3], 4);
}

fn test_one_group() {
    check(&[0, 0, 1, 2, 3], 1);
}

fn test_no_elements() {
    check(&[], 0);
}

fn test_after_unions() {
    let mut parents: Vec<usize> = (0..10).collect();
    for (a, b) in [(0, 1), (1, 2), (2, 0), (5, 6), (6, 9)] {
        union(&mut parents, a, b);
    }
    check(&parents, 6);
}

fn main() {
    run_tests![
        test_the_example,
        test_each_element_is_a_group,
        test_one_group,
        test_no_elements,
        test_after_unions,
    ];
}
