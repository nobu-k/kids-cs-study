fn test_len_of_an_empty_list() {
    let l: LinkedList<i32> = LinkedList::new();
    check_equal("l.len()", l.len(), 0);
}

fn test_len_of_one_element() {
    check_equal("l.len()", list_of(&[7]).len(), 1);
}

fn test_len_of_many_elements() {
    let values: Vec<i32> = (0..100).collect();
    check_equal("l.len()", list_of(&values).len(), 100);
}

fn main() {
    run_tests![
        test_len_of_an_empty_list,
        test_len_of_one_element,
        test_len_of_many_elements,
    ];
}
