fn test_rotate_by_one() {
    let mut d = deque_of(&[7, 2, 9]);
    d.rotate_left(1);
    check_equal("the elements", elements(&d), vec![2, 9, 7]);
}

fn test_rotate_by_two() {
    let mut d = deque_of(&[7, 2, 9, 5, 1]);
    d.rotate_left(2);
    check_equal("the elements", elements(&d), vec![9, 5, 1, 7, 2]);
}

fn test_rotate_by_the_length() {
    let mut d = deque_of(&[7, 2, 9]);
    d.rotate_left(3);
    check_equal("d.len()", d.len(), 3);
    check_equal("the elements", elements(&d), vec![7, 2, 9]);
    d.rotate_left(4);
    check_equal("the elements", elements(&d), vec![2, 9, 7]);
}

fn test_rotate_an_empty_deque() {
    let mut d = Deque::new();
    d.rotate_left(2);
    check_equal("d.len()", d.len(), 0);
    d.push_back(7);
    d.rotate_left(2);
    check_equal("the elements", elements(&d), vec![7]);
}

fn test_take_turns() {
    // Seven children stand in a circle. Every third one leaves.
    let mut d = deque_of(&[1, 2, 3, 4, 5, 6, 7]);
    let mut left = Vec::new();
    while d.len() > 0 {
        d.rotate_left(2);
        left.extend(d.pop_front());
    }
    let expected = vec![3, 6, 2, 7, 5, 1, 4];
    check_equal("the order in which they leave", left, expected);
}

fn main() {
    run_tests![
        test_rotate_by_one,
        test_rotate_by_two,
        test_rotate_by_the_length,
        test_rotate_an_empty_deque,
        test_take_turns,
    ];
}
