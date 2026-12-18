fn test_enqueue_one_element() {
    let mut q = Queue::new();
    q.enqueue(7);
    check_equal("q.len()", q.len(), 1);
    check_equal("the slots", slots(&q), vec![Some(7), None, None, None]);
}

fn test_enqueue_several_elements() {
    let mut q = Queue::new();
    q.enqueue(7);
    q.enqueue(2);
    q.enqueue(9);
    check_equal("q.len()", q.len(), 3);
    let expected = vec![Some(7), Some(2), Some(9), None];
    check_equal("the slots", slots(&q), expected);
}

fn test_enqueue_when_the_front_is_not_slot_0() {
    let mut q = queue_with(&[None, Some(7), None, None], 1, 1);
    q.enqueue(2);
    check_equal("the slots", slots(&q), vec![None, Some(7), Some(2), None]);
}

fn test_enqueue_wraps_around() {
    let mut q = queue_with(&[None, Some(7), Some(2), Some(9)], 1, 3);
    q.enqueue(5);
    let expected = vec![Some(5), Some(7), Some(2), Some(9)];
    check_equal("the slots", slots(&q), expected);
    check_equal("the front", q.front, 1);
}

fn test_enqueue_when_all_slots_are_in_use() {
    let mut q = queue_with(&[Some(7), Some(2), Some(9), Some(5)], 0, 4);
    q.enqueue(1);
    check_equal("q.len()", q.len(), 5);
    let mut expected = vec![Some(7), Some(2), Some(9), Some(5), Some(1)];
    expected.resize(8, None);
    check_equal("the slots", slots(&q), expected);
}

fn main() {
    run_tests![
        test_enqueue_one_element,
        test_enqueue_several_elements,
        test_enqueue_when_the_front_is_not_slot_0,
        test_enqueue_wraps_around,
        test_enqueue_when_all_slots_are_in_use,
    ];
}
