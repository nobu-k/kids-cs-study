fn test_all_sums() {
    for number in 0..8 {
        let (a, b, carry) = (number / 4, number / 2 % 2, number % 2);
        let total = a + b + carry;
        check_equal(
            &format!("add_three({a}, {b}, {carry})"),
            add_three(a, b, carry),
            (total % 2, total / 2),
        );
    }
}

fn main() {
    run_tests![test_all_sums];
}
