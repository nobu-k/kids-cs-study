fn test_all_inputs() {
    check_gate("or_gate", or_gate, [0, 1, 1, 1]);
}

fn main() {
    run_tests![test_all_inputs];
}
