/// The given elements followed by empty slots, eight slots in total.
fn eight_slots(elements: &[i32]) -> Vec<Option<i32>> {
    let mut slots: Vec<Option<i32>> = elements.iter().copied().map(Some).collect();
    slots.resize(8, None);
    slots
}

fn test_grow_doubles_the_capacity() {
    let mut q: Queue<i32> = Queue::new();
    q.grow();
    check_equal("the capacity", q.buffer.len(), 8);
    check_equal("q.len()", q.len(), 0);
}

fn test_grow_when_the_front_is_slot_0() {
    let mut q = queue_with(&[Some(7), Some(2), Some(9), Some(5)], 0, 4);
    q.grow();
    check_equal("the slots", slots(&q), eight_slots(&[7, 2, 9, 5]));
}

fn test_grow_when_the_elements_wrap_around() {
    let mut q = queue_with(&[Some(9), Some(5), Some(7), Some(2)], 2, 4);
    q.grow();
    check_equal("the slots", slots(&q), eight_slots(&[7, 2, 9, 5]));
    check_equal("the front", q.front, 0);
    check_equal("q.len()", q.len(), 4);
}

fn test_grow_when_some_slots_are_empty() {
    let mut q = queue_with(&[Some(9), None, None, Some(2)], 3, 2);
    q.grow();
    check_equal("the slots", slots(&q), eight_slots(&[2, 9]));
}

fn test_enqueue_and_dequeue_after_growing() {
    let mut q = queue_with(&[Some(9), Some(5), Some(7), Some(2)], 2, 4);
    q.enqueue(1);
    let dequeued: Vec<i32> = (0..5).filter_map(|_| q.dequeue()).collect();
    check_equal("the dequeued elements", dequeued, vec![7, 2, 9, 5, 1]);
}

fn main() {
    run_tests![
        test_grow_doubles_the_capacity,
        test_grow_when_the_front_is_slot_0,
        test_grow_when_the_elements_wrap_around,
        test_grow_when_some_slots_are_empty,
        test_enqueue_and_dequeue_after_growing,
    ];
}
