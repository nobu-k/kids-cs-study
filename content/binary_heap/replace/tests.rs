fn test_replace_by_a_larger_element() {
    let mut h = heap_with(&[1, 3, 2, 8, 4]);
    check_equal("h.replace(6)", h.replace(6), 1);
    check_equal("the items", h.items, vec![2, 3, 6, 8, 4]);
}

fn test_replace_by_a_smaller_element() {
    let mut h = heap_with(&[1, 3, 2, 8, 4]);
    check_equal("h.replace(0)", h.replace(0), 1);
    check_equal("the items", h.items, vec![0, 3, 2, 8, 4]);
}

fn test_replace_the_only_element() {
    let mut h = heap_with(&[7]);
    check_equal("h.replace(2)", h.replace(2), 7);
    check_equal("the items", h.items, vec![2]);
}

fn test_find_the_three_largest_elements() {
    let numbers: Vec<i32> = (0..101).map(|i| (i * 37) % 101).collect();
    let mut first = numbers[..3].to_vec();
    first.sort();
    let mut h = heap_with(&first);
    for &number in &numbers[3..] {
        if number > h.items[0] {
            h.replace(number);
        }
    }
    h.items.sort();
    check_equal("the three largest elements", h.items, vec![98, 99, 100]);
}

fn main() {
    run_tests![
        test_replace_by_a_larger_element,
        test_replace_by_a_smaller_element,
        test_replace_the_only_element,
        test_find_the_three_largest_elements,
    ];
}
