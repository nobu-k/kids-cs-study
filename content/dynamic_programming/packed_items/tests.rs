#[track_caller]
fn check(items: &[(usize, u32)], capacity: usize, expected: &[usize]) {
    let table = best_values(items, capacity);
    let what = format!("packed_items(&{items:?}, {capacity}, table)");
    check_equal(&what, &packed_items(items, capacity, &table)[..], expected);
}

fn test_the_example() {
    check(&[(1, 2), (3, 5), (4, 6)], 5, &[0, 2]);
}

fn test_everything_fits() {
    check(&[(1, 2), (2, 3), (3, 4)], 10, &[0, 1, 2]);
}

fn test_nothing_fits() {
    check(&[(4, 9), (5, 9)], 3, &[]);
}

fn test_the_last_item_is_not_needed() {
    check(&[(2, 6), (3, 6), (5, 10)], 5, &[0, 1]);
}

fn test_no_items() {
    check(&[], 5, &[]);
}

fn test_forty_items() {
    let items: Vec<(usize, u32)> = (0..40)
        .map(|i| (1 + i * 7 % 13, 1 + i as u32 * 11 % 17))
        .collect();
    let packed = packed_items(&items, 100, &best_values(&items, 100));
    let value: u32 = packed.iter().map(|&i| items[i].1).sum();
    check_equal("the total value of the packed items", value, 230);
    let weight: usize = packed.iter().map(|&i| items[i].0).sum();
    check_equal("they are not too heavy", weight <= 100, true);
}

fn main() {
    run_tests![
        test_the_example,
        test_everything_fits,
        test_nothing_fits,
        test_the_last_item_is_not_needed,
        test_no_items,
        test_forty_items,
    ];
}
