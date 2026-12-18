fn test_pop_front_returns_the_first_element() {
    let mut l = list_of(&[7, 2, 9]);
    check_equal("l.pop_front()", l.pop_front(), Some(7));
    check_equal("the elements", elements(&l), vec![2, 9]);
}

fn test_pop_front_until_the_list_is_empty() {
    let mut l = list_of(&[7, 2]);
    check_equal("the first l.pop_front()", l.pop_front(), Some(7));
    check_equal("the second l.pop_front()", l.pop_front(), Some(2));
    check_equal("the elements", elements(&l), vec![]);
}

fn test_pop_front_from_an_empty_list() {
    let mut l: LinkedList<i32> = LinkedList::new();
    check_equal("l.pop_front()", l.pop_front(), None);
}

fn test_pop_front_moves_the_element_out() {
    let mut l = list_of(&[String::from("a"), String::from("b")]);
    check_equal("l.pop_front()", l.pop_front(), Some(String::from("a")));
}

fn main() {
    run_tests![
        test_pop_front_returns_the_first_element,
        test_pop_front_until_the_list_is_empty,
        test_pop_front_from_an_empty_list,
        test_pop_front_moves_the_element_out,
    ];
}
