fn test_truncate_keeps_the_first_elements() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    v.truncate(2);
    check_equal("the elements", elements(&v), vec![7, 5]);
}

fn test_truncate_to_zero() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    v.truncate(0);
    check_equal("v.len()", v.len(), 0);
}

fn test_truncate_to_a_larger_length() {
    let mut v = vector_of(&[7, 5]);
    v.truncate(2);
    v.truncate(3);
    check_equal("the elements", elements(&v), vec![7, 5]);
}

fn test_truncate_empties_the_slots() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    v.truncate(1);
    check_equal("v.len()", v.len(), 1);
    check_free_slots(&v);
}

fn test_truncate_keeps_the_capacity() {
    let mut v = vector_of(&[7, 5, 2, 9, 1]);
    v.truncate(1);
    check_equal("v.len()", v.len(), 1);
    check_equal("the capacity", v.buffer.len(), 8);
}

fn main() {
    run_tests![
        test_truncate_keeps_the_first_elements,
        test_truncate_to_zero,
        test_truncate_to_a_larger_length,
        test_truncate_empties_the_slots,
        test_truncate_keeps_the_capacity,
    ];
}
