fn test_push_front_on_an_empty_list() {
    let mut l = LinkedList::new();
    l.push_front(7);
    check_equal("the elements", elements(&l), vec![7]);
}

fn test_push_front_several_times() {
    let mut l = LinkedList::new();
    l.push_front(9);
    l.push_front(2);
    l.push_front(7);
    check_equal("the elements", elements(&l), vec![7, 2, 9]);
}

fn test_push_front_before_other_elements() {
    let mut l = list_of(&["banana", "cherry"]);
    l.push_front("apple");
    check_equal(
        "the elements",
        elements(&l),
        vec!["apple", "banana", "cherry"],
    );
}

fn main() {
    run_tests![
        test_push_front_on_an_empty_list,
        test_push_front_several_times,
        test_push_front_before_other_elements,
    ];
}
