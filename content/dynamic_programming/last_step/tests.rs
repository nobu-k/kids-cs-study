#[track_caller]
fn check(a: &str, b: &str, i: usize, j: usize, expected: &str) {
    let what = format!("last_step({a:?}, {b:?}, table, {i}, {j})");
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let table = edit_table(&a, &b);
    check_equal(&what, last_step(&a, &b, &table, i, j), expected);
}

fn test_insert() {
    check("plan", "lane", 4, 4, "insert");
}

fn test_keep() {
    check("plan", "lane", 4, 3, "keep");
}

fn test_delete() {
    check("cart", "cat", 3, 2, "delete");
}

fn test_replace() {
    check("house", "mouse", 1, 1, "replace");
}

fn test_first_column() {
    check("plan", "lane", 1, 0, "delete");
}

fn test_first_row() {
    check("plan", "lane", 0, 2, "insert");
}

fn main() {
    run_tests![
        test_insert,
        test_keep,
        test_delete,
        test_replace,
        test_first_column,
        test_first_row,
    ];
}
