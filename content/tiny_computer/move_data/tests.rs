fn test_set() {
    let mut c = computer_with(&[5, 6], 0, 0);
    c.move_data("set", 7);
    check_equal("the register after set 7", c.value, 7);
}

fn test_load() {
    let mut c = computer_with(&[5, 6], 0, 0);
    c.move_data("load", 1);
    check_equal("the register after load 1", c.value, 6);
}

fn test_store() {
    let mut c = computer_with(&[5, 6], 9, 0);
    c.move_data("store", 0);
    check_equal("the memory after store 0", c.memory, vec![9, 6]);
}

fn test_print() {
    let mut c = computer_with(&[5, 6], 9, 0);
    c.move_data("print", 0);
    check_equal("the output after print", c.output, vec![9]);
}

fn test_another_instruction() {
    let mut c = computer_with(&[5, 6], 9, 0);
    c.move_data("add", 1);
    check_equal("the register after add 1", c.value, 9);
}

fn main() {
    run_tests![
        test_set,
        test_load,
        test_store,
        test_print,
        test_another_instruction,
    ];
}
