fn test_get_the_first_element() {
    let l = list_of(&[7, 2, 9]);
    check_equal("l.get(0)", l.get(0), Some(&7));
}

fn test_get_the_other_elements() {
    let l = list_of(&[7, 2, 9]);
    check_equal("l.get(1)", l.get(1), Some(&2));
    check_equal("l.get(2)", l.get(2), Some(&9));
}

fn test_get_after_the_end() {
    let l = list_of(&[7, 2, 9]);
    check_equal("l.get(3)", l.get(3), None);
    check_equal("l.get(10)", l.get(10), None);
}

fn test_get_from_an_empty_list() {
    let l: LinkedList<i32> = LinkedList::new();
    check_equal("l.get(0)", l.get(0), None);
}

fn main() {
    run_tests![
        test_get_the_first_element,
        test_get_the_other_elements,
        test_get_after_the_end,
        test_get_from_an_empty_list,
    ];
}
