fn test_swap_remove_from_the_middle() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    check_equal("v.swap_remove(1)", v.swap_remove(1), 5);
    check_equal("the elements", elements(&v), vec![7, 9, 2]);
}

fn test_swap_remove_the_first_element() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    check_equal("v.swap_remove(0)", v.swap_remove(0), 7);
    check_equal("the elements", elements(&v), vec![9, 5, 2]);
}

fn test_swap_remove_the_last_element() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    check_equal("v.swap_remove(3)", v.swap_remove(3), 9);
    check_equal("the elements", elements(&v), vec![7, 5, 2]);
}

fn test_swap_remove_the_only_element() {
    let mut v = vector_of(&[7]);
    check_equal("v.swap_remove(0)", v.swap_remove(0), 7);
    check_equal("v.len()", v.len(), 0);
}

fn test_swap_remove_empties_the_slot() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    v.swap_remove(1);
    check_equal("v.len()", v.len(), 3);
    check_free_slots(&v);
}

fn main() {
    run_tests![
        test_swap_remove_from_the_middle,
        test_swap_remove_the_first_element,
        test_swap_remove_the_last_element,
        test_swap_remove_the_only_element,
        test_swap_remove_empties_the_slot,
    ];
}
