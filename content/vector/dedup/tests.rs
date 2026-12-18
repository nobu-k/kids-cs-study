fn test_dedup_drops_repeated_neighbours() {
    let mut v = vector_of(&[7, 7, 2, 2, 2, 9]);
    v.dedup();
    check_equal("the elements", elements(&v), vec![7, 2, 9]);
}

fn test_dedup_keeps_equal_elements_that_are_apart() {
    let mut v = vector_of(&[7, 7, 2, 2, 2, 7]);
    v.dedup();
    check_equal("the elements", elements(&v), vec![7, 2, 7]);
}

fn test_dedup_without_repetitions() {
    let mut v = vector_of(&[7, 2, 9]);
    v.dedup();
    check_equal("the elements", elements(&v), vec![7, 2, 9]);
}

fn test_dedup_when_all_elements_are_equal() {
    let mut v = vector_of(&[5, 5, 5, 5]);
    v.dedup();
    check_equal("the elements", elements(&v), vec![5]);
}

fn test_dedup_an_empty_vector() {
    let mut v: Vector<i32> = Vector::new();
    v.dedup();
    check_equal("the elements", elements(&v), vec![]);
}

fn test_dedup_empties_the_slots() {
    let mut v = vector_of(&[7, 7, 2, 2]);
    v.dedup();
    check_equal("v.len()", v.len(), 2);
    check_free_slots(&v);
}

fn main() {
    run_tests![
        test_dedup_drops_repeated_neighbours,
        test_dedup_keeps_equal_elements_that_are_apart,
        test_dedup_without_repetitions,
        test_dedup_when_all_elements_are_equal,
        test_dedup_an_empty_vector,
        test_dedup_empties_the_slots,
    ];
}
