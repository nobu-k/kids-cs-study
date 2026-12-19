#[track_caller]
fn check(counts: &[(char, usize)], expected: &str) {
    let what = format!("build_tree of {counts:?}");
    let counts: HashMap<char, usize> = counts.iter().copied().collect();
    check_equal(&what, describe(&build_tree(&counts)).as_str(), expected);
}

fn test_two_letters() {
    check(&[('x', 3), ('y', 1)], "(y x)");
}

fn test_a_frequent_letter_is_at_the_top() {
    check(&[('a', 5), ('b', 1), ('c', 1)], "((b c) a)");
}

fn test_four_equal_counts() {
    check(&[('a', 1), ('b', 1), ('c', 1), ('d', 1)], "((a b) (c d))");
}

fn test_abracadabra() {
    check(
        &[('a', 5), ('b', 2), ('r', 2), ('c', 1), ('d', 1)],
        "(a ((c d) (b r)))",
    );
}

fn test_each_letter_is_twice_as_frequent() {
    check(
        &[('a', 1), ('b', 2), ('c', 4), ('d', 8), ('e', 16)],
        "((((a b) c) d) e)",
    );
}

fn main() {
    run_tests![
        test_two_letters,
        test_a_frequent_letter_is_at_the_top,
        test_four_equal_counts,
        test_abracadabra,
        test_each_letter_is_twice_as_frequent,
    ];
}
