fn test_all_sums() {
    check_equal("add_bits(0, 0)", add_bits(0, 0), (0, 0));
    check_equal("add_bits(0, 1)", add_bits(0, 1), (1, 0));
    check_equal("add_bits(1, 0)", add_bits(1, 0), (1, 0));
    check_equal("add_bits(1, 1)", add_bits(1, 1), (0, 1));
}

fn main() {
    run_tests![test_all_sums];
}
