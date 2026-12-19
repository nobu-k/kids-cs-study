#[track_caller]
fn check(items: &[(usize, u32)], capacity: usize, expected: &[&[u32]]) {
    let what = format!("best_values(&{items:?}, {capacity})");
    let expected: Vec<Vec<u32>> = expected.iter().map(|row| row.to_vec()).collect();
    check_equal(&what, best_values(items, capacity), expected);
}

fn test_the_example() {
    check(
        &[(1, 2), (3, 5), (4, 6)],
        5,
        &[
            &[0, 0, 0, 0, 0, 0],
            &[0, 2, 2, 2, 2, 2],
            &[0, 2, 2, 5, 7, 7],
            &[0, 2, 2, 5, 7, 8],
        ],
    );
}

fn test_no_items() {
    check(&[], 2, &[&[0, 0, 0]]);
}

fn test_an_item_that_is_too_heavy() {
    check(&[(4, 9)], 3, &[&[0, 0, 0, 0], &[0, 0, 0, 0]]);
}

fn test_each_item_exists_only_once() {
    check(&[(1, 5)], 3, &[&[0, 0, 0, 0], &[0, 5, 5, 5]]);
}

fn test_several_light_items_beat_a_heavy_one() {
    let table = best_values(&[(5, 10), (2, 6), (3, 6)], 5);
    check_equal(
        "the best value of (5, 10), (2, 6), (3, 6) with capacity 5",
        table[3][5],
        12,
    );
}

fn test_forty_items() {
    let items: Vec<(usize, u32)> = (0..40)
        .map(|i| (1 + i * 7 % 13, 1 + i as u32 * 11 % 17))
        .collect();
    let table = best_values(&items, 100);
    check_equal(
        "the best value of 40 items with capacity 100",
        table[40][100],
        230,
    );
}

fn main() {
    run_tests![
        test_the_example,
        test_no_items,
        test_an_item_that_is_too_heavy,
        test_each_item_exists_only_once,
        test_several_light_items_beat_a_heavy_one,
        test_forty_items,
    ];
}
