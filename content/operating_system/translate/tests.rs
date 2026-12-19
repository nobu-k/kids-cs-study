#[track_caller]
fn check(address: usize, expected: Option<usize>) {
    let table = HashMap::from([(0, 4), (1, 1), (2, 9)]);
    let what = format!("translate of {address} with 0 -> 4, 1 -> 1, 2 -> 9");
    check_equal(&what, translate(&table, address), expected);
}

fn test_each_page() {
    check(207, Some(907));
    check(5, Some(405));
    check(150, Some(150));
}

fn test_the_ends_of_a_page() {
    check(200, Some(900));
    check(299, Some(999));
}

fn test_page_fault() {
    check(300, None);
    check(12345, None);
}

fn main() {
    run_tests![test_each_page, test_the_ends_of_a_page, test_page_fault];
}
