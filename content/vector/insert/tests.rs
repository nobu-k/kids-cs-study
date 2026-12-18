fn test_insert_in_the_middle() {
    let mut v = vector_of(&[7, 2, 9]);
    v.insert(1, 5);
    check_equal("v.len()", v.len(), 4);
    check_equal("the elements", elements(&v), vec![7, 5, 2, 9]);
}

fn test_insert_at_the_front() {
    let mut v = vector_of(&[7, 2, 9]);
    v.insert(0, 5);
    check_equal("the elements", elements(&v), vec![5, 7, 2, 9]);
}

fn test_insert_at_the_end() {
    let mut v = vector_of(&[7, 2, 9]);
    v.insert(3, 5);
    check_equal("the elements", elements(&v), vec![7, 2, 9, 5]);
}

fn test_insert_into_an_empty_vector() {
    let mut v = Vector::new();
    v.insert(0, 5);
    check_equal("the elements", elements(&v), vec![5]);
}

fn test_insert_when_all_slots_are_in_use() {
    let mut v = vector_of(&[7, 2, 9, 5]);
    v.insert(2, 1);
    check_equal("the elements", elements(&v), vec![7, 2, 1, 9, 5]);
}

fn test_insert_after_the_end() {
    let mut v = vector_of(&[7, 2, 9]);
    check_panics("v.insert(4, 5)", || v.insert(4, 5));
}

fn main() {
    run_tests![
        test_insert_in_the_middle,
        test_insert_at_the_front,
        test_insert_at_the_end,
        test_insert_into_an_empty_vector,
        test_insert_when_all_slots_are_in_use,
        test_insert_after_the_end,
    ];
}
