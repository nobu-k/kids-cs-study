fn test_push_front_before_slot_2() {
    let mut d = deque_with(&[None, None, Some(7), Some(2)], 2, 2);
    d.push_front(9);
    check_equal("d.len()", d.len(), 3);
    check_equal("the front", d.front, 1);
    check_equal(
        "the slots",
        slots(&d),
        vec![None, Some(9), Some(7), Some(2)],
    );
}

fn test_push_front_before_slot_0() {
    let mut d = deque_with(&[Some(7), Some(2), None, None], 0, 2);
    d.push_front(5);
    check_equal("the front", d.front, 3);
    check_equal(
        "the slots",
        slots(&d),
        vec![Some(7), Some(2), None, Some(5)],
    );
}

fn test_push_front_on_an_empty_deque() {
    let mut d = Deque::new();
    d.push_front(7);
    check_equal("d.len()", d.len(), 1);
    check_equal("the elements", elements(&d), vec![7]);
}

fn test_push_front_when_all_slots_are_in_use() {
    let mut d = deque_with(&[Some(9), Some(5), Some(7), Some(2)], 2, 4);
    d.push_front(1);
    check_equal("d.len()", d.len(), 5);
    check_equal("the elements", elements(&d), vec![1, 7, 2, 9, 5]);
}

fn test_push_at_both_ends() {
    let mut d = Deque::new();
    for i in 1..10 {
        d.push_front(-i);
        d.push_back(i);
    }
    let expected: Vec<i32> = (-9..10).filter(|&i| i != 0).collect();
    check_equal("the elements", elements(&d), expected);
}

fn main() {
    run_tests![
        test_push_front_before_slot_2,
        test_push_front_before_slot_0,
        test_push_front_on_an_empty_deque,
        test_push_front_when_all_slots_are_in_use,
        test_push_at_both_ends,
    ];
}
