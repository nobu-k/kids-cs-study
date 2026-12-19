fn test_both_inputs() {
    check_equal("not_gate(0)", not_gate(0), 1);
    check_equal("not_gate(1)", not_gate(1), 0);
}

fn main() {
    run_tests![test_both_inputs];
}
