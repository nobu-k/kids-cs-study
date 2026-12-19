#[track_caller]
fn check(numbers: &[i64], wanted: i64, expected: Option<usize>) {
    check_equal(
        &format!("search(&{numbers:?}, {wanted})"),
        search(numbers, wanted),
        expected,
    );
}

fn test_find_every_number() {
    let numbers = [1, 2, 4, 5, 7, 9, 12];
    for i in 0..numbers.len() {
        check(&numbers, numbers[i], Some(i));
    }
}

fn test_an_even_number_of_numbers() {
    let numbers = [1, 2, 4, 5];
    for i in 0..numbers.len() {
        check(&numbers, numbers[i], Some(i));
    }
}

fn test_one_of_equal_numbers() {
    let found = search(&[1, 3, 3, 3, 8], 3);
    let is_a_three = matches!(found, Some(1..=3));
    check_equal(
        "search(&[1, 3, 3, 3, 8], 3) is 1, 2 or 3",
        is_a_three,
        true,
    );
}

fn test_missing_numbers() {
    for wanted in [0, 3, 6, 13] {
        check(&[1, 2, 4, 5, 7, 9, 12], wanted, None);
    }
}

fn test_short_lists() {
    check(&[], 1, None);
    check(&[8], 8, Some(0));
    check(&[8], 3, None);
}

fn test_only_a_part_of_the_list() {
    let numbers = [1, 2, 4, 5, 7, 9, 12];
    check_equal(
        &format!("search_range(&{numbers:?}, 5, 2, 5)"),
        search_range(&numbers, 5, 2, 5),
        Some(3),
    );
    check_equal(
        &format!("search_range(&{numbers:?}, 9, 2, 5)"),
        search_range(&numbers, 9, 2, 5),
        None,
    );
}

fn test_a_million_numbers() {
    let numbers: Vec<i64> = (0..1_000_000).collect();
    check_fast("Looking for 20000 of a million numbers", || {
        for i in 0..20000 {
            std::hint::black_box(search(&numbers, 49 * i));
        }
    });
}

fn main() {
    run_tests![
        test_find_every_number,
        test_an_even_number_of_numbers,
        test_one_of_equal_numbers,
        test_missing_numbers,
        test_short_lists,
        test_only_a_part_of_the_list,
        test_a_million_numbers,
    ];
}
