fn test_push_an_element_that_rises_to_the_top() {
    let mut h = heap_with(&[2, 3, 5, 7, 4]);
    h.push(1);
    check_equal("the items", h.items, vec![1, 3, 2, 7, 4, 5]);
}

fn test_push_an_element_that_rises_one_level() {
    let mut h = heap_with(&[1, 3, 5, 7, 4]);
    h.push(2);
    check_equal("the items", h.items, vec![1, 3, 2, 7, 4, 5]);
}

fn test_push_an_element_that_stays() {
    let mut h = heap_with(&[1, 3, 2]);
    h.push(8);
    check_equal("the items", h.items, vec![1, 3, 2, 8]);
}

fn test_push_an_equal_element() {
    let mut h = heap_with(&[1, 3, 2]);
    h.push(3);
    check_equal("the items", h.items, vec![1, 3, 2, 3]);
}

fn test_push_many_elements() {
    let mut h = MinHeap::new();
    let mut smallest = 101;
    for i in 0..101 {
        let value = (i * 37 + 50) % 101;
        smallest = smallest.min(value);
        h.push(value);
        check_order(&h);
        check_equal("h.peek()", h.peek(), Some(&smallest));
    }
    check_equal("h.len()", h.len(), 101);
}

fn main() {
    run_tests![
        test_push_an_element_that_rises_to_the_top,
        test_push_an_element_that_rises_one_level,
        test_push_an_element_that_stays,
        test_push_an_equal_element,
        test_push_many_elements,
    ];
}
