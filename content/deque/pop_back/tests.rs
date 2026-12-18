fn test_pop_back_returns_the_last_element() {
    let mut d = deque_with(&[None, Some(7), Some(2), None], 1, 2);
    check_equal("d.pop_back()", d.pop_back(), Some(2));
    check_equal("d.len()", d.len(), 1);
    check_equal("the front", d.front, 1);
}

fn test_pop_back_empties_the_slot() {
    let mut d = deque_with(&[None, Some(7), Some(2), None], 1, 2);
    d.pop_back();
    check_equal("the slots", slots(&d), vec![None, Some(7), None, None]);
}

fn test_pop_back_when_the_elements_wrap_around() {
    let mut d = deque_with(&[Some(9), None, Some(7), Some(2)], 2, 3);
    let removed = [d.pop_back(), d.pop_back(), d.pop_back()];
    check_equal("the removed elements", removed, [Some(9), Some(2), Some(7)]);
    check_equal("d.len()", d.len(), 0);
}

fn test_pop_back_from_an_empty_deque() {
    let mut d: Deque<i32> = Deque::new();
    check_equal("d.pop_back()", d.pop_back(), None);
    check_equal("d.len()", d.len(), 0);
}

fn test_use_the_deque_as_a_stack() {
    let mut d = Deque::new();
    for i in 0..20 {
        d.push_back(i);
    }
    for i in (0..20).rev() {
        check_equal("d.pop_back()", d.pop_back(), Some(i));
    }
}

fn main() {
    run_tests![
        test_pop_back_returns_the_last_element,
        test_pop_back_empties_the_slot,
        test_pop_back_when_the_elements_wrap_around,
        test_pop_back_from_an_empty_deque,
        test_use_the_deque_as_a_stack,
    ];
}
