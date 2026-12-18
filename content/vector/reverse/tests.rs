fn test_reverse_an_odd_number_of_elements() {
    let mut v = vector_of(&[7, 5, 2, 9, 1]);
    v.reverse();
    check_equal("the elements", elements(&v), vec![1, 9, 2, 5, 7]);
}

fn test_reverse_an_even_number_of_elements() {
    let mut v = vector_of(&[7, 5, 2, 9]);
    v.reverse();
    check_equal("the elements", elements(&v), vec![9, 2, 5, 7]);
}

fn test_reverse_two_elements() {
    let mut v = vector_of(&[7, 5]);
    v.reverse();
    check_equal("the elements", elements(&v), vec![5, 7]);
}

fn test_reverse_one_element() {
    let mut v = vector_of(&[7]);
    v.reverse();
    check_equal("the elements", elements(&v), vec![7]);
}

fn test_reverse_an_empty_vector() {
    let mut v: Vector<i32> = Vector::new();
    v.reverse();
    check_equal("the elements", elements(&v), vec![]);
}

fn main() {
    run_tests![
        test_reverse_an_odd_number_of_elements,
        test_reverse_an_even_number_of_elements,
        test_reverse_two_elements,
        test_reverse_one_element,
        test_reverse_an_empty_vector,
    ];
}
