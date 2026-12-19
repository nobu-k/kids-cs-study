fn test_both_get_the_same_key() {
    for (a, b) in [(6, 15), (123456, 654321), (99999999, 1)] {
        let alice = shared_key(public_number(b), a);
        let bob = shared_key(public_number(a), b);
        let what = format!("Alice's key for the secrets {a} and {b}, compared to Bob's");
        check_equal(&what, alice, bob);
    }
}

fn test_the_value() {
    let result = shared_key(public_number(3), 2);
    check_equal("shared_key(public_number(3), 2)", result, 7_u64.pow(6));
    let result = shared_key(public_number(654321), 123456);
    check_equal(
        "shared_key(public_number(654321), 123456)",
        result,
        1328560214,
    );
}

fn main() {
    run_tests![test_both_get_the_same_key, test_the_value];
}
