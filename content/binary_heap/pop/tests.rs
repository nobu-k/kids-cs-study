fn test_pop_returns_the_smallest_element() {
    let mut h = heap_with(&[1, 3, 2, 8, 4, 5, 7]);
    check_equal("h.pop()", h.pop(), Some(1));
    check_equal("h.len()", h.len(), 6);
    check_equal("the items", h.items, vec![2, 3, 5, 8, 4, 7]);
}

fn test_pop_until_the_heap_is_empty() {
    let mut h = heap_with(&[2, 5]);
    check_equal("the first h.pop()", h.pop(), Some(2));
    check_equal("the second h.pop()", h.pop(), Some(5));
    check_equal("h.len()", h.len(), 0);
}

fn test_pop_from_an_empty_heap() {
    let mut h: MinHeap<i32> = MinHeap::new();
    check_equal("h.pop()", h.pop(), None);
}

fn test_elements_come_out_in_order() {
    let mut h = MinHeap::new();
    for i in 0..101 {
        h.push((i * 37) % 101);
    }
    for i in 0..101 {
        check_equal("h.pop()", h.pop(), Some(i));
        check_order(&h);
    }
}

fn main() {
    run_tests![
        test_pop_returns_the_smallest_element,
        test_pop_until_the_heap_is_empty,
        test_pop_from_an_empty_heap,
        test_elements_come_out_in_order,
    ];
}
