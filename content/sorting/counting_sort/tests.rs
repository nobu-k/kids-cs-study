#[track_caller]
fn check(numbers: &[u64], limit: usize) {
    let mut expected = numbers.to_vec();
    expected.sort();
    let what = format!("counting_sort(&{numbers:?}, {limit})");
    check_equal(&what, counting_sort(numbers, limit), expected);
}

fn test_the_example() {
    check(&[2, 0, 3, 2, 0, 2], 4);
}

fn test_the_smallest_and_the_largest_number() {
    check(&[9, 0, 9, 0], 10);
}

fn test_numbers_that_do_not_occur() {
    check(&[7, 3], 20);
}

fn test_an_empty_list() {
    check(&[], 5);
}

fn test_many_numbers() {
    let numbers = many_numbers(1000, 10);
    let mut expected = numbers.clone();
    expected.sort();
    let is_right = counting_sort(&numbers, 10) == expected;
    check_equal("counting_sort with 1000 numbers is right", is_right, true);
}

fn main() {
    run_tests![
        test_the_example,
        test_the_smallest_and_the_largest_number,
        test_numbers_that_do_not_occur,
        test_an_empty_list,
        test_many_numbers,
    ];
}
