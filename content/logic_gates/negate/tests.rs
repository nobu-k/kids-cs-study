fn test_five() {
    check_equal(
        "negate(&[1, 0, 1, 0])",
        negate(&[1, 0, 1, 0]),
        vec![1, 1, 0, 1],
    );
}

fn test_zero() {
    check_equal("negate(&[0, 0, 0, 0])", negate(&[0, 0, 0, 0]), vec![0; 4]);
}

fn test_subtract() {
    for (a, b) in [(9, 4), (200, 13), (7, 7)] {
        let result = add_numbers(&to_bits(a, 8), &negate(&to_bits(b, 8)));
        let what = format!("the bits of {a} + (-{b})");
        check_equal(&what, result, to_bits(a - b, 8));
    }
}

fn main() {
    run_tests![test_five, test_zero, test_subtract];
}
