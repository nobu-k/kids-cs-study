fn test_thirteen() {
    check_equal("to_bits(13, 4)", to_bits(13, 4), vec![1, 0, 1, 1]);
}

fn test_small_numbers() {
    check_equal("to_bits(0, 4)", to_bits(0, 4), vec![0, 0, 0, 0]);
    check_equal("to_bits(1, 4)", to_bits(1, 4), vec![1, 0, 0, 0]);
}

fn test_eight_bits() {
    check_equal("to_bits(255, 8)", to_bits(255, 8), vec![1; 8]);
    let expected = vec![0, 0, 0, 1, 0, 0, 1, 1];
    check_equal("to_bits(200, 8)", to_bits(200, 8), expected);
}

fn main() {
    run_tests![test_thirteen, test_small_numbers, test_eight_bits];
}
