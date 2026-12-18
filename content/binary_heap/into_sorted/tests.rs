fn test_sort_a_heap() {
    let h = heap_with(&[1, 3, 2, 7]);
    check_equal("h.into_sorted()", h.into_sorted(), vec![1, 2, 3, 7]);
}

fn test_sort_equal_elements() {
    let h = heap_with(&[1, 1, 2, 2, 1]);
    check_equal("h.into_sorted()", h.into_sorted(), vec![1, 1, 1, 2, 2]);
}

fn test_sort_an_empty_heap() {
    let h: MinHeap<i32> = MinHeap::new();
    check_equal("h.into_sorted()", h.into_sorted(), vec![]);
}

fn test_sort_many_elements() {
    let mut h = MinHeap::new();
    for i in 0..101 {
        h.push((i * 37) % 101);
    }
    let result = h.into_sorted();
    check_equal("the number of elements", result.len(), 101);
    for (i, value) in result.into_iter().enumerate() {
        check_equal(&format!("the element at position {i}"), value, i);
    }
}

fn main() {
    run_tests![
        test_sort_a_heap,
        test_sort_equal_elements,
        test_sort_an_empty_heap,
        test_sort_many_elements,
    ];
}
