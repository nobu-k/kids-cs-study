fn test_the_table_is_complete() {
    let mut keys: Vec<(&str, char)> = divisible_table().into_keys().collect();
    keys.sort();
    let expected: Vec<(&str, char)> = ["0", "1", "2"]
        .into_iter()
        .flat_map(|state| [(state, '0'), (state, '1')])
        .collect();
    check_equal("the sorted keys of the table", keys, expected);
}

fn test_small_numbers() {
    let table = divisible_table();
    for number in 0..20 {
        let result = accepts(&table, "0", &["0"], &format!("{number:b}"));
        let what = format!("the answer for {number}, in binary {number:b}");
        check_equal(&what, result, number % 3 == 0);
    }
}

fn test_a_huge_number() {
    // 11 is 3, and 1100...0011 is 3 plus a multiple of 3.
    let table = divisible_table();
    let number = format!("11{}11", "0".repeat(1000));
    let result = accepts(&table, "0", &["0"], &number);
    check_equal("the answer for 3 · 2^1002 + 3", result, true);
    let result = accepts(&table, "0", &["0"], &number[1..]);
    check_equal("the answer for 2^1002 + 3", result, false);
}

fn main() {
    run_tests![
        test_the_table_is_complete,
        test_small_numbers,
        test_a_huge_number,
    ];
}
