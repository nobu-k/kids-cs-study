#[track_caller]
fn check(previous: &[u32], capacity: usize, weight: usize, value: u32, expected: u32) {
    check_equal(
        &format!("best_with_item(&{previous:?}, {capacity}, {weight}, {value})"),
        best_with_item(previous, capacity, weight, value),
        expected,
    );
}

const LAMP_AND_RADIO: [u32; 6] = [0, 2, 2, 5, 7, 7];

fn test_taking_the_clock_is_better() {
    check(&LAMP_AND_RADIO, 5, 4, 6, 8);
}

fn test_leaving_the_clock_is_better() {
    check(&LAMP_AND_RADIO, 4, 4, 6, 7);
}

fn test_the_item_is_too_heavy() {
    check(&LAMP_AND_RADIO, 3, 4, 100, 5);
}

fn test_the_first_item() {
    check(&[0, 0, 0], 2, 1, 9, 9);
}

fn test_an_item_without_weight() {
    check(&[0, 2], 1, 0, 3, 5);
}

fn main() {
    run_tests![
        test_taking_the_clock_is_better,
        test_leaving_the_clock_is_better,
        test_the_item_is_too_heavy,
        test_the_first_item,
        test_an_item_without_weight,
    ];
}
