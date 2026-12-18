fn test_dequeue_returns_the_first_element() {
    let mut q = queue_with(&[Some(7), Some(2), Some(9), None], 0, 3);
    check_equal("q.dequeue()", q.dequeue(), Some(7));
    check_equal("q.len()", q.len(), 2);
    check_equal("the front", q.front, 1);
}

fn test_dequeue_empties_the_slot() {
    let mut q = queue_with(&[Some(7), Some(2), Some(9), None], 0, 3);
    q.dequeue();
    check_equal("the slots", slots(&q), vec![None, Some(2), Some(9), None]);
}

fn test_dequeue_wraps_around() {
    let mut q = queue_with(&[Some(5), None, Some(2), Some(9)], 2, 3);
    let dequeued = [q.dequeue(), q.dequeue(), q.dequeue()];
    check_equal(
        "the dequeued elements",
        dequeued,
        [Some(2), Some(9), Some(5)],
    );
    check_equal("the front", q.front, 1);
    check_equal("q.len()", q.len(), 0);
}

fn test_dequeue_from_an_empty_queue() {
    let mut q: Queue<i32> = Queue::new();
    check_equal("q.dequeue()", q.dequeue(), None);
    check_equal("q.len()", q.len(), 0);
}

fn test_elements_leave_in_the_order_they_came() {
    let mut q = Queue::new();
    for i in 0..100 {
        q.enqueue(2 * i);
        q.enqueue(2 * i + 1);
        check_equal("q.dequeue()", q.dequeue(), Some(i));
    }
    check_equal("q.len()", q.len(), 100);
}

fn main() {
    run_tests![
        test_dequeue_returns_the_first_element,
        test_dequeue_empties_the_slot,
        test_dequeue_wraps_around,
        test_dequeue_from_an_empty_queue,
        test_elements_leave_in_the_order_they_came,
    ];
}
