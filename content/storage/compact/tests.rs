#[track_caller]
fn check(
    slots: &[Option<(usize, usize)>],
    page_size: usize,
    expected: Vec<Option<(usize, usize)>>,
) {
    let what = format!("compact(&{slots:?}, {page_size:?})");
    check_equal(&what, compact(slots, page_size), expected);
}

fn test_a_hole_in_the_middle() {
    check(
        &[Some((90, 10)), None, Some((50, 20))],
        100,
        vec![Some((90, 10)), None, Some((70, 20))],
    );
}

fn test_no_holes() {
    check(
        &[Some((90, 10)), Some((70, 20))],
        100,
        vec![Some((90, 10)), Some((70, 20))],
    );
}

fn test_everything_is_deleted() {
    check(&[None, None], 100, vec![None, None]);
}

fn test_rows_in_another_order() {
    check(
        &[Some((40, 10)), Some((90, 10)), None, Some((60, 5))],
        100,
        vec![Some((90, 10)), Some((80, 10)), None, Some((75, 5))],
    );
}

fn main() {
    run_tests![
        test_a_hole_in_the_middle,
        test_no_holes,
        test_everything_is_deleted,
        test_rows_in_another_order,
    ];
}
