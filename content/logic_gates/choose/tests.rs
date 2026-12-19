fn test_the_first_one() {
    for (a, b) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        check_equal(&format!("choose({a}, {b}, 0)"), choose(a, b, 0), a);
    }
}

fn test_the_second_one() {
    for (a, b) in [(0, 0), (0, 1), (1, 0), (1, 1)] {
        check_equal(&format!("choose({a}, {b}, 1)"), choose(a, b, 1), b);
    }
}

fn main() {
    run_tests![test_the_first_one, test_the_second_one];
}
