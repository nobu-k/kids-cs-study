#[track_caller]
fn check(
    parents: &[usize],
    a: usize,
    b: usize,
    expected_result: bool,
    expected_groups: &[&[usize]],
) {
    let what = format!("union of {a} and {b} in {parents:?}");
    let mut result = parents.to_vec();
    check_equal(&what, union(&mut result, a, b), expected_result);
    let expected: Vec<Vec<usize>> = expected_groups.iter().map(|group| group.to_vec()).collect();
    check_equal(
        &format!("{what} changes the parents to {result:?}. The groups"),
        groups_of(&result),
        expected,
    );
}

fn test_two_single_elements() {
    check(&[0, 1, 2], 0, 2, true, &[&[0, 2], &[1]]);
}

fn test_the_example() {
    check(&[1, 1, 1, 2, 5, 5], 3, 4, true, &[&[0, 1, 2, 3, 4, 5]]);
}

fn test_the_same_group() {
    check(&[1, 1, 1, 2, 5, 5], 0, 3, false, &[&[0, 1, 2, 3], &[4, 5]]);
}

fn test_an_element_with_itself() {
    check(&[0, 1], 1, 1, false, &[&[0], &[1]]);
}

fn test_neither_element_is_a_root() {
    check(
        &[0, 0, 1, 3, 3, 4, 6],
        2,
        5,
        true,
        &[&[0, 1, 2, 3, 4, 5], &[6]],
    );
}

fn test_several_unions() {
    let mut parents: Vec<usize> = (0..8).collect();
    for (a, b) in [(0, 1), (2, 3), (4, 5), (1, 3), (5, 7)] {
        union(&mut parents, a, b);
    }
    let expected = vec![vec![0, 1, 2, 3], vec![4, 5, 7], vec![6]];
    check_equal(
        "the groups after five unions",
        groups_of(&parents),
        expected,
    );
}

fn main() {
    run_tests![
        test_two_single_elements,
        test_the_example,
        test_the_same_group,
        test_an_element_with_itself,
        test_neither_element_is_a_root,
        test_several_unions,
    ];
}
