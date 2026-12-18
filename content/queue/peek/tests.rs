fn test_peek_returns_the_first_element() {
    let q = queue_with(&[Some(7), Some(2), Some(9), None], 0, 3);
    check_equal("q.peek()", q.peek(), Some(&7));
}

fn test_peek_when_the_front_is_not_slot_0() {
    let q = queue_with(&[Some(5), None, Some(2), Some(9)], 2, 3);
    check_equal("q.peek()", q.peek(), Some(&2));
}

fn test_peek_at_an_empty_queue() {
    let q: Queue<i32> = Queue::new();
    check_equal("q.peek()", q.peek(), None);
}

fn test_peek_and_dequeue_agree() {
    let mut q = Queue::new();
    for i in 0..10 {
        q.enqueue(i);
    }
    for i in 0..10 {
        check_equal("q.peek()", q.peek(), Some(&i));
        check_equal("q.dequeue()", q.dequeue(), Some(i));
    }
}

fn main() {
    run_tests![
        test_peek_returns_the_first_element,
        test_peek_when_the_front_is_not_slot_0,
        test_peek_at_an_empty_queue,
        test_peek_and_dequeue_agree,
    ];
}
