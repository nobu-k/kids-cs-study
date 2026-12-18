fn test_sort_a_few_elements() {
    let mut v = vector_of(&[7, 2, 9, 1, 5]);
    v.sort();
    check_equal("the elements", elements(&v), vec![1, 2, 5, 7, 9]);
}

fn test_sort_two_elements() {
    let mut v = vector_of(&[7, 2]);
    v.sort();
    check_equal("the elements", elements(&v), vec![2, 7]);
}

fn test_sort_equal_elements() {
    let mut v = vector_of(&[3, 1, 3, 2, 1, 3]);
    v.sort();
    check_equal("the elements", elements(&v), vec![1, 1, 2, 3, 3, 3]);
}

fn test_sort_sorted_elements() {
    let mut v = vector_of(&[1, 2, 3, 4, 5]);
    v.sort();
    check_equal("the elements", elements(&v), vec![1, 2, 3, 4, 5]);
}

fn test_sort_an_empty_vector() {
    let mut v: Vector<i32> = Vector::new();
    v.sort();
    check_equal("the elements", elements(&v), vec![]);
}

fn test_sort_strings() {
    let mut v = vector_of(&["plum", "apple", "pear"]);
    v.sort();
    check_equal("the elements", elements(&v), vec!["apple", "pear", "plum"]);
}

fn test_sort_many_elements() {
    // The numbers from 0 to 1008 in a mixed up order.
    let numbers: Vec<usize> = (0..1009).map(|i| i * 387 % 1009).collect();
    let mut v = vector_of(&numbers);
    v.sort();
    check_equal("v.len()", v.len(), 1009);
    for i in 0..1009 {
        check_equal(&format!("v[{i}]"), v[i], i);
    }
}

fn main() {
    run_tests![
        test_sort_a_few_elements,
        test_sort_two_elements,
        test_sort_equal_elements,
        test_sort_sorted_elements,
        test_sort_an_empty_vector,
        test_sort_strings,
        test_sort_many_elements,
    ];
}
