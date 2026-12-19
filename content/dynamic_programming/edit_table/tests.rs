fn letters(word: &str) -> Vec<char> {
    word.chars().collect()
}

#[track_caller]
fn check_distance(a: &str, b: &str, expected: usize) {
    let table = edit_table(&letters(a), &letters(b));
    let what = format!("edit_table of {a:?} and {b:?}");
    check_equal(
        &format!("the number of rows of {what}"),
        table.len(),
        a.len() + 1,
    );
    check_equal(
        &format!("the last entry of {what}"),
        table[a.len()][b.len()],
        expected,
    );
}

fn test_the_example() {
    check_equal(
        "edit_table of \"plan\" and \"lane\"",
        edit_table(&letters("plan"), &letters("lane")),
        vec![
            vec![0, 1, 2, 3, 4],
            vec![1, 1, 2, 3, 4],
            vec![2, 1, 2, 3, 4],
            vec![3, 2, 1, 2, 3],
            vec![4, 3, 2, 1, 2],
        ],
    );
}

fn test_one_change() {
    check_distance("house", "mouse", 1);
    check_distance("cat", "cart", 1);
    check_distance("cart", "cat", 1);
}

fn test_equal_words() {
    check_distance("tree", "tree", 0);
}

fn test_empty_words() {
    check_distance("", "", 0);
    check_distance("", "abc", 3);
    check_distance("abc", "", 3);
}

fn test_several_changes() {
    check_distance("kitten", "sitting", 3);
    check_distance("sunday", "saturday", 3);
}

fn test_long_words() {
    check_distance(&"ab".repeat(100), &"ba".repeat(100), 2);
}

fn main() {
    run_tests![
        test_the_example,
        test_one_change,
        test_equal_words,
        test_empty_words,
        test_several_changes,
        test_long_words,
    ];
}
