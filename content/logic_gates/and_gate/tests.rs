fn test_all_inputs() {
    check_gate("and_gate", and_gate, [0, 0, 0, 1]);
}

fn main() {
    run_tests![test_all_inputs];
}
