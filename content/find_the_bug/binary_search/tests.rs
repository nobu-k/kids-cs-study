const NUMBERS: [i64; 10] = [2, 3, 5, 7, 11, 13, 17, 19, 23, 29];

#[track_caller]
fn check(numbers: &[i64], wanted: i64, expected: Option<usize>) {
    let what = format!("binary_search(&{numbers:?}, {wanted})");
    check_equal(&what, binary_search(numbers, wanted), expected);
}

fn test_a_number_in_the_middle() {
    check(&NUMBERS, 13, Some(5));
}

fn test_every_number() {
    for (index, number) in NUMBERS.into_iter().enumerate() {
        check(&NUMBERS, number, Some(index));
    }
}

fn test_numbers_that_are_missing() {
    for number in [1, 4, 30] {
        check(&NUMBERS, number, None);
    }
}

fn test_an_empty_slice() {
    check(&[], 5, None);
}

fn main() {
    run_tests![
        test_a_number_in_the_middle,
        test_every_number,
        test_numbers_that_are_missing,
        test_an_empty_slice,
    ];
}
