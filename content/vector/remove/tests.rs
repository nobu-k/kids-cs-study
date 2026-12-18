fn test_remove_from_the_middle() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    check_equal("v.remove(1)", v.remove(1), 5);
    check_equal("the elements", elements(&v), vec![7, 2, 9]);
}

fn test_remove_the_first_element() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    check_equal("v.remove(0)", v.remove(0), 7);
    check_equal("the elements", elements(&v), vec![5, 2, 9]);
}

fn test_remove_the_last_element() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    check_equal("v.remove(3)", v.remove(3), 9);
    check_equal("the elements", elements(&v), vec![7, 5, 2]);
}

fn test_remove_the_only_element() {
    let mut v = vector_of(&[7]);
    check_equal("v.remove(0)", v.remove(0), 7);
    check_equal("v.len()", v.len(), 0);
}

fn test_remove_empties_the_slot() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    v.remove(1);
    check_equal("v.len()", v.len(), 3);
    check_free_slots(&v);
}

fn test_remove_after_the_end() {
    let mut v = vector_of(&[7, 5]);
    check_panics("v.remove(2)", || {
        v.remove(2);
    });
}

fn main() {
    run_tests![
        test_remove_from_the_middle,
        test_remove_the_first_element,
        test_remove_the_last_element,
        test_remove_the_only_element,
        test_remove_empties_the_slot,
        test_remove_after_the_end,
    ];
}
