#[track_caller]
fn check(items: &[(usize, u32)], capacity: usize, expected: u32) {
    let count = items.len();
    check_equal(
        &format!("best_with_memo(&{items:?}, {count}, {capacity}, &mut {{}})"),
        best_with_memo(items, count, capacity, &mut HashMap::new()),
        expected,
    );
}

fn test_three_items() {
    check(&[(1, 2), (3, 5), (4, 6)], 5, 8);
    check(&[(1, 2), (3, 5), (4, 6)], 4, 7);
}

fn test_no_items() {
    check(&[], 2, 0);
}

fn test_an_item_that_is_too_heavy() {
    check(&[(4, 9)], 3, 0);
}

fn test_each_item_exists_only_once() {
    check(&[(1, 5)], 3, 5);
}

fn test_several_light_items_beat_a_heavy_one() {
    check(&[(5, 10), (2, 6), (3, 6)], 5, 12);
}

fn test_only_the_first_items() {
    let items = [(1, 2), (3, 5), (4, 6)];
    check_equal(
        &format!("best_with_memo(&{items:?}, 1, 5, &mut {{}})"),
        best_with_memo(&items, 1, 5, &mut HashMap::new()),
        2,
    );
}

fn test_an_answer_that_is_known() {
    let items = [(1, 3), (2, 4), (2, 5)];
    let mut memo = HashMap::from([((2, 4), 7), ((2, 2), 4)]);
    check_equal(
        &format!("best_with_memo(&{items:?}, 3, 4, &mut {{(2, 4): 7, (2, 2): 4}})"),
        best_with_memo(&items, 3, 4, &mut memo),
        9,
    );
}

fn test_40_items() {
    let items: Vec<(usize, u32)> = (0..40)
        .map(|i| (1 + i * 7 % 13, 1 + i as u32 * 11 % 17))
        .collect();
    check_finishes(
        "items",
        &[14, 17, 20, 23, 40],
        |count| best_with_memo(&items, count, 100, &mut HashMap::new()),
        230,
    );
}

fn main() {
    run_tests![
        test_three_items,
        test_no_items,
        test_an_item_that_is_too_heavy,
        test_each_item_exists_only_once,
        test_several_light_items_beat_a_heavy_one,
        test_only_the_first_items,
        test_an_answer_that_is_known,
        test_40_items,
    ];
}
