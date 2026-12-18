fn test_insert_in_the_middle() {
    let mut l = list_of(&[7, 2, 9]);
    l.insert(2, 5);
    check_equal("the elements", elements(&l), vec![7, 2, 5, 9]);
    l.insert(1, 1);
    check_equal("the elements", elements(&l), vec![7, 1, 2, 5, 9]);
}

fn test_insert_at_the_front() {
    let mut l = list_of(&[7, 2, 9]);
    l.insert(0, 5);
    check_equal("the elements", elements(&l), vec![5, 7, 2, 9]);
}

fn test_insert_at_the_end() {
    let mut l = list_of(&[7, 2, 9]);
    l.insert(3, 5);
    check_equal("the elements", elements(&l), vec![7, 2, 9, 5]);
}

fn test_insert_into_an_empty_list() {
    let mut l = LinkedList::new();
    l.insert(0, 5);
    check_equal("the elements", elements(&l), vec![5]);
}

fn test_insert_after_the_end() {
    let mut l = list_of(&[7, 2, 9]);
    check_panics("l.insert(4, 5)", || l.insert(4, 5));
    let mut l = list_of(&[7, 2, 9]);
    check_panics("l.insert(9, 5)", || l.insert(9, 5));
}

fn main() {
    run_tests![
        test_insert_in_the_middle,
        test_insert_at_the_front,
        test_insert_at_the_end,
        test_insert_into_an_empty_list,
        test_insert_after_the_end,
    ];
}
