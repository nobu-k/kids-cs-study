fn test_push_back_on_an_empty_list() {
    let mut l = LinkedList::new();
    l.push_back(7);
    check_equal("the elements", elements(&l), vec![7]);
}

fn test_push_back_after_one_element() {
    let mut l = list_of(&[7]);
    l.push_back(2);
    check_equal("the elements", elements(&l), vec![7, 2]);
}

fn test_push_back_after_several_elements() {
    let mut l = list_of(&[7, 2, 9]);
    l.push_back(5);
    l.push_back(1);
    check_equal("the elements", elements(&l), vec![7, 2, 9, 5, 1]);
}

fn main() {
    run_tests![
        test_push_back_on_an_empty_list,
        test_push_back_after_one_element,
        test_push_back_after_several_elements,
    ];
}
