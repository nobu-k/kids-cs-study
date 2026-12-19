#[track_caller]
fn check(bits: &str, tree: &Tree, expected: &str) {
    let what = format!("decode({bits:?}, {})", describe(tree));
    check_equal(&what, decode(bits, tree).as_str(), expected);
}

fn test_the_example() {
    check("01101110100010101101110", &sample_tree(), "abracadabra");
}

fn test_one_letter() {
    check("101", &sample_tree(), "d");
}

fn test_the_same_letter_twice() {
    check("111111", &sample_tree(), "rr");
    check("00", &sample_tree(), "aa");
}

fn test_another_tree() {
    check(
        "0001",
        &branch(branch(leaf('b'), leaf('c')), leaf('a')),
        "bc",
    );
}

fn test_no_bits() {
    check("", &sample_tree(), "");
}

fn main() {
    run_tests![
        test_the_example,
        test_one_letter,
        test_the_same_letter_twice,
        test_another_tree,
        test_no_bits,
    ];
}
