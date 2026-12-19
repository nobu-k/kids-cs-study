#[track_caller]
fn check(tree: &Tree, expected: &[(char, &str)]) {
    let expected: HashMap<char, String> = expected
        .iter()
        .map(|(letter, code)| (*letter, code.to_string()))
        .collect();
    check_equal(
        &format!("letter_codes of the tree {}", describe(tree)),
        letter_codes(tree),
        expected,
    );
}

fn test_two_letters() {
    check(&branch(leaf('y'), leaf('x')), &[('y', "0"), ('x', "1")]);
}

fn test_three_letters() {
    check(
        &branch(branch(leaf('b'), leaf('c')), leaf('a')),
        &[('b', "00"), ('c', "01"), ('a', "1")],
    );
}

fn test_the_example() {
    check_equal(
        "letter_codes of the tree (a ((c d) (b r)))",
        letter_codes(&sample_tree()),
        sample_codes(),
    );
}

fn main() {
    run_tests![test_two_letters, test_three_letters, test_the_example,];
}
