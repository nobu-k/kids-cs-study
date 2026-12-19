#[track_caller]
fn check(numbers: &[i64], expected: &[i64]) {
    check_equal(
        &format!("prefix_sums(&{numbers:?})"),
        prefix_sums(numbers),
        expected.to_vec(),
    );
}

fn test_one_number() {
    check(&[7], &[0, 7]);
}

fn test_several_numbers() {
    check(&[3, 1, 4, 1, 5], &[0, 3, 4, 8, 9, 14]);
}

fn test_negative_numbers() {
    check(&[5, -7, 2], &[0, 5, -2, 0]);
}

fn test_no_numbers() {
    check(&[], &[0]);
}

fn test_many_numbers() {
    let numbers: Vec<i64> = (0..200_000).collect();
    check_fast("The sums of 200000 numbers", || {
        std::hint::black_box(prefix_sums(&numbers));
    });
}

fn main() {
    run_tests![
        test_one_number,
        test_several_numbers,
        test_negative_numbers,
        test_no_numbers,
        test_many_numbers,
    ];
}
