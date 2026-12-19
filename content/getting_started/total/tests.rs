fn test_three_numbers() {
    check_equal("total(&[4, 8, 1])", total(&[4, 8, 1]), 13);
}

fn test_one_number() {
    check_equal("total(&[5])", total(&[5]), 5);
}

fn test_no_numbers() {
    check_equal("total(&[])", total(&[]), 0);
}

fn test_negative_numbers() {
    check_equal("total(&[3, -5])", total(&[3, -5]), -2);
}

fn main() {
    run_tests![
        test_three_numbers,
        test_one_number,
        test_no_numbers,
        test_negative_numbers,
    ];
}
