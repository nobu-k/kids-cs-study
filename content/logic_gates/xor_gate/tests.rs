fn test_all_inputs() {
    check_gate("xor_gate", xor_gate, [0, 1, 1, 0]);
}

fn main() {
    run_tests![test_all_inputs];
}
