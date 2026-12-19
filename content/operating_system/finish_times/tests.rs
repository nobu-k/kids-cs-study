fn test_three_programs() {
    check_equal(
        "finish_times(&[5, 1, 2])",
        finish_times(&[5, 1, 2]),
        vec![5, 6, 8],
    );
}

fn test_one_program() {
    check_equal("finish_times(&[4])", finish_times(&[4]), vec![4]);
}

fn test_no_programs() {
    check_equal("finish_times(&[])", finish_times(&[]), vec![]);
}

fn main() {
    run_tests![test_three_programs, test_one_program, test_no_programs];
}
