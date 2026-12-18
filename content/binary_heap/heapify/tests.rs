fn test_heapify_a_few_elements() {
    let h = MinHeap::from_vec(vec![9, 7, 5, 2, 8, 1]);
    check_equal("the items", h.items, vec![1, 2, 5, 7, 8, 9]);
}

fn test_heapify_falling_elements() {
    let h = MinHeap::from_vec((0..20).rev().collect());
    check_equal("h.len()", h.len(), 20);
    check_order(&h);
}

fn test_heapify_a_heap_changes_nothing() {
    let h = MinHeap::from_vec(vec![1, 3, 2, 7, 4]);
    check_equal("the items", h.items, vec![1, 3, 2, 7, 4]);
}

fn test_heapify_one_or_no_element() {
    check_equal("the items", MinHeap::from_vec(vec![7]).items, vec![7]);
    let empty: Vec<i32> = Vec::new();
    check_equal("the items", MinHeap::from_vec(empty).items, vec![]);
}

fn test_heapify_different_lengths() {
    for length in 2..70 {
        let mut items: Vec<i32> = (0..length).map(|i| (i * 37) % 101).collect();
        let mut h = MinHeap::from_vec(items.clone());
        check_order(&h);
        items.sort();
        h.items.sort();
        check_equal("the items (sorted by the test)", h.items, items);
    }
}

fn main() {
    run_tests![
        test_heapify_a_few_elements,
        test_heapify_falling_elements,
        test_heapify_a_heap_changes_nothing,
        test_heapify_one_or_no_element,
        test_heapify_different_lengths,
    ];
}
