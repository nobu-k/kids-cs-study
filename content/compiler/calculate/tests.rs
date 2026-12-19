use Instruction::{Calculate, Push};

fn test_one_number() {
    check_equal("calculate(&[Push(7)])", calculate(&[Push(7)]), 7);
}

fn test_the_example() {
    let code = [Push(2), Push(3), Calculate("+"), Push(4), Calculate("*")];
    check_equal("(2 + 3) * 4", calculate(&code), 20);
}

fn test_the_order_matters() {
    let code = [Push(10), Push(4), Calculate("-")];
    check_equal("10 - 4", calculate(&code), 6);
}

fn test_three_values_on_the_stack() {
    let code = [Push(20), Push(2), Push(3), Calculate("*"), Calculate("-")];
    check_equal("20 - 2 * 3", calculate(&code), 14);
}

fn main() {
    run_tests![
        test_one_number,
        test_the_example,
        test_the_order_matters,
        test_three_values_on_the_stack,
    ];
}
