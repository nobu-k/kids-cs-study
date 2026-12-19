#[track_caller]
fn check(a: &str, b: &str, expected: &[&str]) {
    let (first, second): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let steps = edit_steps(&first, &second, &edit_table(&first, &second));
    check_equal(
        &format!("edit_steps of {a:?} and {b:?}"),
        steps.iter().map(String::as_str).collect(),
        expected.to_vec(),
    );
}

fn test_the_example() {
    check(
        "plan",
        "lane",
        &["delete p", "keep l", "keep a", "keep n", "insert e"],
    );
}

fn test_a_replaced_letter() {
    check(
        "house",
        "mouse",
        &["replace h by m", "keep o", "keep u", "keep s", "keep e"],
    );
}

fn test_equal_words() {
    check("ab", "ab", &["keep a", "keep b"]);
}

fn test_only_insertions() {
    check("", "up", &["insert u", "insert p"]);
}

fn test_only_deletions() {
    check("up", "", &["delete u", "delete p"]);
}

fn test_several_changes() {
    check(
        "kitten",
        "sitting",
        &[
            "replace k by s",
            "keep i",
            "keep t",
            "keep t",
            "replace e by i",
            "keep n",
            "insert g",
        ],
    );
}

fn main() {
    run_tests![
        test_the_example,
        test_a_replaced_letter,
        test_equal_words,
        test_only_insertions,
        test_only_deletions,
        test_several_changes,
    ];
}
