fn test_add() {
    let mut c = computer_with(&[5, 6], 10, 0);
    c.calculate("add", 1);
    check_equal("the register: 10 after add 1", c.value, 16);
    check_equal("the memory", c.memory, vec![5, 6]);
}

fn test_subtract() {
    let mut c = computer_with(&[5, 6], 2, 0);
    c.calculate("subtract", 0);
    check_equal("the register: 2 after subtract 0", c.value, -3);
}

fn test_another_instruction() {
    let mut c = computer_with(&[5, 6], 2, 0);
    c.calculate("load", 0);
    check_equal("the register: 2 after load 0", c.value, 2);
}

fn main() {
    run_tests![test_add, test_subtract, test_another_instruction];
}
