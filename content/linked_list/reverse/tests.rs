fn test_reverse_several_elements() {
    let mut l = list_of(&[7, 2, 9]);
    l.reverse();
    check_equal("the elements", elements(&l), vec![9, 2, 7]);
}

fn test_reverse_two_elements() {
    let mut l = list_of(&[7, 2]);
    l.reverse();
    check_equal("the elements", elements(&l), vec![2, 7]);
}

fn test_reverse_one_element() {
    let mut l = list_of(&[7]);
    l.reverse();
    check_equal("the elements", elements(&l), vec![7]);
}

fn test_reverse_an_empty_list() {
    let mut l: LinkedList<i32> = LinkedList::new();
    l.reverse();
    check_equal("the elements", elements(&l), vec![]);
}

fn test_reverse_keeps_the_nodes() {
    let mut l = list_of(&[7, 2]);
    let first: *const Node<i32> = &**l.head.as_ref().unwrap();
    l.reverse();
    let last: *const Node<i32> = &**l.head.as_ref().unwrap().next.as_ref().unwrap();
    if first != last {
        panic!("the last node should be the one that was the first before");
    }
}

fn main() {
    run_tests![
        test_reverse_several_elements,
        test_reverse_two_elements,
        test_reverse_one_element,
        test_reverse_an_empty_list,
        test_reverse_keeps_the_nodes,
    ];
}
