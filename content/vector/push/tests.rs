fn test_push_one_element() {
    let mut v = Vector::new();
    v.push(7);
    check_equal("v.len()", v.len(), 1);
    check_equal("v[0]", v[0], 7);
}

fn test_push_adds_at_the_end() {
    let mut v = Vector::new();
    v.push(7);
    v.push(2);
    v.push(9);
    check_equal("the elements", elements(&v), vec![7, 2, 9]);
}

fn test_push_fills_the_buffer_before_growing() {
    let v = vector_of(&[7, 2, 9, 5]);
    check_equal("the elements", elements(&v), vec![7, 2, 9, 5]);
    check_equal("the capacity", v.buffer.len(), 4);
}

fn test_push_when_all_slots_are_in_use() {
    let mut v = vector_of(&[7, 2, 9, 5]);
    v.push(1);
    check_equal("v.len()", v.len(), 5);
    check_equal("the elements", elements(&v), vec![7, 2, 9, 5, 1]);
}

fn test_push_many_elements() {
    let numbers: Vec<usize> = (0..100).collect();
    let v = vector_of(&numbers);
    check_equal("v.len()", v.len(), 100);
    for i in 0..100 {
        check_equal(&format!("v[{i}]"), v[i], i);
    }
}

fn main() {
    run_tests![
        test_push_one_element,
        test_push_adds_at_the_end,
        test_push_fills_the_buffer_before_growing,
        test_push_when_all_slots_are_in_use,
        test_push_many_elements,
    ];
}
