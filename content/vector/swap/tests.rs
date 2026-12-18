fn test_swap_two_elements() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    v.swap(0, 2);
    check_equal("the elements", elements(&v), vec![2, 5, 7, 9]);
}

fn test_swap_in_the_other_direction() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    v.swap(3, 1);
    check_equal("the elements", elements(&v), vec![7, 9, 2, 5]);
}

fn test_swap_twice_restores_the_order() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    v.swap(0, 3);
    check_equal("after one swap", elements(&v), vec![9, 5, 2, 7]);
    v.swap(0, 3);
    check_equal("after two swaps", elements(&v), vec![7, 5, 2, 9]);
}

fn test_swap_an_element_with_itself() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    v.swap(1, 1);
    check_equal("the elements", elements(&v), vec![7, 5, 2, 9]);
}

fn test_swap_after_the_end() {
    let mut v = vector_of(&[7, 5]);
    check_panics("v.swap(0, 2)", || v.swap(0, 2));
}

fn main() {
    run_tests![
        test_swap_two_elements,
        test_swap_in_the_other_direction,
        test_swap_twice_restores_the_order,
        test_swap_an_element_with_itself,
        test_swap_after_the_end,
    ];
}
