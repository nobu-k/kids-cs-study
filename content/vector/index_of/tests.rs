fn test_index_of_an_element() {
    let v = vector_of(&[7, 2, 9]);
    check_equal("v.index_of(&7)", v.index_of(&7), Some(0));
    check_equal("v.index_of(&2)", v.index_of(&2), Some(1));
    check_equal("v.index_of(&9)", v.index_of(&9), Some(2));
}

fn test_index_of_the_first_of_equal_elements() {
    let v = vector_of(&[7, 2, 9, 2]);
    check_equal("v.index_of(&2)", v.index_of(&2), Some(1));
}

fn test_index_of_a_missing_value() {
    let v = vector_of(&[7, 2, 9]);
    check_equal("v.index_of(&5)", v.index_of(&5), None);
}

fn test_index_of_in_an_empty_vector() {
    let v: Vector<i32> = Vector::new();
    check_equal("v.index_of(&7)", v.index_of(&7), None);
}

fn test_index_of_a_string() {
    let v = vector_of(&["pear", "apple", "plum"]);
    check_equal("v.index_of(&\"apple\")", v.index_of(&"apple"), Some(1));
}

fn main() {
    run_tests![
        test_index_of_an_element,
        test_index_of_the_first_of_equal_elements,
        test_index_of_a_missing_value,
        test_index_of_in_an_empty_vector,
        test_index_of_a_string,
    ];
}
