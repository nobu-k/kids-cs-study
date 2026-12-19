#[track_caller]
fn check(
    tables: &[Vec<u32>],
    process: usize,
    page: usize,
    free_frame: u32,
    expected: Vec<Vec<u32>>,
) {
    let what = format!("write_page(&{tables:?}, {process:?}, {page:?}, {free_frame:?})");
    check_equal(
        &what,
        write_page(tables, process, page, free_frame),
        expected,
    );
}

fn test_a_shared_page() {
    check(
        &[vec![7, 8], vec![7, 8]],
        1,
        1,
        9,
        vec![vec![7, 8], vec![7, 9]],
    );
}

fn test_an_own_page() {
    check(
        &[vec![7, 8], vec![7, 9]],
        1,
        1,
        5,
        vec![vec![7, 8], vec![7, 9]],
    );
}

fn test_shared_by_three() {
    check(
        &[vec![1], vec![1], vec![1]],
        0,
        0,
        2,
        vec![vec![2], vec![1], vec![1]],
    );
}

fn main() {
    run_tests![test_a_shared_page, test_an_own_page, test_shared_by_three,];
}
