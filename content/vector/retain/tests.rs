fn is_even(number: &i32) -> bool {
    number % 2 == 0
}

fn test_retain_some_elements() {
    let mut v = vector_of(&[7, 2, 5, 8]);
    v.retain(is_even);
    check_equal("the elements", elements(&v), vec![2, 8]);
}

fn test_retain_keeps_the_order() {
    let mut v = vector_of(&[4, 1, 2, 3, 8, 5, 6]);
    v.retain(is_even);
    check_equal("the elements", elements(&v), vec![4, 2, 8, 6]);
}

fn test_retain_everything() {
    let mut v = vector_of(&[2, 4, 6]);
    v.retain(is_even);
    check_equal("the elements", elements(&v), vec![2, 4, 6]);
}

fn test_retain_nothing() {
    let mut v = vector_of(&[1, 3, 5]);
    v.retain(is_even);
    check_equal("the elements", elements(&v), vec![]);
}

fn test_retain_empties_the_slots() {
    let mut v = vector_of(&[7, 2, 5, 8]);
    v.retain(is_even);
    check_equal("v.len()", v.len(), 2);
    check_free_slots(&v);
}

fn test_retain_asks_once_for_each_element() {
    let asked = std::cell::RefCell::new(Vec::new());
    let mut v = vector_of(&[7, 2, 5, 8]);
    v.retain(|number| {
        asked.borrow_mut().push(*number);
        is_even(number)
    });
    let mut asked = asked.into_inner();
    asked.sort();
    check_equal("the elements keep was called with", asked, vec![2, 5, 7, 8]);
}

fn main() {
    run_tests![
        test_retain_some_elements,
        test_retain_keeps_the_order,
        test_retain_everything,
        test_retain_nothing,
        test_retain_empties_the_slots,
        test_retain_asks_once_for_each_element,
    ];
}
