fn test_sort_a_few_elements() {
    let mut v = vector_of(&[7, 2, 9, 5]);
    v.insertion_sort();
    check_equal("the elements", elements(&v), vec![2, 5, 7, 9]);
}

fn test_sort_elements_in_reverse_order() {
    let mut v = vector_of(&[5, 4, 3, 2, 1]);
    v.insertion_sort();
    check_equal("the elements", elements(&v), vec![1, 2, 3, 4, 5]);
}

fn test_sort_equal_elements() {
    let mut v = vector_of(&[3, 1, 3, 2, 1]);
    v.insertion_sort();
    check_equal("the elements", elements(&v), vec![1, 1, 2, 3, 3]);
}

fn test_sort_sorted_elements() {
    let mut v = vector_of(&[1, 2, 3]);
    v.insertion_sort();
    check_equal("the elements", elements(&v), vec![1, 2, 3]);
}

fn test_sort_an_empty_vector() {
    let mut v: Vector<i32> = Vector::new();
    v.insertion_sort();
    check_equal("the elements", elements(&v), vec![]);
}

fn test_sort_strings() {
    let mut v = vector_of(&["plum", "apple", "pear"]);
    v.insertion_sort();
    check_equal("the elements", elements(&v), vec!["apple", "pear", "plum"]);
}

fn main() {
    run_tests![
        test_sort_a_few_elements,
        test_sort_elements_in_reverse_order,
        test_sort_equal_elements,
        test_sort_sorted_elements,
        test_sort_an_empty_vector,
        test_sort_strings,
    ];
}
