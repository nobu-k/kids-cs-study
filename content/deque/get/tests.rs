fn test_get_when_the_front_is_slot_0() {
    let d = deque_with(&[Some(7), Some(2), Some(9), None], 0, 3);
    let expected = [Some(&7), Some(&2), Some(&9)];
    check_equal("the elements", [d.get(0), d.get(1), d.get(2)], expected);
}

fn test_get_when_the_front_is_not_slot_0() {
    let d = deque_with(&[None, Some(7), Some(2), None], 1, 2);
    check_equal("the elements", [d.get(0), d.get(1)], [Some(&7), Some(&2)]);
}

fn test_get_when_the_elements_wrap_around() {
    let d = deque_with(&[Some(9), None, Some(7), Some(2)], 2, 3);
    let expected = [Some(&7), Some(&2), Some(&9)];
    check_equal("the elements", [d.get(0), d.get(1), d.get(2)], expected);
}

fn test_get_while_the_front_moves() {
    let mut d = Deque::new();
    for i in 0..50 {
        d.push_back(2 * i);
        d.push_back(2 * i + 1);
        d.pop_front();
        check_equal("the first element", d.get(0), Some(&(i + 1)));
        let last = d.get(d.len() - 1);
        check_equal("the last element", last, Some(&(2 * i + 1)));
    }
}

fn main() {
    run_tests![
        test_get_when_the_front_is_slot_0,
        test_get_when_the_front_is_not_slot_0,
        test_get_when_the_elements_wrap_around,
        test_get_while_the_front_moves,
    ];
}
