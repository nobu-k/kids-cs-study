fn test_some_numbers() {
    check_equal("to_number(&[1, 0, 1, 1])", to_number(&[1, 0, 1, 1]), 13);
    check_equal("to_number(&[0, 0, 0, 1])", to_number(&[0, 0, 0, 1]), 8);
    check_equal("to_number(&[1; 8])", to_number(&[1; 8]), 255);
}

fn test_zero() {
    check_equal("to_number(&[0, 0])", to_number(&[0, 0]), 0);
}

fn main() {
    run_tests![test_some_numbers, test_zero];
}
