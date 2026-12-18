fn test_remove_in_the_middle() {
    let mut l = list_of(&[7, 2, 9, 5]);
    check_equal("l.remove(2)", l.remove(2), 9);
    check_equal("the elements", elements(&l), vec![7, 2, 5]);
    check_equal("l.remove(1)", l.remove(1), 2);
    check_equal("the elements", elements(&l), vec![7, 5]);
}

fn test_remove_the_first_element() {
    let mut l = list_of(&[7, 2, 9]);
    check_equal("l.remove(0)", l.remove(0), 7);
    check_equal("the elements", elements(&l), vec![2, 9]);
}

fn test_remove_the_last_element() {
    let mut l = list_of(&[7, 2, 9]);
    check_equal("l.remove(2)", l.remove(2), 9);
    check_equal("the elements", elements(&l), vec![7, 2]);
}

fn test_remove_the_only_element() {
    let mut l = list_of(&[7]);
    check_equal("l.remove(0)", l.remove(0), 7);
    check_equal("the elements", elements(&l), vec![]);
}

fn test_remove_after_the_end() {
    let mut l = list_of(&[7, 2, 9]);
    check_panics("l.remove(3)", || {
        l.remove(3);
    });
    let mut l = list_of(&[7, 2, 9]);
    check_panics("l.remove(9)", || {
        l.remove(9);
    });
}

fn main() {
    run_tests![
        test_remove_in_the_middle,
        test_remove_the_first_element,
        test_remove_the_last_element,
        test_remove_the_only_element,
        test_remove_after_the_end,
    ];
}
