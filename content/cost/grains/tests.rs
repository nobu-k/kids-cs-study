#[track_caller]
fn check(field: usize, expected: u64) {
    check_equal(&format!("grains({field})"), grains(field), expected);
}

fn test_first_field() {
    check(1, 1);
}

fn test_next_fields() {
    check(2, 2);
    check(3, 4);
    check(4, 8);
}

fn test_field_10() {
    check(10, 512);
}

fn test_the_last_field_of_the_board() {
    check_finishes(
        "fields",
        &[22, 24, 26, 28, 64],
        grains,
        9_223_372_036_854_775_808,
    );
}

fn main() {
    run_tests![
        test_first_field,
        test_next_fields,
        test_field_10,
        test_the_last_field_of_the_board,
    ];
}
