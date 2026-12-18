fn test_extend_adds_at_the_end() {
    let mut v = vector_of(&[7, 5]);
    v.extend([2, 9]);
    check_equal("the elements", elements(&v), vec![7, 5, 2, 9]);
}

fn test_extend_an_empty_vector() {
    let mut v = Vector::new();
    v.extend([2, 9]);
    check_equal("the elements", elements(&v), vec![2, 9]);
}

fn test_extend_by_nothing() {
    let mut v = vector_of(&[7, 5]);
    v.extend([]);
    check_equal("the elements", elements(&v), vec![7, 5]);
}

fn test_extend_by_more_than_there_is_room_for() {
    let mut v = vector_of(&[0, 1, 2]);
    v.extend(3..20);
    check_equal("the elements", elements(&v), (0..20).collect());
}

fn main() {
    run_tests![
        test_extend_adds_at_the_end,
        test_extend_an_empty_vector,
        test_extend_by_nothing,
        test_extend_by_more_than_there_is_room_for,
    ];
}
