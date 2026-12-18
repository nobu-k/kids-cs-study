fn test_pop_returns_the_last_element() {
    let mut v = vector_of(&[7, 2, 9]);
    check_equal("v.pop()", v.pop(), Some(9));
    check_equal("the elements", elements(&v), vec![7, 2]);
}

fn test_pop_until_empty() {
    let mut v = vector_of(&[7, 2, 9]);
    let popped = [v.pop(), v.pop(), v.pop()];
    check_equal("the popped elements", popped, [Some(9), Some(2), Some(7)]);
    check_equal("v.len()", v.len(), 0);
}

fn test_pop_from_an_empty_vector() {
    let mut v: Vector<i32> = Vector::new();
    check_equal("v.pop()", v.pop(), None);
    check_equal("v.len()", v.len(), 0);
}

fn test_push_after_pop() {
    let mut v = vector_of(&[7, 2, 9]);
    v.pop();
    v.push(5);
    check_equal("the elements", elements(&v), vec![7, 2, 5]);
}

fn test_pop_empties_the_slot() {
    let mut v = vector_of(&[7, 2, 9]);
    v.pop();
    check_equal("v.len()", v.len(), 2);
    check_free_slots(&v);
}

fn main() {
    run_tests![
        test_pop_returns_the_last_element,
        test_pop_until_empty,
        test_pop_from_an_empty_vector,
        test_push_after_pop,
        test_pop_empties_the_slot,
    ];
}
